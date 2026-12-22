use crate::core::{Invocation, responses::MethodResponse};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Echo(pub serde_json::Value);

impl MethodResponse for Echo {}

impl From<Invocation> for Echo {
    fn from(invocation: Invocation) -> Self {
        let data = invocation.0;

        debug_assert_eq!(data.0, "Core/echo");

        Self(data.1)
    }
}
