use std::range::Range;

use actup_api::*;
use serde_json::json;

use crate::http::MockHttpTransport;

mod http;

/// If there is no upgrade work, lib.rs will exit early. I'm still not sure if
/// continuing to upgrading the workflows that don't have errors should be the
/// API. Maybe that should be programmable via an option or maybe the only
/// behavior should be "we found an error, let's not continue with upgrades".
/// Anyways, that's the explanation for the weird test setups.

#[test]
fn test_upgrade_repo_action_error_invalid_specifier_before_http() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - uses: "ABBA *is* markedly better"
"#;

    let result = perform_upgrade(UpgradeActions {
        gh_token: String::new(),
        http_transport: MockHttpTransport::expect_no_request(),
        specificity: UpgradeActionsSpecificity::ExactFromRefs,
        workflows: vec![workflow.to_string()],
    })
    .unwrap();

    assert_eq!(result.len(), 1);
    match &result[0] {
        WorkflowUpgradeResult::Error(err) => {
            assert_eq!(
                err,
                &WorkflowUpgradeError::InvalidActionSpecifier {
                    job: "do_something".into(),
                    message: "GitHub action needs be specified like `actions/checkout@v1`".into(),
                    range: Range { start: 48, end: 75 },
                },
            );
        }
        _ => panic!("expected WorkflowUpgradeResult::Error"),
    };
}

#[test]
fn test_upgrade_repo_action_error_invalid_specifier_after_http() {
    let workflow1 = r#"
jobs:
  do_something:
    steps:
      - uses: "ABBA *is* markedly better"
"#;
    let workflow2 = r#"
jobs:
  do_something:
    steps:
      - uses: actions/checkout@v3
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
        workflows: vec![workflow1.to_string(), workflow2.to_string()],
    })
    .unwrap();

    assert_eq!(result.len(), 2);
    match &result[0] {
        WorkflowUpgradeResult::Error(err) => {
            assert_eq!(
                err,
                &WorkflowUpgradeError::InvalidActionSpecifier {
                    job: "do_something".into(),
                    message: "GitHub action needs be specified like `actions/checkout@v1`".into(),
                    range: Range { start: 48, end: 75 },
                },
            );
        }
        _ => panic!("expected WorkflowUpgradeResult::Error"),
    };
}

#[test]
fn test_upgrade_repo_action_error_invalid_yaml_before_http() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - uses: "mama" "tried"
"#;

    let result = perform_upgrade(UpgradeActions {
        gh_token: String::new(),
        http_transport: MockHttpTransport::expect_no_request(),
        specificity: UpgradeActionsSpecificity::ExactFromRefs,
        workflows: vec![workflow.to_string()],
    })
    .unwrap();

    assert_eq!(result.len(), 1);
    match &result[0] {
        WorkflowUpgradeResult::Error(err) => {
            assert_eq!(
                err,
                &WorkflowUpgradeError::InvalidActionYaml {
                    job: "do_something".into(),
                    message: "GitHub action `uses:` content is invalid YAML".into(),
                    range: Range { start: 48, end: 62 },
                },
            );
        }
        _ => panic!("expected WorkflowUpgradeResult::Error"),
    };
}

#[test]
fn test_upgrade_repo_action_error_invalid_yaml_after_http() {
    let workflow1 = r#"
jobs:
  do_something:
    steps:
      - uses: "mama" "tried"
"#;
    let workflow2 = r#"
jobs:
  do_something:
    steps:
      - uses: actions/checkout@v3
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
        specificity: UpgradeActionsSpecificity::ExactFromRefs,
        workflows: vec![workflow1.to_string(), workflow2.to_string()],
    })
    .unwrap();

    assert_eq!(result.len(), 2);
    match &result[0] {
        WorkflowUpgradeResult::Error(err) => {
            assert_eq!(
                err,
                &WorkflowUpgradeError::InvalidActionYaml {
                    job: "do_something".into(),
                    message: "GitHub action `uses:` content is invalid YAML".into(),
                    range: Range { start: 48, end: 62 },
                },
            );
        }
        _ => panic!("expected WorkflowUpgradeResult::Error"),
    };
}
