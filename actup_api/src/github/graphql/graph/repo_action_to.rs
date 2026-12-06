use std::str::FromStr;

use serde::{Deserialize, Deserializer};

use crate::{github::graphql::graph::QueriedRepoRef, semver::Semver};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueriedRepoActionUpgradeTo {
    #[serde(deserialize_with = "de_latest_release")]
    pub latest_release: Option<QueriedRepoRef>,
    #[serde(deserialize_with = "de_semver_tags", rename = "refs")]
    pub semver_tags: Vec<QueriedRepoRef>,
}

fn de_latest_release<'de, D>(deserializer: D) -> Result<Option<QueriedRepoRef>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Debug, Clone, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct Release {
        pub tag_commit: Commit,
        pub tag_name: String,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct Commit {
        pub oid: String,
    }

    Option::<Release>::deserialize(deserializer).map(|release| {
        release.map(|release| QueriedRepoRef {
            commit_oid: release.tag_commit.oid,
            name: release.tag_name,
        })
    })
}

fn de_semver_tags<'de, D>(deserializer: D) -> Result<Vec<QueriedRepoRef>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    struct Refs {
        edges: Option<Vec<Option<Edge>>>,
    }

    #[derive(Deserialize)]
    struct Edge {
        node: Option<QueriedRepoRef>,
    }

    Refs::deserialize(deserializer).map(|refs| {
        let mut semver_parsed: Vec<(Semver, QueriedRepoRef)> = refs
            .edges
            .unwrap_or_default()
            .into_iter()
            .flatten()
            .filter_map(|edge| edge.node)
            .filter_map(|node| {
                Semver::from_str(&node.name)
                    .ok()
                    .map(|semver| (semver, node))
            })
            .collect();
        semver_parsed.sort_by(|(a, _), (b, _)| a.cmp(b).reverse());
        semver_parsed.into_iter().map(|(_, tag)| tag).collect()
    })
}
