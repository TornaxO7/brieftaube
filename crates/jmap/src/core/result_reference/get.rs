use super::ResultReferenceBuilder;
use crate::core::Id;
use std::marker::PhantomData;

pub struct GetRef<Object> {
    call_id: Id,
    method: &'static str,
    _object: PhantomData<Object>,
}

impl<Object> ResultReferenceBuilder for GetRef<Object> {
    fn new(call_id: Id, method: &'static str) -> Self {
        Self {
            call_id,
            method,
            _object: PhantomData,
        }
    }
}
