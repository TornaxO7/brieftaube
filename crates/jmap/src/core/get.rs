use crate::core::{Id, RequestValue};

pub struct GetRequest<T: GetObject> {
    account_id: Id,
    ids: RequestValue<Vec<Id>>,
    properties: RequestValue<T::O>,
}

impl GetRequest {}
