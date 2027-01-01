use crate::core::{
    CapabilityURI, Invocation, MethodResponse, requests::MethodRequest,
    result_reference::arg::MethodArguments,
};
use bon::Builder;
use serde::Deserialize;

// == Method call
#[derive(Builder, Debug)]
#[builder(on(MethodArgument<_>, into))]
pub struct EchoRequest {
    argument: serde_json::Value,
}

impl MethodRequest for EchoRequest {
    type ResultRefBuilder = ();

    fn capability() -> CapabilityURI {
        CapabilityURI::Core
    }

    fn method() -> &'static str {
        "Core/echo"
    }

    fn arguments(&self) -> MethodArguments {
        MethodArguments::from(self.argument.clone())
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
