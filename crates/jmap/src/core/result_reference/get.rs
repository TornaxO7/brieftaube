use super::ResultReferenceBuilder;
use crate::core::Id;
use std::marker::PhantomData;

pub struct GetResultReferenceBuilder<Object> {
    pub(crate) method_call_id: Id,
    pub(crate) method_call_name: &'static str,
    _object: PhantomData<Object>,
}

impl<Object> ResultReferenceBuilder for GetResultReferenceBuilder<Object> {
    fn new(call_id: Id, method: &'static str) -> Self {
        Self {
            method_call_id: call_id,
            method_call_name: method,
            _object: PhantomData,
        }
    }
}
