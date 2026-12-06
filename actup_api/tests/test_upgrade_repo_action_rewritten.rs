use std::sync::Arc;

use actup_api::*;
use serde_json::json;

use crate::http::MockHttpTransport;

mod http;

#[test]
fn test_specific_upgrade_ref_rewritten_from_branch() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - uses: actions/checkout@main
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
            "_616374696f6e73_636865636b6f7574__vr6d61696e": {
                "head": {
                    "name": "main",
                    "target": {
                        "__typename": "Commit",
                        "oid": "8888888888888888888888888888888888888888"
                    }
                },
                "object": null,
                "tag": null,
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
                                RepoActionSourceVersion::Branch(GitRepoBranch {
                                    commit_oid: "8888888888888888888888888888888888888888".into(),
                                    branch_name: "main".into(),
                                }),
                            ],
                            to: RepoActionUpgradeResult::Rewritten(GitRepoTag {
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
