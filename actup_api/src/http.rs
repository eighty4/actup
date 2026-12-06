pub use http::{Request, Response};
use serde::de::DeserializeOwned;
use std::fmt::Debug;

use crate::{github::graphql::response::GraphQLResponse, result::UpgradeActionsError};

pub trait UpgradeActionsHttpTransport: Debug {
    // fn send_request(&self, request: Request<Vec<u8>>, callback: UpgradeActionsHttpCallback);
    fn send_request(&self, request: Request<Vec<u8>>) -> Result<Response<String>, String>;
}

// pub type UpgradeActionsHttpCallback = Box<dyn FnOnce(Result<Response<String>, String>) + 'static>;

pub(crate) fn create_graphql_request(gh_token: &str, json: String) -> Request<Vec<u8>> {
    Request::post("https://api.github.com/graphql")
        .header("User-Agent", "ActUp")
        .header("Accept", "application/json")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {gh_token}"))
        .body(json.into_bytes())
        .expect("valid http request")
}

pub(crate) fn check_http_response(
    http_response: Result<Response<String>, String>,
) -> Result<Response<String>, UpgradeActionsError> {
    let http_response = http_response.map_err(UpgradeActionsError::HttpRequest)?;
    let http_status = http_response.status();
    if http_status.is_success() {
        return Ok(http_response);
    }
    if http_status.is_client_error() {
        if http_status.as_u16() == 403
            && let Some(ratelimit_remaining) = http_response.headers().get("x-ratelimit-remaining")
            && ratelimit_remaining
                .to_str()
                .map(|rr| rr == "0")
                .unwrap_or(false)
        {
            return Err(UpgradeActionsError::GraphQLRateLimited);
        }
        if matches!(http_status.as_u16(), 401 | 403) {
            return Err(UpgradeActionsError::GitHubAuth);
        }
    }
    Err(UpgradeActionsError::HttpResponse(http_status.as_u16()))
}

pub(crate) fn parse_graphql_response<GRAPH: DeserializeOwned>(
    json: String,
) -> Result<GraphQLResponse<GRAPH>, String> {
    serde_json::from_str::<GraphQLResponse<GRAPH>>(&json).map_err(|err| err.to_string())
}
