use std::sync::Arc;

use actup_api::*;
use serde_json::json;

use crate::http::MockHttpTransport;

mod http;

#[test]
fn test_specific_from_upgrade_repo_action_not_found() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - uses: acciones/menudo@v5.6.7
"#;

    let graphql_json = json!({
        "data": {
            "_616363696f6e6573_6d656e75646f_": null,
            "_616363696f6e6573_6d656e75646f__vr76352e362e37": null
        },
        "errors": [{
            "type": "NOT_FOUND",
            "path": ["_616363696f6e6573_6d656e75646f_"],
            "locations": [{
                "line": 1,
                "column": 98
            }],
            "message": "Could not resolve to a Repository with the name 'acciones/menudo'."
        }, {
            "type": "NOT_FOUND",
            "path": ["_616363696f6e6573_6d656e75646f__vr76352e362e37"],
            "locations": [{
                "line": 99,
                "column": 108
            }],
            "message": "Could not resolve to a Repository with the name 'acciones/menudo'."
        }]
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
                    repo_actions: vec![UpgradedRepoAction {
                        location: Arc::new(GitHubRepoAction {
                            owner: "acciones".into(),
                            repo: "menudo".into(),
                            subpath: None,
                        }),
                        from: vec![RepoActionSourceVersion::Unresolved("v5.6.7".into())],
                        to: RepoActionUpgradeResult::NotFound,
                    }],
                    yaml_content: workflow.into(),
                },
            );
        }
        _ => panic!("expected WorkflowUpgradeResult::Upgraded"),
    };
}

#[test]
fn test_lightweight_from_upgrade_repo_action_not_found() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - uses: acciones/menudo@v5.6.7
"#;

    let graphql_json = json!({
        "data": {
            "_616363696f6e6573_6d656e75646f_": null,
        },
        "errors": [{
            "type": "NOT_FOUND",
            "path": ["_616363696f6e6573_6d656e75646f_"],
            "locations": [{
                "line": 1,
                "column": 98
            }],
            "message": "Could not resolve to a Repository with the name 'acciones/menudo'."
        }]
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
                    repo_actions: vec![UpgradedRepoAction {
                        location: Arc::new(GitHubRepoAction {
                            owner: "acciones".into(),
                            repo: "menudo".into(),
                            subpath: None,
                        }),
                        from: vec![RepoActionSourceVersion::Unresolved("v5.6.7".into())],
                        to: RepoActionUpgradeResult::NotFound,
                    }],
                    yaml_content: workflow.into(),
                },
            );
        }
        _ => panic!("expected WorkflowUpgradeResult::Upgraded"),
    };
}
