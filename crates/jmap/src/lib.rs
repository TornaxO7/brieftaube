use serde::{Deserialize, Serialize};

pub mod client;
pub mod jmap_core;

#[derive(thiserror::Error, Debug)]
pub enum Error {}

#[derive(Debug, Serialize, Deserialize)]
pub struct RequestError {
    #[serde(rename = "type")]
    pub ty: RequestErrorType,
    pub status: u16,
    pub detail: Option<String>,
    pub limit: Option<String>,
}

#[derive(thiserror::Error, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum RequestErrorType {
    #[error(r#"The client included a capability in the "using" property of the request that the server does not support."#)]
    #[serde(rename = "urn:ietf:params:jmap:error:unknownCapability")]
    UnknownCapability,

    #[error(r#" The content type of the request was not `application/json` or the request did not parse as I-JSON."#)]
    #[serde(rename = "urn:ietf:params:jmap:error:notJSON")]
    NotJson,

    #[error(r#" The request parsed as JSON but did not match the type signature of the Request object."#)]
    #[serde(rename = "urn:ietf:params:jmap:error:notRequest")]
    NotRequest,

    #[error(r#" The request was not processed as it would have exceeded one of the request limits defined on the capability object, such as maxSizeRequest, maxCallsInRequest, or maxConcurrentRequests. A "limit" property MUST also be present on the "problem details" object, containing the name of the limit being applied."#)]
    #[serde(rename = "urn:ietf:params:jmap:error:limit")]
    Limit,

    #[serde(untagged)]
    #[error("{0}")]
    Other(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_unsupported_capability_error() {
        let err_str = r#"
{
  "type": "urn:ietf:params:jmap:error:unknownCapability",
  "status": 400,
  "detail": "The Request object used capability 'https://example.com/apis/foobar', which is not supported by this server."
}
        "#;

        let err: RequestError = serde_json::from_str(err_str).unwrap();

        assert_eq!(err.ty, RequestErrorType::UnknownCapability);
        assert_eq!(err.status, 400);
        assert_eq!(
            err.detail,
            Some(
                r#"The Request object used capability 'https://example.com/apis/foobar', which is not supported by this server."#
                    .into()
            )
        );
        assert_eq!(err.limit, None);
    }

    #[test]
    fn request_too_big_for_server() {
        let err_str = r#"
{
  "type": "urn:ietf:params:jmap:error:limit",
  "limit": "maxSizeRequest",
  "status": 400,
  "detail": "The request is larger than the server is willing to process."
}"#;

        let err: RequestError = serde_json::from_str(err_str).unwrap();

        assert_eq!(err.ty, RequestErrorType::Limit);
        assert_eq!(err.limit, Some("maxSizeRequest".into()));
        assert_eq!(err.status, 400);
        assert_eq!(
            err.detail,
            Some("The request is larger than the server is willing to process.".into())
        );
    }
}
