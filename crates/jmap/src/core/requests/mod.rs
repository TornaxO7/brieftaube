mod error;
mod filter;
mod sort;

pub use error::{RequestError, RequestErrorType};
pub use filter::*;
pub use sort::*;

use crate::core::{
    CapabilityURI, Id, Invocation, ResultReference, ResultReferenceBuilder, State,
    datatype::DataType,
    method::{Changes, Copy, Get, Method, Query, QueryChanges, Set},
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

// == MethodArguments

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
    pub(crate) fn into_object(self) -> serde_json::Map<String, serde_json::Value> {
        self.args
    }

    /// Set the given argument name to the given value.
    pub(crate) fn set<T: Serialize>(&mut self, name: &'static str, value: MethodArgument<T>) {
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

impl<D: DataType> MethodArguments<D, Get> {
    pub fn new(account_id: Id) -> Self {
        Self {
            args: json!({
                "accountId": account_id,
            })
            .as_object()
            .unwrap()
            .to_owned(),

            _datatype: PhantomData,
            _method: PhantomData,
        }
    }

    pub fn ids<Arg, Ids>(mut self, ids: Arg) -> Self
    where
        Arg: Into<MethodArgument<Ids>>,
        Ids: Iterator<Item = Id>,
    {
        self.set("ids", ids.into().map(|ids| ids.collect::<Vec<Id>>()));
        self
    }

    pub fn properties<Arg, Properties>(mut self, properties: Arg) -> Self
    where
        Arg: Into<MethodArgument<Properties>>,
        Properties: Iterator<Item = D::Property>,
    {
        let arg = properties.into();
        let properties = arg.map(|properties| properties.collect::<Vec<D::Property>>());

        self.set("properties", properties);
        self
    }
}

impl<D: DataType> MethodArguments<D, Changes> {
    pub fn new(account_id: Id, since_state: State) -> Self {
        Self {
            args: json!({
                "accountId": account_id,
                "sinceState": since_state,
            })
            .as_object()
            .cloned()
            .unwrap(),
            _datatype: PhantomData,
            _method: PhantomData,
        }
    }

    pub fn max_changes<Arg>(mut self, max_changes: Arg) -> Self
    where
        Arg: Into<MethodArgument<u64>>,
    {
        self.set("maxChanges", max_changes.into());
        self
    }
}

impl<D: DataType> MethodArguments<D, Set> {
    pub fn new(account_id: Id) -> Self {
        Self {
            args: json!({
                "accountId": account_id,
            })
            .as_object()
            .cloned()
            .unwrap(),
            _datatype: PhantomData,
            _method: PhantomData,
        }
    }

    pub fn if_in_state<Arg>(mut self, in_state: Arg) -> Self
    where
        Arg: Into<MethodArgument<State>>,
    {
        self.set("ifInState", in_state.into());
        self
    }

    pub fn create(self) -> Self {
        todo!();
    }

    pub fn update(self) -> Self {
        todo!();
    }

    pub fn destroy<Arg, Ids>(mut self, ids: Arg) -> Self
    where
        Arg: Into<MethodArgument<Ids>>,
        Ids: Iterator<Item = Id>,
    {
        self.set("destroy", ids.into().map(|ids| ids.collect::<Vec<Id>>()));
        self
    }
}

impl<D: DataType> MethodArguments<D, Copy> {
    pub fn new(from_account_id: Id, account_id: Id) -> Self {
        todo!("`create` argument is missing");
        Self {
            args: json!({
                "fromAccountId": from_account_id,
                "accountId": account_id,
            })
            .as_object()
            .cloned()
            .unwrap(),
            _datatype: PhantomData,
            _method: PhantomData,
        }
    }

    pub fn if_from_in_state<Arg>(mut self, from_in_state: Arg) -> Self
    where
        Arg: Into<MethodArgument<State>>,
    {
        self.set("ifFromInState", from_in_state.into());
        self
    }

    pub fn if_in_state<Arg>(mut self, in_state: Arg) -> Self
    where
        Arg: Into<MethodArgument<State>>,
    {
        self.set("ifInState", in_state.into());
        self
    }

    pub fn on_success_destroy_original<Arg>(mut self, should: Arg) -> Self
    where
        Arg: Into<MethodArgument<bool>>,
    {
        self.set("onSuccessDestroyOriginal", should.into());
        self
    }

    pub fn destroy_from_if_in_state<Arg>(mut self, state: Arg) -> Self
    where
        Arg: Into<MethodArgument<State>>,
    {
        self.set("destroyFromIfInState", state.into());
        self
    }
}

impl<D: DataType> MethodArguments<D, Query> {
    pub fn new(account_id: Id) -> Self {
        Self {
            args: json!({
                "accountId": account_id,
            })
            .as_object()
            .cloned()
            .unwrap(),
            _datatype: PhantomData,
            _method: PhantomData,
        }
    }

    pub fn filter<Arg>(mut self, filter: Arg) -> Self
    where
        Arg: Into<MethodArgument<QueryFilter>>,
    {
        self.set("filter", filter.into());
        self
    }

    pub fn sort<Arg>(mut self, sort: Arg) -> Self
    where
        Arg: Into<MethodArgument<Comparator<D::Property>>>,
    {
        self.set("sort", sort.into());
        self
    }

    pub fn position<Arg>(mut self, position: Arg) -> Self
    where
        Arg: Into<MethodArgument<i64>>,
    {
        self.set("position", position.into());
        self
    }

    pub fn anchor<Arg>(mut self, anchor: Arg) -> Self
    where
        Arg: Into<MethodArgument<Id>>,
    {
        self.set("anchor", anchor.into());
        self
    }

    pub fn anchor_offset<Arg>(mut self, anchor_offset: Arg) -> Self
    where
        Arg: Into<MethodArgument<i64>>,
    {
        self.set("anchorOffset", anchor_offset.into());
        self
    }

    pub fn limit<Arg>(mut self, limit: Arg) -> Self
    where
        Arg: Into<MethodArgument<u64>>,
    {
        self.set("limit", limit.into());
        self
    }

    pub fn calculate_total<Arg>(mut self, calculate_total: Arg) -> Self
    where
        Arg: Into<MethodArgument<bool>>,
    {
        self.set("calculateTotal", calculate_total.into());
        self
    }
}

impl<D: DataType> MethodArguments<D, QueryChanges> {
    pub fn new(account_id: Id, since_query_state: State) -> Self {
        Self {
            args: json!({
                "accountId": account_id,
                "sinceQueryState": since_query_state
            })
            .as_object()
            .cloned()
            .unwrap(),
            _datatype: PhantomData,
            _method: PhantomData,
        }
    }

    pub fn filter<Arg>(mut self, filter: Arg) -> Self
    where
        Arg: Into<MethodArgument<QueryFilter>>,
    {
        self.set("filter", filter.into());
        self
    }

    pub fn sort<Arg>(mut self, sort: Arg) -> Self
    where
        Arg: Into<MethodArgument<Comparator<D::Property>>>,
    {
        self.set("sort", sort.into());
        self
    }

    pub fn max_changes<Arg>(mut self, max_changes: Arg) -> Self
    where
        Arg: Into<MethodArgument<u64>>,
    {
        self.set("maxChanges", max_changes.into());
        self
    }

    pub fn up_to_id<Arg>(mut self, up_to_id: Arg) -> Self
    where
        Arg: Into<MethodArgument<Id>>,
    {
        self.set("upToId", up_to_id.into());
        self
    }

    pub fn calculate_total<Arg>(mut self, calulate_total: Arg) -> Self
    where
        Arg: Into<MethodArgument<QueryFilter>>,
    {
        self.set("calculateTotal", calulate_total.into());
        self
    }
}

// == MethodArgument

/// The type wrapper for an argument for a method call.
#[derive(Debug, Clone)]
pub enum MethodArgument<T> {
    Value(T),
    Ref(ResultReference<T>),
    Unset,
    Null,
}

impl<T> MethodArgument<T> {
    pub(crate) fn map<U>(self, f: impl Fn(T) -> U) -> MethodArgument<U> {
        match self {
            MethodArgument::Value(value) => MethodArgument::Value(f(value)),
            MethodArgument::Ref(result_reference) => MethodArgument::Ref(result_reference.cast()),
            MethodArgument::Unset => MethodArgument::Unset,
            MethodArgument::Null => MethodArgument::Null,
        }
    }
}

impl<T> From<T> for MethodArgument<T> {
    fn from(value: T) -> Self {
        Self::Value(value)
    }
}

impl<T> From<ResultReference<T>> for MethodArgument<T> {
    fn from(reference: ResultReference<T>) -> Self {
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
