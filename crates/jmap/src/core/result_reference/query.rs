use crate::core::{
    Id,
    result_reference::{ResultReference, ResultReferenceBuilder},
};
use std::marker::PhantomData;

#[derive(Debug, Clone)]
pub struct QueryResultReferenceBuilder<Object> {
    pub(crate) method_call_id: Id,
    pub(crate) method_call_name: &'static str,
    _object: PhantomData<Object>,
}

impl<Object> QueryResultReferenceBuilder<Object> {
    pub fn ids(&self) -> ResultReference<Vec<Id>> {
        ResultReference::new(self.method_call_id.clone(), self.method_call_name, "/ids")
    }
}

impl<Object> ResultReferenceBuilder for QueryResultReferenceBuilder<Object> {
    fn new(call_id: Id, method: &'static str) -> Self {
        Self {
            method_call_id: call_id,
            method_call_name: method,
            _object: PhantomData,
        }
    }
}
