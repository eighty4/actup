use serde_json::{json, to_string_pretty};

use crate::github::graphql::graph::{
    QueriedRepoActionUpgradeFromTagComment, QueriedRepoActionUpgradeFromVersionRef,
};

#[test]
fn test_deserialize_queried_repo_action_upgrade_from_tag_comment_with_lightweight_tag() {
    let json_string = to_string_pretty(&json!({
        "tag": {
            "name": "v5",
            "target": {
                "__typename": "Commit",
                "oid": "ace135z0"
            }
        }
    }))
    .unwrap();

    match serde_json::from_str::<QueriedRepoActionUpgradeFromTagComment>(&json_string)
        .unwrap()
        .tag_ref
    {
        Some(semver_tag) => {
            assert_eq!(semver_tag.commit_oid, "ace135z0");
            assert_eq!(semver_tag.name, "v5");
        }
        None => panic!(),
    };
}

#[test]
fn test_deserialize_queried_repo_action_upgrade_from_tag_comment_with_annotated_tag() {
    let json_string = to_string_pretty(&json!({
        "tag": {
            "name": "v5",
            "target": {
                "__typename": "Tag",
                "oid": "abababab",
                "target": {
                    "oid": "ace135z0"
                }
            }
        }
    }))
    .unwrap();

    match serde_json::from_str::<QueriedRepoActionUpgradeFromTagComment>(&json_string)
        .unwrap()
        .tag_ref
    {
        Some(semver_tag) => {
            assert_eq!(semver_tag.commit_oid, "ace135z0");
            assert_eq!(semver_tag.name, "v5");
        }
        None => panic!(),
    };
}

#[test]
fn test_deserialize_queried_repo_action_upgrade_from_tag_comment_with_null() {
    let json_string = to_string_pretty(&json!({
        "tag": null,
    }))
    .unwrap();

    assert!(
        serde_json::from_str::<QueriedRepoActionUpgradeFromTagComment>(&json_string)
            .unwrap()
            .tag_ref
            .is_none()
    );
}

#[test]
fn test_deserialize_queried_repo_action_upgrade_from_version_ref_with_commit() {
    let json_string = to_string_pretty(&json!({
        "object": {
            "__typename": "Commit",
            "oid": "ace135z0",
        },
        "tag": null
    }))
    .unwrap();

    match serde_json::from_str::<QueriedRepoActionUpgradeFromVersionRef>(&json_string)
        .unwrap()
        .commit_oid
    {
        Some(commit_oid) => {
            assert_eq!(commit_oid, "ace135z0");
        }
        None => panic!(),
    };
}

#[test]
fn test_deserialize_queried_repo_action_upgrade_from_version_ref_with_non_commit() {
    let json_string = to_string_pretty(&json!({
        "object": {
            "__typename": "Tree"
        },
        "tag": null
    }))
    .unwrap();

    let result =
        serde_json::from_str::<QueriedRepoActionUpgradeFromVersionRef>(&json_string).unwrap();
    assert!(result.commit_oid.is_none());
    assert!(result.tag_ref.is_none());
}

#[test]
fn test_deserialize_queried_repo_action_upgrade_from_version_ref_branch() {
    let json_string = to_string_pretty(&json!({
        "head": {
            "name": "main",
            "target": {
                "__typename": "Commit",
                "oid": "ace135z0"
            }
        },
        "object": null,
        "tag": null
    }))
    .unwrap();

    let result =
        serde_json::from_str::<QueriedRepoActionUpgradeFromVersionRef>(&json_string).unwrap();
    assert!(result.commit_oid.is_none());
    assert!(result.tag_ref.is_none());
    match result.head_ref {
        Some(semver_tag) => {
            assert_eq!(semver_tag.commit_oid, "ace135z0");
            assert_eq!(semver_tag.name, "main");
        }
        None => panic!(),
    };
}

#[test]
fn test_deserialize_queried_repo_action_upgrade_from_version_ref_with_lightweight_tag() {
    let json_string = to_string_pretty(&json!({
        "object": null,
        "head": null,
        "tag": {
            "name": "v5",
            "target": {
                "__typename": "Commit",
                "oid": "ace135z0"
            }
        }
    }))
    .unwrap();

    let result =
        serde_json::from_str::<QueriedRepoActionUpgradeFromVersionRef>(&json_string).unwrap();
    assert!(result.commit_oid.is_none());
    match result.tag_ref {
        Some(semver_tag) => {
            assert_eq!(semver_tag.commit_oid, "ace135z0");
            assert_eq!(semver_tag.name, "v5");
        }
        None => panic!(),
    };
}

#[test]
fn test_deserialize_queried_repo_action_upgrade_from_version_ref_with_annotated_tag() {
    let json_string = to_string_pretty(&json!({
        "object": null,
        "head": null,
        "tag": {
            "name": "v5",
            "target": {
                "__typename": "Tag",
                "oid": "abababab",
                "target": {
                    "oid": "ace135z0"
                }
            }
        }
    }))
    .unwrap();

    let result =
        serde_json::from_str::<QueriedRepoActionUpgradeFromVersionRef>(&json_string).unwrap();
    assert!(result.commit_oid.is_none());
    match result.tag_ref {
        Some(semver_tag) => {
            assert_eq!(semver_tag.commit_oid, "ace135z0");
            assert_eq!(semver_tag.name, "v5");
        }
        None => panic!(),
    };
}

#[test]
fn test_deserialize_queried_repo_action_upgrade_from_version_ref_with_nulls() {
    let json_string = to_string_pretty(&json!({
        "object": null,
        "tag": null,
        "head": null,
    }))
    .unwrap();

    let result =
        serde_json::from_str::<QueriedRepoActionUpgradeFromVersionRef>(&json_string).unwrap();
    assert!(result.commit_oid.is_none());
    assert!(result.tag_ref.is_none());
    assert!(result.head_ref.is_none());
}
