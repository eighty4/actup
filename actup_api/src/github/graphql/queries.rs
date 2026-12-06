use std::{
    collections::{HashMap, HashSet},
    iter::once,
};

use serde_json::json;

use crate::{
    GitHubRepoAction, UpgradeActionsSpecificity,
    github::graphql::alias::{
        alias_for_repo_action_upgrade_from_tag_comment_graph,
        alias_for_repo_action_upgrade_from_version_ref_graph,
        alias_for_repo_action_upgrade_to_graph,
    },
    work::{ParseWorkflowResult, ParsedActionWork},
};

/// TODO split queries into batches when exceeding limits of a single graphql request
pub fn build_graphql_query_json(
    workflow_work: &Vec<ParseWorkflowResult>,
    specificity: &UpgradeActionsSpecificity,
) -> String {
    let mut repo_actions: HashMap<&GitHubRepoAction, (HashSet<&String>, HashSet<&String>)> =
        HashMap::new();
    for workflow_work in workflow_work {
        if let Ok(Some(workflow_work)) = workflow_work {
            for action in workflow_work {
                match &action.work {
                    ParsedActionWork::RepoAction(repo_action) => {
                        let from_queries = repo_actions.entry(&repo_action.location).or_default();
                        from_queries.0.insert(&repo_action.version_ref);
                        if let Some(tag_comment) = &repo_action.tag_comment {
                            from_queries.1.insert(tag_comment);
                        }
                    }
                }
            }
        }
    }
    let subgraphs: String = build_repo_action_subgraphs(repo_actions, specificity).join("");
    let query = format!("query{{{subgraphs}}}");
    let query_json = json!({ "query": query });
    serde_json::to_string(&query_json).expect("graphql query to json string")
}

fn build_repo_action_subgraphs(
    repo_actions: HashMap<&GitHubRepoAction, (HashSet<&String>, HashSet<&String>)>,
    specificity: &UpgradeActionsSpecificity,
) -> Vec<String> {
    match specificity {
        UpgradeActionsSpecificity::ExactFromRefs => repo_actions
            .iter()
            .flat_map(|(repo_action, (version_refs, tag_comments))| {
                once(graph_repo_action_upgrade_to(repo_action))
                    .chain(version_refs.iter().map(|version_ref| {
                        graph_repo_action_upgrade_from_version_ref(repo_action, version_ref)
                    }))
                    .chain(tag_comments.iter().map(|tag_comment| {
                        graph_repo_action_upgrade_from_tag_comment(repo_action, tag_comment)
                    }))
            })
            .collect(),
        UpgradeActionsSpecificity::Lightweight => repo_actions
            .keys()
            .map(|repo_action| graph_repo_action_upgrade_to(repo_action))
            .collect(),
    }
}

fn graph_repo_action_upgrade_to(repo_action: &GitHubRepoAction) -> String {
    const REFS: u8 = 6;
    let owner = &repo_action.owner;
    let repo = &repo_action.repo;
    let alias = alias_for_repo_action_upgrade_to_graph(repo_action);
    format!(
        r#"{alias}:repository(owner:"{owner}",name:"{repo}"){{latestRelease{{tagCommit{{oid}}tagName}}refs(refPrefix:"refs/tags/" query:"v" first:{REFS} orderBy:{{field:TAG_COMMIT_DATE,direction:DESC}}){{edges{{node{{name target{{__typename oid ... on Tag{{target{{oid}}}}}}}}}}}}}}"#
    )
}

fn graph_repo_action_upgrade_from_tag_comment(
    repo_action: &GitHubRepoAction,
    tag_comment: &str,
) -> String {
    let owner = &repo_action.owner;
    let repo = &repo_action.repo;
    let alias = alias_for_repo_action_upgrade_from_tag_comment_graph(repo_action, tag_comment);
    format!(
        r#"{alias}:repository(owner:"{owner}",name:"{repo}"){{tag:ref(qualifiedName:"{tag_comment}"){{name target{{__typename oid ... on Tag{{target{{oid}}}}}}}}}}"#
    )
}

fn graph_repo_action_upgrade_from_version_ref(
    repo_action: &GitHubRepoAction,
    version_ref: &str,
) -> String {
    let owner = &repo_action.owner;
    let repo = &repo_action.repo;
    let alias = alias_for_repo_action_upgrade_from_version_ref_graph(repo_action, version_ref);
    format!(
        r#"{alias}:repository(owner:"{owner}",name:"{repo}"){{object(expression:"{version_ref}"){{__typename ... on Commit{{oid}}}}tag:ref(qualifiedName:"refs/tags/{version_ref}"){{name target{{__typename oid ... on Tag{{target{{oid}}}}}}}}head:ref(qualifiedName:"refs/heads/{version_ref}"){{name target {{... on Commit{{oid}}}}}}}}"#
    )
}
