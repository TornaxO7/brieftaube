use crate::core::{CapabilityURI, requests::MethodCallObject};

#[derive(Debug, Default)]
pub struct Echo(pub serde_json::Value);

impl MethodCallObject for Echo {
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
