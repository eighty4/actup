use actup_api::http::{Request, Response, UpgradeActionsHttpTransport};
use serde_json::{Value, to_string};

#[derive(Debug)]
pub struct MockHttpTransport {
    pub http_result: Option<Result<Response<String>, String>>,
}

#[allow(unused)]
impl MockHttpTransport {
    pub fn expect_no_request() -> Box<dyn UpgradeActionsHttpTransport> {
        Self::create(None)
    }

    pub fn json_200(json: Value) -> Box<dyn UpgradeActionsHttpTransport> {
        Self::with_http_response(Response::new(to_string(&json).unwrap()))
    }

    pub fn with_err_result(err: String) -> Box<dyn UpgradeActionsHttpTransport> {
        Self::create(Some(Err(err)))
    }

    pub fn with_http_response(
        http_result: Response<String>,
    ) -> Box<dyn UpgradeActionsHttpTransport> {
        Self::create(Some(Ok(http_result)))
    }

    pub fn with_http_status(status: u16) -> Box<dyn UpgradeActionsHttpTransport> {
        Self::with_http_response(
            Response::builder()
                .status(status)
                .body(String::new())
                .unwrap(),
        )
    }

    fn create(
        http_result: Option<Result<Response<String>, String>>,
    ) -> Box<dyn UpgradeActionsHttpTransport> {
        Box::new(Self { http_result })
    }
}

impl UpgradeActionsHttpTransport for MockHttpTransport {
    fn send_request(&self, _request: Request<Vec<u8>>) -> Result<Response<String>, String> {
        match &self.http_result {
            None => panic!("this test was explicitly created expecting no http request"),
            Some(http_result) => http_result.clone(),
        }
    }
}
