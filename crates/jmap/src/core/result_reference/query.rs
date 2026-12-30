use crate::core::{Id, result_reference::ResultReferenceBuilder};
use std::marker::PhantomData;

pub struct QueryResultReferenceBuilder<Object> {
    pub method_call_id: Id,
    pub method_call_name: &'static str,
    _object: PhantomData<Object>,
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
