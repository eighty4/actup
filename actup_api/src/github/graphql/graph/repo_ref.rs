use serde::{Deserialize, Deserializer};

#[derive(Debug, Clone, Deserialize)]
pub struct QueriedRepoRef {
    #[serde(rename = "target", deserialize_with = "de_ref_target")]
    pub commit_oid: String,
    #[serde(rename = "name")]
    pub name: String,
}

fn de_ref_target<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(tag = "__typename")]
    pub enum Target {
        // Lightweight tag
        Commit(Commit),
        // Annotated tag
        Tag(Tag),
        #[serde(other)]
        Other,
    }

    #[derive(Deserialize)]
    pub struct Tag {
        pub target: Commit,
    }

    #[derive(Deserialize)]
    pub struct Commit {
        pub oid: String,
    }

    Target::deserialize(deserializer).map(|target| {
        use Target::*;
        match target {
            Commit(target) => target.oid,
            Tag(tag) => tag.target.oid,
            Other => panic!(),
        }
    })
}
