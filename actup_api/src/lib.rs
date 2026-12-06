use std::fmt::Debug;

use crate::github::graphql::container::QueriedDataContainer;
use crate::github::graphql::graph::QueriedData;
use crate::github::graphql::queries::build_graphql_query_json;
use crate::github::graphql::response::check_graphql_response;
use crate::http::{
    UpgradeActionsHttpTransport, check_http_response, create_graphql_request,
    parse_graphql_response,
};
use crate::work::{ParseWorkflowResult, ParsedActionWork, parse_workflow_work};

mod github;
pub mod http;
mod result;
mod semver;
mod work;
mod yaml;

#[cfg(test)]
mod semver_test;

pub use result::*;

#[derive(Debug)]
pub struct UpgradeActions {
    pub gh_token: String,
    pub http_transport: Box<dyn UpgradeActionsHttpTransport>,
    pub specificity: UpgradeActionsSpecificity,
    pub workflows: Vec<String>,
}

#[derive(Debug)]
pub enum UpgradeActionsSpecificity {
    /// Slower lookups of refs being upgraded from for concise reporting.
    ExactFromRefs,
    /// Skip resolving what is being upgraded from and overwrite GitHub action refs with the latest version.
    Lightweight,
}

pub fn perform_upgrade(opts: UpgradeActions) -> UpgradeActionsResult {
    let workflow_work: Vec<ParseWorkflowResult> = opts
        .workflows
        .iter()
        .map(|workflow_yaml| parse_workflow_work(workflow_yaml))
        .collect();
    if !workflow_work
        .iter()
        .any(|result| result.as_ref().is_ok_and(Option::is_some))
    {
        return Ok(workflow_work
            .into_iter()
            .map(|workflow_work| match workflow_work {
                Ok(_) => WorkflowUpgradeResult::NothingToUpgrade,
                Err(err) => WorkflowUpgradeResult::Error(err),
            })
            .collect());
    }
    let graphql_query_json = build_graphql_query_json(&workflow_work, &opts.specificity);
    let graphql_request = create_graphql_request(&opts.gh_token, graphql_query_json);
    let http_response = check_http_response(opts.http_transport.send_request(graphql_request))?;
    let graphql_response_json = http_response.into_body();
    let graphql_response = parse_graphql_response::<QueriedData>(graphql_response_json)
        .expect("valid json from github");
    let queried_data = QueriedDataContainer::from(check_graphql_response(graphql_response));

    Ok(opts
        .workflows
        .into_iter()
        .zip(workflow_work)
        .map(|(mut workflow_yaml, workflow_work)| match workflow_work {
            Err(err) => WorkflowUpgradeResult::Error(err),
            Ok(None) => WorkflowUpgradeResult::NothingToUpgrade,
            Ok(Some(workflow_work)) => {
                let workflow_upgrades = queried_data.workflow_upgrades(
                    workflow_work
                        .iter()
                        .map(|action_work| match &action_work.work {
                            ParsedActionWork::RepoAction(repo_action) => repo_action,
                        })
                        .collect(),
                    &opts.specificity,
                );
                for workflow_work in workflow_work.into_iter().rev() {
                    match &workflow_work.work {
                        ParsedActionWork::RepoAction(repo_action) => {
                            let upgraded_repo_action =
                                workflow_upgrades.repo_actions.get(&repo_action.location);
                            if let Some(upgraded_repo_action) = upgraded_repo_action
                                && let RepoActionUpgradeResult::Documented(upgrade_tag)
                                | RepoActionUpgradeResult::Rewritten(upgrade_tag)
                                | RepoActionUpgradeResult::Upgraded(upgrade_tag) =
                                    &upgraded_repo_action.to
                            {
                                let replacement = format!(
                                    "{}@{} # {}",
                                    repo_action.location,
                                    upgrade_tag.commit_oid,
                                    upgrade_tag.tag_name,
                                );
                                workflow_yaml.replace_range(workflow_work.range, &replacement);
                            }
                        }
                    }
                }
                if workflow_upgrades.repo_actions.values().all(|repo_action| {
                    matches!(repo_action.to, RepoActionUpgradeResult::AlreadyUpToDate)
                }) {
                    WorkflowUpgradeResult::AlreadyUpToDate
                } else {
                    WorkflowUpgradeResult::Upgraded(UpgradedWorkflow {
                        repo_actions: workflow_upgrades.repo_actions.into_values().collect(),
                        yaml_content: workflow_yaml,
                    })
                }
            }
        })
        .collect())
}
