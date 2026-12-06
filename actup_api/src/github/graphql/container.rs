use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use crate::{
    GitHubRepoAction, GitRepoBranch, GitRepoTag, RepoActionSourceVersion, RepoActionUpgradeResult,
    UpgradeActionsSpecificity, UpgradedRepoAction,
    github::{
        graphql::graph::{
            QueriedData, QueriedRepoActionUpgradeFromVersionRef, QueriedRepoActionUpgradeTo,
            QueriedRepoRef,
        },
        parsed_workflow::ParsedGitHubRepoAction,
    },
};

#[derive(Debug)]
pub struct WorkflowUpgrades {
    pub repo_actions: HashMap<Arc<GitHubRepoAction>, UpgradedRepoAction>,
}

#[derive(Debug)]
pub struct QueriedDataContainer {
    queried_data: QueriedData,
}

impl From<QueriedData> for QueriedDataContainer {
    fn from(queried_data: QueriedData) -> Self {
        Self { queried_data }
    }
}

impl QueriedDataContainer {
    pub fn workflow_upgrades(
        &self,
        repo_actions: HashSet<&ParsedGitHubRepoAction>,
        specificity: &UpgradeActionsSpecificity,
    ) -> WorkflowUpgrades {
        let mut repo_actions_upgrading_from: HashMap<
            Arc<GitHubRepoAction>,
            HashSet<RepoActionSourceVersion>,
        > = HashMap::new();
        for repo_action in repo_actions {
            repo_actions_upgrading_from
                .entry(repo_action.location.clone())
                .or_default()
                .insert(match specificity {
                    UpgradeActionsSpecificity::ExactFromRefs => {
                        self.repo_action_upgrade_from(repo_action)
                    }
                    UpgradeActionsSpecificity::Lightweight => match &repo_action.tag_comment {
                        Some(tag_name) => RepoActionSourceVersion::Tag(GitRepoTag {
                            commit_oid: repo_action.version_ref.clone(),
                            tag_name: tag_name.clone(),
                        }),
                        None => {
                            RepoActionSourceVersion::Unresolved(repo_action.version_ref.clone())
                        }
                    },
                });
        }
        WorkflowUpgrades {
            repo_actions: repo_actions_upgrading_from
                .into_iter()
                .map(|(repo_action, source_versions)| {
                    let from: Vec<_> = source_versions.into_iter().collect();
                    let to = self.repo_action_upgrade_to(&repo_action, &from);
                    (
                        repo_action.clone(),
                        UpgradedRepoAction {
                            location: repo_action.clone(),
                            from,
                            to,
                        },
                    )
                })
                .collect(),
        }
    }

    fn repo_action_upgrade_to(
        &self,
        repo_action: &GitHubRepoAction,
        source_versions: &[RepoActionSourceVersion],
    ) -> RepoActionUpgradeResult {
        let upgrade_tag: Option<GitRepoTag> = self
            .queried_data
            .repo_action_upgrade_to
            .get(repo_action)
            .and_then(|upgrade_to: &QueriedRepoActionUpgradeTo| {
                upgrade_to
                    .latest_release
                    .as_ref()
                    .map(GitRepoTag::from)
                    .or_else(|| upgrade_to.semver_tags.first().map(GitRepoTag::from))
            });
        match upgrade_tag {
            Some(upgrade_to) => {
                if source_versions.len() == 1 {
                    RepoActionUpgradeResult::resolve_for_single_upgrade_from(
                        source_versions.first().unwrap(),
                        upgrade_to,
                    )
                } else {
                    RepoActionUpgradeResult::Upgraded(upgrade_to)
                }
            }
            None => RepoActionUpgradeResult::NotFound,
        }
    }

