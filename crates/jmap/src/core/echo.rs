use crate::core::{CapabilityURI, DataType, Invocation, MethodArguments, MethodResponse};
use bon::Builder;
use serde::Deserialize;

pub struct Echo;

impl DataType for Echo {
    const NAME: &'static str = "Core";

    const CAPABILITY: CapabilityURI = CapabilityURI::Core;
}

// == Method call

// == Response
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct EchoResponse(pub serde_json::Value);

impl From<Invocation> for EchoResponse {
    fn from(invocation: Invocation) -> Self {
        let data = invocation.0;

        debug_assert_eq!(data.0, EchoRequest::method_name());

        Self(data.1)
    }
}

impl MethodResponse for EchoResponse {}
