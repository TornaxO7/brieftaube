mod echo;

pub use echo::*;

pub trait MethodCallObject {
    fn method_name() -> &'static str;

    fn arguments(&self) -> serde_json::Value;
}
