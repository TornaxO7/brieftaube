use crate::core::{MethodArguments, MethodResponse, datatype::Core, method::Echo};

impl MethodArguments<Core, Echo> {
    pub fn argument(mut self, args: serde_json::Map<String, serde_json::Value>) -> Self {
        self.args = args;
        self
    }
}

impl MethodResponse<Core, Echo> {
    pub fn argument(&self) -> &serde_json::Map<String, serde_json::Value> {
        &self.args
    }
}
