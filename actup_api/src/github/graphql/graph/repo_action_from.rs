use serde::{Deserialize, Deserializer};

use crate::github::graphql::graph::QueriedRepoRef;

#[derive(Debug, Clone, Deserialize)]
pub struct QueriedRepoActionUpgradeFromVersionRef {
    #[serde(deserialize_with = "de_commit_object", rename = "object")]
    pub commit_oid: Option<String>,
    #[serde(rename = "head")]
    pub head_ref: Option<QueriedRepoRef>,
    #[serde(rename = "tag")]
    pub tag_ref: Option<QueriedRepoRef>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct QueriedRepoActionUpgradeFromTagComment {
    #[serde(default, rename = "tag")]
    pub tag_ref: Option<QueriedRepoRef>,
}

fn de_commit_object<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(tag = "__typename")]
    pub enum Object {
        Commit(Commit),
        #[serde(other)]
        Other,
    }

    #[derive(Deserialize)]
    pub struct Commit {
        pub oid: String,
    }

    Option::<Object>::deserialize(deserializer).map(|object| {
        object.and_then(|object| match object {
            Object::Commit(commit) => Some(commit.oid),
            _ => None,
        })
    })
}
