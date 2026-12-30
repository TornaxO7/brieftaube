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
