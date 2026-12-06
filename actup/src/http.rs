use actup_api::http::{Request, Response, UpgradeActionsHttpTransport};
use ureq::RequestExt;

#[derive(Debug, Default)]
pub struct UpgradeActionsBlockingHttp {}

impl UpgradeActionsHttpTransport for UpgradeActionsBlockingHttp {
    fn send_request(&self, request: Request<Vec<u8>>) -> Result<Response<String>, String> {
        request
            .with_default_agent()
            .configure()
            .http_status_as_error(false)
            .https_only(true)
            .run()
            .map_err(|err| err.to_string())
            .and_then(|response| {
                let (parts, mut body) = response.into_parts();
                body.read_to_string()
                    .map(|body| Response::from_parts(parts, body))
                    .map_err(|err| err.to_string())
            })
    }
}
