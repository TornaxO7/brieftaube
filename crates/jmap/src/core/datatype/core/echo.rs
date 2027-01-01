use crate::core::{MethodArguments, datatype::Core, method::Echo};

impl MethodArguments<Core, Echo> {
    pub fn argument(mut self, args: serde_json::Value) -> Self {
        self.value = args;
        self
    }
}
