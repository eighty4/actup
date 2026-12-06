use serde_json::{from_str, json, to_string_pretty};

use crate::github::graphql::graph::{QueriedRepoActionUpgradeTo, QueriedRepoRef};

#[test]
fn test_deserialize_queried_repo_action_upgrade_to_with_release() {
    let json_string = to_string_pretty(&json!({
        "latestRelease": {
            "tagCommit": {
                "oid": "ace135z0",
            },
            "tagName": "v19",
        },
        "refs": {
            "edges": [
                {
                    "node": {
                        "name": "v19",
                        "target": {
                            "__typename": "Commit",
                            "oid": "ace135z0",
                        }
                    }
                }
            ],
        }
    }))
    .unwrap();

    let result = from_str::<QueriedRepoActionUpgradeTo>(&json_string);
    assert!(result.is_ok());
    let result = result.unwrap();
    assert!(result.latest_release.is_some());
    let latest_release: QueriedRepoRef = result.latest_release.unwrap();
    assert_eq!(latest_release.commit_oid, "ace135z0".to_string());
    assert_eq!(latest_release.name, "v19".to_string());
}

#[test]
fn test_deserialize_queried_repo_action_upgrade_to_with_null_release() {
    let json_string = to_string_pretty(&json!({
        "latestRelease": null,
        "refs": {
            "edges": null,
        }
    }))
    .unwrap();

    let result = from_str::<QueriedRepoActionUpgradeTo>(&json_string);
    assert!(result.is_ok());
    let result = result.unwrap();
    assert!(result.latest_release.is_none());
}

#[test]
fn test_deserialize_queried_repo_action_upgrade_to_with_lightweight_tags_semver_sorted() {
    let json_string = to_string_pretty(&json!({
        "latestRelease": null,
        "refs": {
            "edges": [{
                "node": {
                    "name": "v1.2.3",
                    "target": {
                        "__typename": "Commit",
                        "oid": "123aaaaa"
                    }
                }
            }, {
                "node": {
                    "name": "v3.2.3",
                    "target": {
                        "__typename": "Commit",
                        "oid": "323aaaaa"
                    }
                }
            }, {
                "node": {
                    "name": "v2.2.3",
                    "target": {
                        "__typename": "Commit",
                        "oid": "223aaaaa"
                    }
                }
            }],
        }
    }))
    .unwrap();

    let result = from_str::<QueriedRepoActionUpgradeTo>(&json_string);
    assert!(result.is_ok());
    let result = result.unwrap();
    assert_eq!(result.semver_tags.len(), 3);
    assert_eq!(&result.semver_tags[0].commit_oid, "323aaaaa");
    assert_eq!(&result.semver_tags[0].name, "v3.2.3");
    assert_eq!(&result.semver_tags[1].commit_oid, "223aaaaa");
    assert_eq!(&result.semver_tags[1].name, "v2.2.3");
    assert_eq!(&result.semver_tags[2].commit_oid, "123aaaaa");
    assert_eq!(&result.semver_tags[2].name, "v1.2.3");
}

#[test]
fn test_deserialize_queried_repo_action_upgrade_to_with_annotated_tags_semver_sorted() {
    let json_string = to_string_pretty(&json!({
        "latestRelease": null,
        "refs": {
            "edges": [{
                "node": {
                    "name": "v1.2.3",
                    "target": {
                        "__typename": "Tag",
                        "oid": "abababab",
                        "target": {
                            "oid": "abababab"
                        }
                    }
                }
            }, {
                "node": {
                    "name": "v3.2.3",
                    "target": {
                        "__typename": "Tag",
                        "oid": "abababab",
                        "target": {
                            "oid": "abababab"
                        }
                    }
                }
            }, {
                "node": {
                    "name": "v2.2.3",
                    "target": {
                        "__typename": "Commit",
                        "oid": "abababab",
                        "target": {
                            "oid": "abababab"
                        }
                    }
                }
            }],
        }
    }))
    .unwrap();

    let result = from_str::<QueriedRepoActionUpgradeTo>(&json_string);
    assert!(result.is_ok());
    let result = result.unwrap();
    assert_eq!(result.semver_tags.len(), 3);
    assert_eq!(&result.semver_tags[0].commit_oid, "abababab");
    assert_eq!(&result.semver_tags[0].name, "v3.2.3");
    assert_eq!(&result.semver_tags[1].commit_oid, "abababab");
    assert_eq!(&result.semver_tags[1].name, "v2.2.3");
    assert_eq!(&result.semver_tags[2].commit_oid, "abababab");
    assert_eq!(&result.semver_tags[2].name, "v1.2.3");
}

#[test]
fn test_deserialize_queried_repo_action_upgrade_to_with_null_ref_edges() {
    let json_string = to_string_pretty(&json!({
        "latestRelease": null,
        "refs": {
            "edges": null,
        }
    }))
    .unwrap();

    let result = from_str::<QueriedRepoActionUpgradeTo>(&json_string);
    assert!(result.is_ok());
    let result = result.unwrap();
    assert!(result.semver_tags.is_empty());
}

#[test]
fn test_deserialize_queried_repo_action_upgrade_to_with_null_ref_edge() {
    let json_string = to_string_pretty(&json!({
        "latestRelease": null,
        "refs": {
            "edges": [null],
        }
    }))
    .unwrap();

    let result = from_str::<QueriedRepoActionUpgradeTo>(&json_string);
    assert!(result.is_ok());
    let result = result.unwrap();
    assert!(result.semver_tags.is_empty());
}

#[test]
fn test_deserialize_queried_repo_action_upgrade_to_with_null_ref_node() {
    let json_string = to_string_pretty(&json!({
        "latestRelease": null,
        "refs": {
            "edges": [{
                "node": null
            }],
        }
    }))
    .unwrap();

    let result = from_str::<QueriedRepoActionUpgradeTo>(&json_string);
    assert!(result.is_ok());
    let result = result.unwrap();
    assert!(result.semver_tags.is_empty());
}
