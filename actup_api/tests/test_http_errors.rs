use ::http::Response;
use actup_api::*;

use crate::http::MockHttpTransport;

mod http;

#[test]

fn test_http_error_result() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - uses: actions/checkout@v3
      - run: ls
"#;

    let result = perform_upgrade(UpgradeActions {
        gh_token: String::new(),
        http_transport: MockHttpTransport::with_err_result("Fetch failed".into()),
        specificity: UpgradeActionsSpecificity::ExactFromRefs,
        workflows: vec![workflow.to_string()],
    });

    assert!(result.is_err());
    let err = result.unwrap_err();
    match err {
        UpgradeActionsError::HttpRequest(err) => assert_eq!(&err, "Fetch failed"),
        _ => panic!(),
    }
}

#[test]
fn test_http_response_error() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - uses: actions/checkout@v3
      - run: ls
"#;

    let result = perform_upgrade(UpgradeActions {
        gh_token: String::new(),
        http_transport: MockHttpTransport::with_http_status(500),
        specificity: UpgradeActionsSpecificity::ExactFromRefs,
        workflows: vec![workflow.to_string()],
    });

    assert!(result.is_err());
    let err = result.unwrap_err();
    match err {
        UpgradeActionsError::HttpResponse(status) => assert_eq!(status, 500),
        _ => panic!(),
    }
}

#[test]
fn test_github_auth_error() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - uses: actions/checkout@v3
      - run: ls
"#;

    for status in [401, 403] {
        let http_transport = MockHttpTransport::with_http_status(status);

        let result = perform_upgrade(UpgradeActions {
            gh_token: String::new(),
            http_transport,
            specificity: UpgradeActionsSpecificity::ExactFromRefs,
            workflows: vec![workflow.to_string()],
        });

        assert!(result.is_err());
        let err = result.unwrap_err();
        match err {
            UpgradeActionsError::GitHubAuth => {}
            _ => panic!(),
        }
    }
}

#[test]
fn test_github_rate_limit_exceeded() {
    let workflow = r#"
jobs:
  do_something:
    steps:
      - uses: actions/checkout@v3
      - run: ls
"#;

    let graphql_response = Response::builder()
        .status(403)
        .header("x-ratelimit-remaining", "0")
        .body("".into())
        .unwrap();

    let result = perform_upgrade(UpgradeActions {
        gh_token: String::new(),
        http_transport: MockHttpTransport::with_http_response(graphql_response),
        specificity: UpgradeActionsSpecificity::ExactFromRefs,
        workflows: vec![workflow.to_string()],
    });

    assert!(result.is_err());
    let err = result.unwrap_err();
    match err {
        UpgradeActionsError::GraphQLRateLimited => {}
        _ => panic!(),
    }
}
