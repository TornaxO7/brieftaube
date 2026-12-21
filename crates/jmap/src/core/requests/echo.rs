use crate::core::requests::MethodCallObject;

#[derive(Default)]
pub struct Echo(pub serde_json::Value);

impl MethodCallObject for Echo {
    fn method_name() -> &'static str {
        "Core/echo"
    }

    fn arguments(&self) -> serde_json::Value {
        self.0.clone()
    }
}
