mod arg;
mod get;
mod query;

pub use arg::*;
pub use get::*;
pub use query::*;

use crate::core::Id;
use serde::Serialize;
use std::marker::PhantomData;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ResultReference<T> {
    result_of: Id,
    name: &'static str,
    path: String,

    #[serde(skip)]
    _phantom: PhantomData<T>,
}

impl<T> ResultReference<T> {
    pub(crate) fn new<S>(result_of: Id, name: &'static str, path: S) -> Self
    where
        S: Into<String>,
    {
        Self {
            result_of,
            name,
            path: path.into(),
            _phantom: PhantomData,
        }
    }
}

pub trait ResultReferenceBuilder {
    fn new(call_id: Id, method: &'static str) -> Self;
}

/// The default reference builder for method calls which
/// don't return a result reference.
impl ResultReferenceBuilder for () {
    fn new(_call_id: Id, _method: &'static str) -> Self {
        ()
    }
}
