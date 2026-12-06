use actup_api::*;

use crate::http::MockHttpTransport;

mod http;

#[test]
fn test_upgrade_workflow_nothing_to_upgrade() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - run: echo "values"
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
        WorkflowUpgradeResult::NothingToUpgrade => {}
        _ => panic!("expected WorkflowUpgradeResult::NothingToUpgrade"),
    };
}
