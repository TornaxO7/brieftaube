use crate::core::Id;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Invocation {
    pub method_name: String,
    pub args: serde_json::Map<String, serde_json::Value>,
    pub call_id: Id,
}

impl Serialize for Invocation {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        (&self.method_name, &self.args, &self.call_id).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Invocation {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let (method_name, method_args, call_id) =
            <(String, serde_json::Map<String, serde_json::Value>, Id)>::deserialize(deserializer)?;

        Ok(Self {
            method_name,
            args: method_args,
            call_id,
        })
    }
}

impl From<(&str, serde_json::Map<String, serde_json::Value>, &str)> for Invocation {
    fn from(invocation: (&str, serde_json::Map<String, serde_json::Value>, &str)) -> Self {
        Self {
            method_name: invocation.0.into(),
            args: invocation.1,
            call_id: invocation.2.into(),
        }
    }
}

impl From<(&str, serde_json::Value, &str)> for Invocation {
    fn from(invocation: (&str, serde_json::Value, &str)) -> Self {
        let serde_json::Value::Object(method_args) = invocation.1 else {
            unreachable!("Second argument must be a json-object");
        };

        Self {
            method_name: invocation.0.into(),
            args: method_args,
            call_id: invocation.2.into(),
        }
    }
}
