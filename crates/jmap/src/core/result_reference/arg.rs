use super::ResultReference;
use serde::Serialize;
use serde_json::json;

// == MethodArguments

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