    fn repo_action_upgrade_from(
        &self,
        repo_action: &ParsedGitHubRepoAction,
    ) -> RepoActionSourceVersion {
        let queried_tag_comment = repo_action
            .tag_comment
            .as_ref()
            .and_then(|tag_comment| {
                self.queried_data
                    .repo_action_upgrade_from_tag_comment
                    .get(&repo_action.location)
                    .and_then(|versions| versions.get(tag_comment))
            })
            .and_then(|queried_tag_comment| queried_tag_comment.tag_ref.as_ref());
        let queried_version_ref = self
            .queried_data
            .repo_action_upgrade_from_version_ref
            .get(&repo_action.location)
            .and_then(|versions| versions.get(&repo_action.version_ref));

        queried_version_ref
            .map(|queried_version_ref| {
                RepoActionSourceVersion::resolve(
                    queried_tag_comment,
                    queried_version_ref,
                    &repo_action.version_ref,
                )
            })
            .unwrap_or_else(|| RepoActionSourceVersion::Unresolved(repo_action.version_ref.clone()))
    }
}

impl RepoActionUpgradeResult {
    fn resolve_for_single_upgrade_from(
        source_version: &RepoActionSourceVersion,
        upgrade_to: GitRepoTag,
    ) -> Self {
        let upgrade_from_commit_oid: Option<&str> = match &source_version {
            RepoActionSourceVersion::Branch(upgrade_from) => Some(&upgrade_from.commit_oid),
            RepoActionSourceVersion::Tag(upgrade_from) => {
                if upgrade_from == &upgrade_to {
                    return RepoActionUpgradeResult::AlreadyUpToDate;
                } else {
                    Some(&upgrade_from.commit_oid)
                }
            }
            RepoActionSourceVersion::CommitOid(commit_oid) => Some(commit_oid),
            RepoActionSourceVersion::Unresolved(version_ref) => Some(version_ref),
        };
        if let Some(commit_oid) = upgrade_from_commit_oid
            && commit_oid == upgrade_to.commit_oid
        {
            if let RepoActionSourceVersion::Branch(_) = source_version {
                RepoActionUpgradeResult::Rewritten(upgrade_to)
            } else {
                RepoActionUpgradeResult::Documented(upgrade_to)
            }
        } else {
            RepoActionUpgradeResult::Upgraded(upgrade_to)
        }
    }
}

impl RepoActionSourceVersion {
    fn resolve(
        queried_tag_comment: Option<&QueriedRepoRef>,
        queried_version_ref: &QueriedRepoActionUpgradeFromVersionRef,
        version_ref: &str,
    ) -> Self {
        match (
            queried_tag_comment,
            &queried_version_ref.tag_ref,
            &queried_version_ref.commit_oid,
            &queried_version_ref.head_ref,
        ) {
            // `@sha # tag`
            (Some(tc_tag), None, Some(vr_sha), None) => {
                if &tc_tag.commit_oid == vr_sha {
                    Self::Tag(GitRepoTag::from(tc_tag))
                } else {
                    Self::CommitOid(vr_sha.clone())
                }
            }
            // `@tag`
            (_, Some(vr_tag), _, _) => Self::Tag(GitRepoTag::from(vr_tag)),
            // `@sha`
            (None, None, Some(vr_sha), _) => Self::CommitOid(vr_sha.clone()),
            // `@branch`
            (None, None, None, Some(vr_branch)) => Self::Branch(GitRepoBranch::from(vr_branch)),
            // who knows
            _ => Self::Unresolved(version_ref.to_string()),
        }
    }
}

impl From<&QueriedRepoRef> for GitRepoBranch {
    fn from(branch: &QueriedRepoRef) -> Self {
        Self {
            commit_oid: branch.commit_oid.clone(),
            branch_name: branch.name.clone(),
        }
    }
}

impl From<&QueriedRepoRef> for GitRepoTag {
    fn from(tag: &QueriedRepoRef) -> Self {
        Self {
            commit_oid: tag.commit_oid.clone(),
            tag_name: tag.name.clone(),
        }
    }
}

impl From<&QueriedRepoRef> for RepoActionSourceVersion {
    fn from(tag: &QueriedRepoRef) -> Self {
        Self::Tag(GitRepoTag::from(tag))
    }
}
