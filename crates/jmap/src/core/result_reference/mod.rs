use crate::core::{
    Id,
    datatype::DataType,
    method::{Method, Query},
};
use serde::Serialize;
use std::marker::PhantomData;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ResultReference<T> {
    result_of: Id,
    name: String,
    path: String,

    #[serde(skip)]
    _reference_type: PhantomData<T>,
}

impl<T> ResultReference<T> {
    pub(crate) fn new<Name, Path>(result_of: Id, name: Name, path: Path) -> Self
    where
        Name: Into<String>,
        Path: Into<String>,
    {
        Self {
            result_of,
            name: name.into(),
            path: path.into(),

            _reference_type: PhantomData,
        }
    }

    pub(crate) fn cast<U>(self) -> ResultReference<U> {
        ResultReference {
            result_of: self.result_of,
            name: self.name,
            path: self.path,
            _reference_type: PhantomData,
        }
    }
}

pub struct ResultReferenceBuilder<D: DataType, M: Method> {
    call_id: Id,

    _datatype: PhantomData<D>,
    _method: PhantomData<M>,
}

impl<D: DataType, M: Method> ResultReferenceBuilder<D, M> {
    pub(crate) fn new(call_id: Id) -> Self {
        Self {
            call_id,

            _datatype: PhantomData,
            _method: PhantomData,
        }
    }

    fn method_call_name() -> String {
        format!("{}/{}", D::NAME, M::NAME)
    }
}

impl<D: DataType> ResultReferenceBuilder<D, Query> {
    pub fn ids(&self) -> ResultReference<Vec<Id>> {
        ResultReference::new(self.call_id.clone(), Self::method_call_name(), "/ids")
    }
}
