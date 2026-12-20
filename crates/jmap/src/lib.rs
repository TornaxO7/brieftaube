use serde::{Deserialize, Serialize};

mod client;
mod core;

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error(transparent)]
    Http(#[from] reqwest::Error),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RequestError {
    #[serde(rename = "type")]
    pub ty: RequestErrorType,
    pub status: u16,
    pub detail: Option<String>,
    pub limit: Option<String>,
}

#[derive(thiserror::Error, Debug, Serialize, Deserialize)]
pub enum RequestErrorType {
    #[error("")]
    #[serde(rename = "urn:ietf:params:jmap:error:unknownCapability")]
    UnknownCapability,

    #[error("")]
    #[serde(rename = "urn:ietf:params:jmap:error:notJSON")]
    NotJson,

    #[error("")]
    #[serde(rename = "urn:ietf:params:jmap:error:notRequest")]
    NotRequest,

    #[error("")]
    #[serde(rename = "urn:ietf:params:jmap:error:limit")]
    Limit,
}
