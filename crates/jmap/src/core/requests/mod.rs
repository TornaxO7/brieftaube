mod echo;

pub use echo::*;

use crate::core::{CapabilityURI, Id, Invocation, result_reference::ResultReferenceBuilder};
use ahash::{AHashMap, AHashSet};
use serde::{Deserialize, Serialize};

#[derive(thiserror::Error, Debug, Serialize, Deserialize)]
#[error("")]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    pub(crate) using: AHashSet<CapabilityURI>,
    pub(crate) method_calls: Vec<Invocation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) created_ids: Option<AHashMap<Id, Id>>,
}

impl Request {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push<M: MethodCallObject>(&mut self, method_call: M) -> M::ResultRef {
        let call_id = Id(format!("b{}", self.method_calls.len()));

        self.using.insert(M::capability());

        self.method_calls.push(Invocation((
            M::method().into(),
            method_call.arguments(),
            call_id.clone(),
        )));

        M::ResultRef::new(call_id, M::method())
    }

    fn next_method_call_id(&self) -> Id {
        Id(format!("b{}", self.method_calls.len()))
    }
}

impl Default for Request {
    fn default() -> Self {
        Self {
            using: AHashSet::from([CapabilityURI::Core, CapabilityURI::Mail]),
            method_calls: vec![],
            created_ids: None,
        }
    }
}

// TODO: Find out
pub trait MethodCallObject {
    type ResultRef: ResultReferenceBuilder;

    fn capability() -> CapabilityURI;

    fn method() -> &'static str;

    fn arguments(&self) -> serde_json::Value;
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn example_send_request() {
        let request = Request {
            using: AHashSet::from([CapabilityURI::Core]),
            method_calls: vec![
                ("method1", json!({}), "c1").into(),
                ("method2", json!({}), "c2").into(),
            ],
            created_ids: None,
        };

        let request_str = serde_json::to_string(&request).unwrap();

        assert_eq!(
            request_str,
            r#"{"using":["urn:ietf:params:jmap:core"],"methodCalls":[["method1",{},"c1"],["method2",{},"c2"]]}"#
        );
    }

    // Example from https://jmap.io/spec/rfc8620/#section-3.3.1
    #[test]
    fn example_receive_request() {
        let request_string = r#"
{
  "using": [ "urn:ietf:params:jmap:core", "urn:ietf:params:jmap:mail" ],
  "methodCalls": [
    [ "method1", {
      "arg1": "arg1data",
      "arg2": "arg2data"
    }, "c1" ],
    [ "method2", {
      "arg1": "arg1data"
    }, "c2" ],
    [ "method3", {}, "c3" ]
  ]
}
    "#;

        let request: Request = serde_json::from_str(request_string).unwrap();

        assert_eq!(
            request.using,
            AHashSet::from([CapabilityURI::Core, CapabilityURI::Mail])
        );

        assert_eq!(
            request.method_calls,
            vec![
                (
                    "method1",
                    json!({
                        "arg1": "arg1data",
                        "arg2": "arg2data",
                    }),
                    "c1"
                )
                    .into(),
                (
                    "method2",
                    json!({
                        "arg1": "arg1data"
                    }),
                    "c2"
                )
                    .into(),
                ("method3", json!({}), "c3").into()
            ]
        );

        assert_eq!(request.created_ids, None);
    }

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
