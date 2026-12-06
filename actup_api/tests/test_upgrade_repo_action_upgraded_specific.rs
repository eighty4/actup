use std::sync::Arc;

use actup_api::*;
use serde_json::json;

use crate::http::MockHttpTransport;

mod http;

#[test]
fn test_specific_from_upgrade_to_latest_release_tag() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - uses: actions/checkout@v3
      - run: ls
"#;

    let graphql_json = json!({
        "data": {
            "_616374696f6e73_636865636b6f7574_": {
                "latestRelease": {
                    "tagCommit": {
                        "oid": "8888888888888888888888888888888888888888"
                    },
                    "tagName": "v8.6.7"
                },
                "refs": {
                    "edges": null
                }
            },
            "_616374696f6e73_636865636b6f7574__vr7633": {
                "object": null,
                "tag": {
                    "name": "v3",
                    "target": {
                        "__typename": "Commit",
                        "oid": "3333333333333333333333333333333333333333"
                    }
                }
            }
        }
    });

    let result = perform_upgrade(UpgradeActions {
        gh_token: String::new(),
        http_transport: MockHttpTransport::json_200(graphql_json),
        specificity: UpgradeActionsSpecificity::ExactFromRefs,
        workflows: vec![workflow.to_string()],
    })
    .unwrap();

    assert_eq!(result.len(), 1);
    match &result[0] {
        WorkflowUpgradeResult::Upgraded(upgraded_workflow) => {
            assert_eq!(
                upgraded_workflow,
                &UpgradedWorkflow {
                    repo_actions: vec![
                        UpgradedRepoAction {
                            location: Arc::new(GitHubRepoAction {
                                owner: "actions".into(),
                                repo: "checkout".into(),
                                subpath: None,
                            }),
                            from: vec![
                                RepoActionSourceVersion::Tag(GitRepoTag {
                                    commit_oid: "3333333333333333333333333333333333333333".into(),
                                    tag_name: "v3".into(),
                                }),
                            ],
                            to: RepoActionUpgradeResult::Upgraded(GitRepoTag {
                                commit_oid: "8888888888888888888888888888888888888888".into(),
                                tag_name: "v8.6.7".into(),
                            }),
                        }
                    ],
                    yaml_content: "\njobs:\n  do_something:\n    steps:\n      - uses: actions/checkout@8888888888888888888888888888888888888888 # v8.6.7\n      - run: ls\n".into(),
                },
            );
        }
        _ => panic!("expected WorkflowUpgradeResult::Upgraded"),
    };
}

#[test]
fn test_specific_from_upgrade_to_semver_tag_refs() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - uses: actions/checkout@v3
      - run: ls
"#;

    let graphql_json = json!({
        "data": {
            "_616374696f6e73_636865636b6f7574_": {
                "latestRelease": null,
                "refs": {
                    "edges": [{
                        "node": {
                            "name": "v8.6.7",
                            "target": {
                                "__typename": "Commit",
                                "oid": "8888888888888888888888888888888888888888"
                            }
                        }
                    }]
                }
            },
            "_616374696f6e73_636865636b6f7574__vr7633": {
                "object": null,
                "tag": {
                    "name": "v7.7.7",
                    "target": {
                        "__typename": "Commit",
                        "oid": "3333333333333333333333333333333333333333"
                    }
                }
            }
        }
    });

    let result = perform_upgrade(UpgradeActions {
        gh_token: String::new(),
        http_transport: MockHttpTransport::json_200(graphql_json),
        specificity: UpgradeActionsSpecificity::ExactFromRefs,
        workflows: vec![workflow.to_string()],
    })
    .unwrap();

    assert_eq!(result.len(), 1);
    match &result[0] {
        WorkflowUpgradeResult::Upgraded(upgraded_workflow) => {
            assert_eq!(
                upgraded_workflow,
                &UpgradedWorkflow {
                    repo_actions: vec![
                        UpgradedRepoAction {
                            location: Arc::new(GitHubRepoAction {
                                owner: "actions".into(),
                                repo: "checkout".into(),
                                subpath: None,
                            }),
                            from: vec![
                                RepoActionSourceVersion::Tag(GitRepoTag{
                                    commit_oid: "3333333333333333333333333333333333333333".into(),
                                    tag_name: "v7.7.7".into(),
                                }),
                            ],
                            to: RepoActionUpgradeResult::Upgraded(GitRepoTag {
                                commit_oid: "8888888888888888888888888888888888888888".into(),
                                tag_name: "v8.6.7".into(),
                            }),
                        }
                    ],
                    yaml_content: "\njobs:\n  do_something:\n    steps:\n      - uses: actions/checkout@8888888888888888888888888888888888888888 # v8.6.7\n      - run: ls\n".into(),
                },
            );
        }
        _ => panic!("expected WorkflowUpgradeResult::Upgraded"),
    };
}

