use crate::core::{
    Id,
    datatype::DataType,
    method::{Method, Query},
};
use serde::Serialize;
use std::marker::PhantomData;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ResultReference<D: DataType, M: Method, T> {
    result_of: Id,
    name: String,
    path: String,

    #[serde(skip)]
    _datatype: PhantomData<D>,
    #[serde(skip)]
    _method: PhantomData<M>,
    #[serde(skip)]
    _reference_type: PhantomData<T>,
}

impl<D: DataType, M: Method, T> ResultReference<D, M, T> {
    pub(crate) fn new<Name, Path>(result_of: Id, name: Name, path: Path) -> Self
    where
        Name: Into<String>,
        Path: Into<String>,
    {
        Self {
            result_of,
            name: name.into(),
            path: path.into(),

            _datatype: PhantomData,
            _method: PhantomData,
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
    pub fn ids(&self) -> ResultReference<D, Query, Vec<Id>> {
        ResultReference::new(self.call_id.clone(), Self::method_call_name(), "/ids")
    }
}
