mod error;
mod filter;
mod sort;

pub use error::{RequestError, RequestErrorType};
pub use filter::*;
pub use sort::*;

use crate::core::{
    CapabilityURI, Id, Invocation, ResultReference, ResultReferenceBuilder, datatype::DataType,
    method::Method,
};
use ahash::{AHashMap, AHashSet};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::marker::PhantomData;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    pub(crate) using: AHashSet<CapabilityURI>,
    pub(crate) method_calls: Vec<Invocation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) created_ids: Option<AHashMap<Id, Id>>,
}

impl Request {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push<D, M>(&mut self, arguments: MethodArguments<D, M>) -> ResultReferenceBuilder<D, M>
    where
        D: DataType,
        M: Method,
    {
        let call_id = Id(format!("b{}", self.method_calls.len()));
        let method_name = format!("{}/{}", D::NAME, M::NAME);

        self.using.insert(D::CAPABILITY);

        self.method_calls.push(Invocation {
            method_name,
            args: arguments.into_object(),
            call_id: call_id.clone(),
        });

        ResultReferenceBuilder::new(call_id)
    }
}

impl Default for Request {
    fn default() -> Self {
        Self {
            using: AHashSet::from([CapabilityURI::Core]),
            method_calls: vec![],
            created_ids: None,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct MethodArguments<D: DataType, M: Method> {
    pub(crate) args: serde_json::Map<String, serde_json::Value>,

    _datatype: PhantomData<D>,
    _method: PhantomData<M>,
}

impl<D, M> MethodArguments<D, M>
where
    D: DataType,
    M: Method,
{
    pub fn new() -> Self {
        Self {
            args: serde_json::Map::new(),
            _datatype: PhantomData,
            _method: PhantomData,
        }
    }

    pub fn into_object(self) -> serde_json::Map<String, serde_json::Value> {
        self.args
    }

    pub(crate) fn insert<T: Serialize>(
        &mut self,
        name: &'static str,
        value: &MethodArgument<D, M, T>,
    ) {
        match value {
            MethodArgument::Value(val) => {
                self.args.insert(name.into(), json!(val));
            }
            MethodArgument::Ref(result_reference) => {
                self.args
                    .insert(format!("#{name}"), json!(result_reference));
            }
            MethodArgument::Unset => {
                self.args.remove(name);
            }
            MethodArgument::Null => {
                self.args.insert(name.into(), serde_json::Value::Null);
            }
        };
    }
}

/// The type wrapper for an argument for a method call.
#[derive(Debug, Clone)]
pub enum MethodArgument<D: DataType, M: Method, T> {
    Value(T),
    Ref(ResultReference<D, M, T>),
    Unset,
    Null,
}

impl<D, M, T> From<T> for MethodArgument<D, M, T>
where
    D: DataType,
    M: Method,
{
    fn from(value: T) -> Self {
        Self::Value(value)
    }
}

impl<D, M, T> From<ResultReference<D, M, T>> for MethodArgument<D, M, T>
where
    D: DataType,
    M: Method,
{
    fn from(reference: ResultReference<D, M, T>) -> Self {
        Self::Ref(reference)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn example_send_request() {
        let request = Request {
            using: AHashSet::from([CapabilityURI::Core]),
            method_calls: vec![
                ("method1", json!({}), "c1").into(),
                ("method2", json!({}), "c2").into(),
            ],
            created_ids: None,
        };

        let request_str = serde_json::to_string(&request).unwrap();

        assert_eq!(
            request_str,
            r#"{"using":["urn:ietf:params:jmap:core"],"methodCalls":[["method1",{},"c1"],["method2",{},"c2"]]}"#
        );
    }

    // Example from https://jmap.io/spec/rfc8620/#section-3.3.1
    #[test]
    fn example_receive_request() {
        let request_string = r#"
{
  "using": [ "urn:ietf:params:jmap:core", "urn:ietf:params:jmap:mail" ],
  "methodCalls": [
    [ "method1", {
      "arg1": "arg1data",
      "arg2": "arg2data"
    }, "c1" ],
    [ "method2", {
      "arg1": "arg1data"
    }, "c2" ],
    [ "method3", {}, "c3" ]
  ]
}
    "#;

        let request: Request = serde_json::from_str(request_string).unwrap();

        assert_eq!(
            request.using,
            AHashSet::from([CapabilityURI::Core, CapabilityURI::Mail])
        );

        assert_eq!(
            request.method_calls,
            vec![
                (
                    "method1",
                    json!({
                        "arg1": "arg1data",
                        "arg2": "arg2data",
                    }),
                    "c1"
                )
                    .into(),
                (
                    "method2",
                    json!({
                        "arg1": "arg1data"
                    }),
                    "c2"
                )
                    .into(),
                ("method3", json!({}), "c3").into()
            ]
        );

        assert_eq!(request.created_ids, None);
    }

    #[test]
    fn request_unsupported_capability_error() {
        let err_str = r#"
{
  "type": "urn:ietf:params:jmap:error:unknownCapability",
  "status": 400,
  "detail": "The Request object used capability 'https://example.com/apis/foobar', which is not supported by this server."
}
        "#;

        let err: RequestError = serde_json::from_str(err_str).unwrap();

        assert_eq!(err.ty, RequestErrorType::UnknownCapability);
        assert_eq!(err.status, 400);
        assert_eq!(
            err.detail,
            Some(
                r#"The Request object used capability 'https://example.com/apis/foobar', which is not supported by this server."#
                    .into()
            )
        );
        assert_eq!(err.limit, None);
    }

    #[test]
    fn request_too_big_for_server() {
        let err_str = r#"
{
  "type": "urn:ietf:params:jmap:error:limit",
  "limit": "maxSizeRequest",
  "status": 400,
  "detail": "The request is larger than the server is willing to process."
}"#;

        let err: RequestError = serde_json::from_str(err_str).unwrap();

        assert_eq!(err.ty, RequestErrorType::Limit);
        assert_eq!(err.limit, Some("maxSizeRequest".into()));
        assert_eq!(err.status, 400);
        assert_eq!(
            err.detail,
            Some("The request is larger than the server is willing to process.".into())
        );
    }
}