#[test]
fn test_specific_from_upgrade_to_latest_version_over_higher_semver_tag() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - uses: actions/checkout@v3
      - run: ls
"#;

    let graphql_json = json!({
        "data": {
            "_616374696f6e73_636865636b6f7574_": {
                "latestRelease": {
                    "tagCommit": {
                        "oid": "8888888888888888888888888888888888888888"
                    },
                    "tagName": "v8.6.7"
                },
                "refs": {
                    "edges": [{
                        "node": {
                            "name": "v8.7.7",
                            "target": {
                                "__typename": "Commit",
                                "oid": "8888888888888888888888888888888888888888"
                            }
                        }
                    }]
                }
            },
            "_616374696f6e73_636865636b6f7574__vr7633": {
                "object": null,
                "tag": {
                    "name": "v7.7.7",
                    "target": {
                        "__typename": "Commit",
                        "oid": "3333333333333333333333333333333333333333"
                    }
                }
            }
        }
    });

    let result = perform_upgrade(UpgradeActions {
        gh_token: String::new(),
        http_transport: MockHttpTransport::json_200(graphql_json),
        specificity: UpgradeActionsSpecificity::ExactFromRefs,
        workflows: vec![workflow.to_string()],
    })
    .unwrap();

    assert_eq!(result.len(), 1);
    match &result[0] {
        WorkflowUpgradeResult::Upgraded(upgraded_workflow) => {
            assert_eq!(
                upgraded_workflow,
                &UpgradedWorkflow {
                    repo_actions: vec![
                        UpgradedRepoAction {
                            location: Arc::new(GitHubRepoAction {
                                owner: "actions".into(),
                                repo: "checkout".into(),
                                subpath: None,
                            }),
                            from: vec![
                                RepoActionSourceVersion::Tag(GitRepoTag{
                                    commit_oid: "3333333333333333333333333333333333333333".into(),
                                    tag_name: "v7.7.7".into(),
                                }),
                            ],
                            to: RepoActionUpgradeResult::Upgraded(GitRepoTag {
                                commit_oid: "8888888888888888888888888888888888888888".into(),
                                tag_name: "v8.6.7".into(),
                            }),
                        }
                    ],
                    yaml_content: "\njobs:\n  do_something:\n    steps:\n      - uses: actions/checkout@8888888888888888888888888888888888888888 # v8.6.7\n      - run: ls\n".into(),
                },
            );
        }
        _ => panic!("expected WorkflowUpgradeResult::Upgraded"),
    };
}

#[test]
fn test_specific_from_upgrade_from_commit_hash_that_is_not_a_tagged_commit() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - uses: actions/checkout@3333333333333333333333333333333333333333
      - run: ls
