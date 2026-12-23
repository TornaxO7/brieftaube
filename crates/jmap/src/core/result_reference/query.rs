use crate::core::{Id, result_reference::ResultReferenceBuilder};
use std::marker::PhantomData;

pub struct QueryRef<Object> {
    call_id: Id,
    method: &'static str,
    _object: PhantomData<Object>,
}

impl<Object> ResultReferenceBuilder for QueryRef<Object> {
    fn new(call_id: Id, method: &'static str) -> Self {
        Self {
            call_id,
            method,
            _object: PhantomData,
        }
    }
}
