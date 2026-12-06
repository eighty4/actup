use serde_json::{from_str, json, to_string_pretty};

use crate::{GitHubRepoAction, github::graphql::graph::queried_data::QueriedData};

#[test]
fn test_deserialize_queried_repo_action_upgrade_to() {
    let json_string = to_string_pretty(&json!({
        "_616374696f6e73_636865636b6f7574_": {
            "latestRelease": null,
            "refs": {
                "edges": null
            }
        }
    }))
    .unwrap();

    let result = from_str::<QueriedData>(&json_string);
    assert!(result.is_ok());
    let queried_data = result.unwrap();
    assert!(
        queried_data
            .repo_action_upgrade_to
            .contains_key(&GitHubRepoAction {
                owner: "actions".into(),
                repo: "checkout".into(),
                subpath: None,
            })
    );
}

#[test]
fn test_deserialize_queried_repo_action_upgrade_from() {
    let json_string = to_string_pretty(&json!({
        "_616374696f6e73_636865636b6f7574__vr33333333333333333333333333333333333333333333333333333333333333333333333333333333": {
            "object": null,
            "ref": null,
        },
        "_616374696f6e73_636865636b6f7574__tc7633": {
            "ref": null,
        }
    }))
    .unwrap();

    let result = from_str::<QueriedData>(&json_string);
    assert!(result.is_ok());
    let queried_data = result.unwrap();
    assert!(
        queried_data
            .repo_action_upgrade_from_tag_comment
            .get(&GitHubRepoAction {
                owner: "actions".into(),
                repo: "checkout".into(),
                subpath: None,
            })
            .map(|versions| versions.contains_key("v3"))
            .unwrap_or(false)
    );
    assert!(
        queried_data
            .repo_action_upgrade_from_version_ref
            .get(&GitHubRepoAction {
                owner: "actions".into(),
                repo: "checkout".into(),
                subpath: None,
            })
            .map(|versions| versions.contains_key("3333333333333333333333333333333333333333"))
            .unwrap_or(false)
    );
}

#[test]
fn test_deserialize_queried_data_when_repo_does_not_exist() {
    let json_string = to_string_pretty(&json!({
        "_616374696f6e73_636865636b6f7574_": null,
        "_616374696f6e73_636865636b6f7574__tc7633": null,
        "_616374696f6e73_636865636b6f7574__vr33333333333333333333333333333333333333333333333333333333333333333333333333333333": null,
    }))
    .unwrap();

    let result = from_str::<QueriedData>(&json_string);
    assert!(result.is_ok());
    let queried_data = result.unwrap();
    assert!(queried_data.repo_action_upgrade_to.is_empty());
    assert!(queried_data.repo_action_upgrade_from_tag_comment.is_empty());
    assert!(queried_data.repo_action_upgrade_from_version_ref.is_empty());
}
