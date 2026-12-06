use std::{collections::HashMap, fmt};

use serde::{
    Deserialize, Deserializer,
    de::{MapAccess, Visitor},
};

use crate::{
    GitHubRepoAction,
    github::graphql::{
        alias::{RepoActionUpgradeGraphAlias, parse_graph_alias},
        graph::{
            repo_action_from::QueriedRepoActionUpgradeFromTagComment,
            repo_action_from::QueriedRepoActionUpgradeFromVersionRef,
            repo_action_to::QueriedRepoActionUpgradeTo,
        },
    },
};

#[derive(Debug)]
pub struct QueriedData {
    pub repo_action_upgrade_from_tag_comment:
        RepoActionVersions<QueriedRepoActionUpgradeFromTagComment>,
    pub repo_action_upgrade_from_version_ref:
        RepoActionVersions<QueriedRepoActionUpgradeFromVersionRef>,
    pub repo_action_upgrade_to: HashMap<GitHubRepoAction, QueriedRepoActionUpgradeTo>,
}

impl<'de> Deserialize<'de> for QueriedData {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(QueriedDataVisitor)
    }
}

type RepoActionVersions<T> = HashMap<GitHubRepoAction, HashMap<String, T>>;

struct QueriedDataVisitor;

impl<'de> Visitor<'de> for QueriedDataVisitor {
    type Value = QueriedData;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("QueriedData")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut repo_action_upgrade_from_tag_comment: RepoActionVersions<
            QueriedRepoActionUpgradeFromTagComment,
        > = HashMap::new();
        let mut repo_action_upgrade_from_version_ref: RepoActionVersions<
            QueriedRepoActionUpgradeFromVersionRef,
        > = HashMap::new();
        let mut repo_action_upgrade_to: HashMap<GitHubRepoAction, QueriedRepoActionUpgradeTo> =
            HashMap::new();

        while let Some(graph_alias_str) = map.next_key::<String>()? {
            match parse_graph_alias(&graph_alias_str) {
                RepoActionUpgradeGraphAlias::To(repo_action) => {
                    if let Some(value) = map.next_value::<Option<QueriedRepoActionUpgradeTo>>()? {
                        repo_action_upgrade_to.insert(repo_action, value);
                    }
                }
                RepoActionUpgradeGraphAlias::FromTagComment(repo_action, version) => {
                    if let Some(value) =
                        map.next_value::<Option<QueriedRepoActionUpgradeFromTagComment>>()?
                    {
                        repo_action_upgrade_from_tag_comment
                            .entry(repo_action)
                            .or_default()
                            .insert(version, value);
                    }
                }
                RepoActionUpgradeGraphAlias::FromVersionRef(repo_action, version) => {
                    if let Some(value) =
                        map.next_value::<Option<QueriedRepoActionUpgradeFromVersionRef>>()?
                    {
                        repo_action_upgrade_from_version_ref
                            .entry(repo_action)
                            .or_default()
                            .insert(version, value);
                    }
                }
            }
        }
        Ok(QueriedData {
            repo_action_upgrade_from_tag_comment,
            repo_action_upgrade_from_version_ref,
            repo_action_upgrade_to,
        })
    }
}