"#;

    let graphql_json = json!({
        "data": {
            "_616374696f6e73_636865636b6f7574_": {
                "latestRelease": null,
                "refs": {
                    "edges": [{
                        "node": {
                            "name": "v8.6.7",
                            "target": {
                                "__typename": "Commit",
                                "oid": "8888888888888888888888888888888888888888"
                            }
                        }
                    }]
                }
            },
            "_616374696f6e73_636865636b6f7574__vr33333333333333333333333333333333333333333333333333333333333333333333333333333333": {
                "object": {
                    "__typename": "Commit",
                    "oid": "3333333333333333333333333333333333333333"
                },
                "tag": null
            }
        }
    });

    let result = perform_upgrade(UpgradeActions {
        gh_token: String::new(),
        http_transport: MockHttpTransport::json_200(graphql_json),
        specificity: UpgradeActionsSpecificity::ExactFromRefs,
        workflows: vec![workflow.to_string()],
    })
    .unwrap();

    assert_eq!(result.len(), 1);
    match &result[0] {
        WorkflowUpgradeResult::Upgraded(upgraded_workflow) => {
            assert_eq!(
                upgraded_workflow,
                &UpgradedWorkflow {
                    repo_actions: vec![
                        UpgradedRepoAction {
                            location: Arc::new(GitHubRepoAction {
                                owner: "actions".into(),
                                repo: "checkout".into(),
                                subpath: None,
                            }),
                            from: vec![
                                RepoActionSourceVersion::CommitOid("3333333333333333333333333333333333333333".into()),
                            ],
                            to: RepoActionUpgradeResult::Upgraded(GitRepoTag {
                                commit_oid: "8888888888888888888888888888888888888888".into(),
                                tag_name: "v8.6.7".into(),
                            }),
                        }
                    ],
                    yaml_content: "\njobs:\n  do_something:\n    steps:\n      - uses: actions/checkout@8888888888888888888888888888888888888888 # v8.6.7\n      - run: ls\n".into(),
                },
            );
        }
        _ => panic!("expected WorkflowUpgradeResult::Upgraded"),
    };
}

#[test]
fn test_specific_from_upgrade_from_commit_hash_of_a_tagged_commit() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - uses: actions/checkout@3333333333333333333333333333333333333333 # v3.2.1
      - run: ls
"#;

    let graphql_json = json!({
        "data": {
            "_616374696f6e73_636865636b6f7574_": {
                "latestRelease": null,
                "refs": {
                    "edges": [{
                        "node": {
                            "name": "v8.6.7",
                            "target": {
                                "__typename": "Commit",
                                "oid": "8888888888888888888888888888888888888888"
                            }
                        }
                    }]
                }
            },
            "_616374696f6e73_636865636b6f7574__vr33333333333333333333333333333333333333333333333333333333333333333333333333333333": {
                "object": {
                    "__typename": "Commit",
                    "oid": "3333333333333333333333333333333333333333"
                },
                "tag": null
            },
            "_616374696f6e73_636865636b6f7574__tc76332e322e31": {
                "tag": {
                    "name": "v3.2.1",
                    "target": {
                        "__typename": "Commit",
                        "oid": "3333333333333333333333333333333333333333"
                    }
                }
            }
        }
    });

    let result = perform_upgrade(UpgradeActions {
        gh_token: String::new(),
        http_transport: MockHttpTransport::json_200(graphql_json),
        specificity: UpgradeActionsSpecificity::ExactFromRefs,
        workflows: vec![workflow.to_string()],
    })
    .unwrap();

    assert_eq!(result.len(), 1);
    match &result[0] {
        WorkflowUpgradeResult::Upgraded(upgraded_workflow) => {
            assert_eq!(
                upgraded_workflow,
                &UpgradedWorkflow {
                    repo_actions: vec![
                        UpgradedRepoAction {
                            location: Arc::new(GitHubRepoAction {
                                owner: "actions".into(),
                                repo: "checkout".into(),
                                subpath: None,
                            }),
                            from: vec![
                                RepoActionSourceVersion::Tag(GitRepoTag { commit_oid: "3333333333333333333333333333333333333333".into(), tag_name: "v3.2.1".into() }),
                            ],
                            to: RepoActionUpgradeResult::Upgraded(GitRepoTag {
                                commit_oid: "8888888888888888888888888888888888888888".into(),
                                tag_name: "v8.6.7".into(),
                            }),
                        }
                    ],
                    yaml_content: "\njobs:\n  do_something:\n    steps:\n      - uses: actions/checkout@8888888888888888888888888888888888888888 # v8.6.7\n      - run: ls\n".into(),
                },
            );
        }
        _ => panic!("expected WorkflowUpgradeResult::Upgraded"),
    };
}
