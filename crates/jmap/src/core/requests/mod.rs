mod echo;

pub use echo::*;

use crate::core::{CapabilityURI, Id, Invocation, ResultReferenceBuilder};
use ahash::AHashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    pub(crate) using: Vec<CapabilityURI>,
    pub(crate) method_calls: Vec<Invocation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) created_ids: Option<AHashMap<Id, Id>>,
}

impl Request {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push<M>(&mut self, method_call: M) -> ResultReferenceBuilder
    where
        M: MethodCallObject,
    {
        let id = self.next_method_call_id();
        let invocation: Invocation =
            (M::method_name().into(), method_call.arguments(), id.clone()).into();

        self.method_calls.push(invocation);

        ResultReferenceBuilder::new(id, M::method_name())
    }

    fn next_method_call_id(&self) -> Id {
        Id(format!("b{}", self.method_calls.len()))
    }
}

impl Default for Request {
    fn default() -> Self {
        Self {
            using: vec![CapabilityURI::Core],
            method_calls: vec![],
            created_ids: None,
        }
    }
}

pub trait MethodCallObject {
    fn method_name() -> &'static str;

    fn arguments(&self) -> serde_json::Value;
}
