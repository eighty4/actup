use actup_api::*;
use serde_json::json;

use crate::http::MockHttpTransport;

mod http;

#[test]
fn test_upgrade_workflow_already_up_to_date() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - uses: acciones/menudo@3333333333333333333333333333333333333333 # 2016.01.23.1
"#;

    let graphql_json = json!({
        "data": {
            "_616363696f6e6573_6d656e75646f_": {
                "latestRelease": {
                    "tagCommit": {
                        "oid": "3333333333333333333333333333333333333333"
                    },
                    "tagName": "2016.01.23.1"
                },
                "refs": {
                    "edges": null
                }
            },
            "_616363696f6e6573_6d656e75646f__vr33333333333333333333333333333333333333333333333333333333333333333333333333333333": {
                "object": {
                    "__typename": "Commit",
                    "oid": "3333333333333333333333333333333333333333"
                },
                "tag": null
            },
            "_616363696f6e6573_6d656e75646f__tc323031362e30312e32332e31": {
                "tag": {
                    "name": "2016.01.23.1",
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
        WorkflowUpgradeResult::AlreadyUpToDate => {}
        _ => panic!("expected WorkflowUpgradeResult::AlreadyUpToDate"),
    };
}
