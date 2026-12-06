use actup_api::*;
use serde_json::json;

use crate::http::MockHttpTransport;

mod http;

#[test]
fn test_lightweight_upgrade_repo_action_already_up_to_date() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - uses: actions/checkout@3434343434343434343434343434343434343434 # v1.2.3
      - uses: acciones/menudo@3333333333333333333333333333333333333333 # v8.6.7
"#;

    let graphql_json = json!({
        "data": {
            // acciones/menudo
            "_616374696f6e73_636865636b6f7574_": {
                "latestRelease": {
                    "tagCommit": {
                        "oid": "3333333333333333333333333333333333333333"
                    },
                    "tagName": "v2.2.2"
                },
                "refs": {
                    "edges": null
                }
            },
            // actions/checkout
            "_616363696f6e6573_6d656e75646f_": {
                "latestRelease": {
                    "tagCommit": {
                        "oid": "3333333333333333333333333333333333333333"
                    },
                    "tagName": "v8.6.7"
                },
                "refs": {
                    "edges": null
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
                &upgraded_workflow.yaml_content,
                "\njobs:\n  do_something:\n    steps:\n      - uses: actions/checkout@3333333333333333333333333333333333333333 # v2.2.2\n      - uses: acciones/menudo@3333333333333333333333333333333333333333 # v8.6.7\n"
            );
            let menudo = upgraded_workflow
                .repo_actions
                .iter()
                .find(|repo_action| repo_action.location.repo == "menudo")
                .unwrap();
            assert_eq!(
                menudo.from,
                vec![RepoActionSourceVersion::Tag(GitRepoTag {
                    commit_oid: "3333333333333333333333333333333333333333".into(),
                    tag_name: "v8.6.7".into(),
                })],
            );
            assert_eq!(menudo.to, RepoActionUpgradeResult::AlreadyUpToDate);
            let checkout = upgraded_workflow
                .repo_actions
                .iter()
                .find(|repo_action| repo_action.location.repo == "checkout")
                .unwrap();
            assert_eq!(
                checkout.to,
                RepoActionUpgradeResult::Upgraded(GitRepoTag {
                    commit_oid: "3333333333333333333333333333333333333333".into(),
                    tag_name: "v2.2.2".into(),
                })
            );
        }
        _ => panic!("expected WorkflowUpgradeResult::Upgraded"),
    };
}

#[test]
fn test_specific_upgrade_repo_action_already_up_to_date() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - uses: actions/checkout@3434343434343434343434343434343434343434 # v1.2.3
      - uses: acciones/menudo@3333333333333333333333333333333333333333 # v8.6.7
"#;

    let graphql_json = json!({
        "data": {
            // acciones/menudo
            "_616374696f6e73_636865636b6f7574_": {
                "latestRelease": {
                    "tagCommit": {
                        "oid": "3333333333333333333333333333333333333333"
                    },
                    "tagName": "v2.2.2"
                },
                "refs": {
                    "edges": null
                }
            },
            // actions/checkout
            "_616363696f6e6573_6d656e75646f_": {
                "latestRelease": {
                    "tagCommit": {
                        "oid": "3333333333333333333333333333333333333333"
                    },
                    "tagName": "v8.6.7"
                },
                "refs": {
                    "edges": null
                }
            },
            // acciones/menudo
            "_616374696f6e73_636865636b6f7574__vr34343434343434343434343434343434343434343434343434343434343434343434343434343434": {
                "object": {
                    "__typename": "Commit",
                    "oid": "4444444444444444444444444444444444444444"
                },
                "tag": null
            },
            // actions/checkout
            "_616363696f6e6573_6d656e75646f__vr33333333333333333333333333333333333333333333333333333333333333333333333333333333": {
                "object": {
                    "__typename": "Commit",
                    "oid": "3333333333333333333333333333333333333333"
                },
                "tag": null
            },
            // acciones/menudo
            "_616374696f6e73_636865636b6f7574__tc76312e322e33": {
                "tag": {
                    "name": "v1.2.3",
                    "target": {
                        "__typename": "Commit",
                        "oid": "3434343434343434343434343434343434343434"
                    }
                }
            },
            // actions/checkout
            "_616363696f6e6573_6d656e75646f__tc76382e362e37": {
                "tag": {
                    "name": "v8.6.7",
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
                &upgraded_workflow.yaml_content,
                "\njobs:\n  do_something:\n    steps:\n      - uses: actions/checkout@3333333333333333333333333333333333333333 # v2.2.2\n      - uses: acciones/menudo@3333333333333333333333333333333333333333 # v8.6.7\n"
            );
            let repo_action_result_by_repo_name = |repo_name| {
                upgraded_workflow
                    .repo_actions
                    .iter()
                    .find(|repo_action| repo_action.location.repo == repo_name)
                    .map(|repo_action| &repo_action.to)
            };
            assert_eq!(
                repo_action_result_by_repo_name("menudo"),
                Some(&RepoActionUpgradeResult::AlreadyUpToDate)
            );
            assert_eq!(
                repo_action_result_by_repo_name("checkout"),
                Some(&RepoActionUpgradeResult::Upgraded(GitRepoTag {
                    commit_oid: "3333333333333333333333333333333333333333".into(),
                    tag_name: "v2.2.2".into(),
                }))
            );
        }
        _ => panic!("expected WorkflowUpgradeResult::Upgraded"),
    };
}
