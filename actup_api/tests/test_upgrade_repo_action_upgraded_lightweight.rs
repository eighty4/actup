use std::sync::Arc;

use actup_api::*;
use serde_json::json;

use crate::http::MockHttpTransport;

mod http;

#[test]
fn test_lightweight_upgrade_to_latest_release_tag() {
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
            }
        }
    });

    let result = perform_upgrade(UpgradeActions {
        gh_token: String::new(),
        http_transport: MockHttpTransport::json_200(graphql_json),
        specificity: UpgradeActionsSpecificity::Lightweight,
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
                                RepoActionSourceVersion::Unresolved("v3".into()),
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
fn test_lightweight_upgrade_to_semver_tag_refs() {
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
        }
    });

    let result = perform_upgrade(UpgradeActions {
        gh_token: String::new(),
        http_transport: MockHttpTransport::json_200(graphql_json),
        specificity: UpgradeActionsSpecificity::Lightweight,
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
                                RepoActionSourceVersion::Unresolved("v3".into()),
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
