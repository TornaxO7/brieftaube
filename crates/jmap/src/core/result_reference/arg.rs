use super::ResultReference;
use ahash::AHashSet;
use serde::Serialize;
use serde_json::json;

/// The type wrapper for an argument for a method call.
#[derive(Debug, Clone)]
pub enum MethodArgument<T> {
    Value(T),
    Ref(ResultReference<T>),
    Unset,
    Null,
}

impl<T> From<T> for MethodArgument<T> {
    fn from(value: T) -> Self {
        Self::Value(value)
    }
}

impl<T> From<ResultReference<T>> for MethodArgument<T> {
    fn from(reference: ResultReference<T>) -> Self {
        Self::Ref(reference)
    }
}

// == MethodArguments
#[derive(Debug, PartialEq, Eq)]
pub struct MethodArguments {
    value: serde_json::Value,
}

impl MethodArguments {
    pub fn builder() -> MethodArgumentsBuilder {
        MethodArgumentsBuilder::new()
    }
}

impl MethodArguments {
    pub(crate) fn into_json(self) -> serde_json::Value {
        self.value
    }
}

impl From<serde_json::Value> for MethodArguments {
    fn from(value: serde_json::Value) -> Self {
        Self { value }
    }
}

#[derive(Debug)]
pub struct MethodArgumentsBuilder {
    value: serde_json::Value,
}

impl MethodArgumentsBuilder {
    fn new() -> Self {
        Self {
            value: serde_json::Value::Object(serde_json::Map::new()),
        }
    }

    pub fn insert<T: Serialize>(
        mut self,
        argument_name: &'static str,
        value: &MethodArgument<T>,
    ) -> Self {
        let map = self.value.as_object_mut().unwrap();

        match value {
            MethodArgument::Value(val) => {
                map.insert(argument_name.into(), json!(val));
            }
            MethodArgument::Ref(result_reference) => {
                map.insert(format!("#{argument_name}"), json!(result_reference));
            }
            MethodArgument::Unset => {}
            MethodArgument::Null => {
                map.insert(argument_name.into(), serde_json::Value::Null);
            }
        };

        self
    }

    pub fn build(self) -> MethodArguments {
        MethodArguments { value: self.value }
    }
}
