use crate::core::{CapabilityURI, Invocation, MethodResponse, requests::MethodRequest};
use serde::Deserialize;

// == Method call
#[derive(Debug, Default)]
pub struct EchoRequest(pub serde_json::Value);

impl MethodRequest for EchoRequest {
    type ResultRefBuilder = ();

    fn capability() -> CapabilityURI {
        CapabilityURI::Core
    }

    fn method() -> &'static str {
        "Core/echo"
    }

    fn arguments(&self) -> serde_json::Value {
        self.0.clone()
    }
}

// == Response
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct EchoResponse(pub serde_json::Value);

impl From<Invocation> for EchoResponse {
    fn from(invocation: Invocation) -> Self {
        let data = invocation.0;

        debug_assert_eq!(data.0, EchoRequest::method());

        Self(data.1)
    }
}

impl MethodResponse for EchoResponse {}
