pub mod requests;
pub mod responses;

use crate::core::{requests::MethodCallObject, responses::MethodResponse};
use ahash::AHashMap;
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Hash, PartialEq, Eq)]
#[serde(transparent)]
pub struct Id(String);

impl Id {
    pub fn new() -> Self {
        let id = format!(
            "brieftaube-{}",
            std::iter::repeat_with(fastrand::alphanumeric)
                .take(10)
                .collect::<String>()
        );

        Self(id)
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl From<String> for Id {
    fn from(id: String) -> Self {
        Self(id)
    }
}

impl From<&str> for Id {
    fn from(id: &str) -> Self {
        Self(id.to_string())
    }
}

impl Default for Id {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Hash, PartialEq, Eq)]
pub enum CapabilityURI {
    #[serde(rename = "urn:ietf:params:jmap:core")]
    Core,
    #[serde(rename = "urn:ietf:params:jmap:mail")]
    Mail,
    #[serde(rename = "urn:ietf:params:jmap:contacts")]
    Contacts,
    #[serde(untagged)]
    Other(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, Hash, PartialEq, Eq)]
#[serde(transparent)]
pub struct State(String);

impl From<String> for State {
    fn from(state: String) -> Self {
        Self(state)
    }
}

impl From<&str> for State {
    fn from(state: &str) -> Self {
        Self(state.into())
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub capabilities: Capabilities,
    pub accounts: AHashMap<Id, Account>,
    pub primary_accounts: AHashMap<CapabilityURI, Id>,
    pub username: String,
    pub api_url: String,
    pub download_url: String,
    pub upload_url: String,
    pub event_source_url: String,
    pub state: State,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Capabilities {
    #[serde(rename = "urn:ietf:params:jmap:core")]
    core: JmapCoreCapabilities,
    #[serde(rename = "urn:ietf:params:jmap:mail")]
    mail: Option<JmapMailCapabilities>,
    #[serde(rename = "urn:ietf:params:jmap:contacts")]
    contacts: Option<JmapContactsCapabilities>,
    #[serde(flatten)]
    other: AHashMap<CapabilityURI, serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JmapCoreCapabilities {
    max_size_upload: u64,
    max_concurrent_upload: u64,
    max_size_request: u64,
    max_concurrent_requests: u64,
    max_calls_in_request: u64,
    max_objects_in_get: u64,
    max_objects_in_set: u64,
    collation_algorithms: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JmapMailCapabilities {}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JmapContactsCapabilities {}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub name: String,
    pub is_personal: bool,
    pub is_read_only: bool,
    pub account_capabilities: AHashMap<CapabilityURI, AccountCapabilities>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AccountCapabilities {
    #[serde(untagged)]
    Other(serde_json::Value),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(transparent)]
pub struct Invocation((String, serde_json::Value, Id));

impl From<(String, serde_json::Value, Id)> for Invocation {
    fn from(invocation: (String, serde_json::Value, Id)) -> Self {
        Self(invocation)
    }
}

impl From<(&str, serde_json::Value, &str)> for Invocation {
    fn from(value: (&str, serde_json::Value, &str)) -> Self {
        Self((value.0.into(), value.1, value.2.into()))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    pub(crate) using: Vec<CapabilityURI>,
    pub(crate) method_calls: Vec<Invocation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) created_ids: Option<AHashMap<Id, Id>>,
}

impl Request {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push<M>(&mut self, method_call: M) -> ResultReferenceBuilder
    where
        M: MethodCallObject,
    {
        let id = self.next_method_call_id();
        let invocation: Invocation =
            (M::method_name().into(), method_call.arguments(), id.clone()).into();

        self.method_calls.push(invocation);

        ResultReferenceBuilder::new(id, M::method_name())
    }

    // pub fn get<O: ObjGet>(&mut self, obj: O) -> ResultReference {
    //     self.push_method_call(format!("{}/get", O::name()), json!(obj));
    // }

    // pub fn query<O: ObjQuery>(&mut self, obj: O) {
    //     self.push_method_call(format!("{}/query", O::name()), json!(obj));
    // }

    // fn push_method_call(
    //     &mut self,
    //     method_call_name: String,
    //     arguments: serde_json::Value,
    // ) -> ResultReference {
    //     let id = self.next_method_call_id();

    //     let invocation: Invocation = (method_call_name, arguments, id).into();
    //     self.method_calls.push(invocation);

    //     // TODO: HERE
    //     ResultReference {
    //         result_of: id,
    //         name: method_call_name,
    //         path: (),
    //     }
    // }

    fn next_method_call_id(&self) -> Id {
        Id(format!("b{}", self.method_calls.len()))
    }
}

impl Default for Request {
    fn default() -> Self {
        Self {
            using: vec![CapabilityURI::Core],
            method_calls: vec![],
            created_ids: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum RequestValue<T> {
    Value(T),
    Reference(ResultReference),
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Response {
    #[serde(deserialize_with = "deserialize_method_responses")]
    method_responses: Vec<Result<Invocation, MethodCallError>>,
    created_ids: Option<AHashMap<Id, Id>>,
    session_state: State,
}

impl Response {
    pub fn pop<T: MethodResponse>(&mut self) -> Option<Result<T, MethodCallError>> {
        self.method_responses
            .pop()
            .map(|response_call| response_call.map(|method_response| method_response.into()))
    }
}

#[derive(thiserror::Error, Debug, Serialize, Deserialize)]
#[error("")]
pub struct RequestError {
    #[serde(rename = "type")]
    pub ty: RequestErrorType,
    pub status: u16,
    pub detail: Option<String>,
    pub limit: Option<String>,
}

#[derive(thiserror::Error, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum RequestErrorType {
    #[error(r#"The client included a capability in the "using" property of the request that the server does not support."#)]
    #[serde(rename = "urn:ietf:params:jmap:error:unknownCapability")]
    UnknownCapability,

    #[error(r#" The content type of the request was not `application/json` or the request did not parse as I-JSON."#)]
    #[serde(rename = "urn:ietf:params:jmap:error:notJSON")]
    NotJson,

    #[error(r#" The request parsed as JSON but did not match the type signature of the Request object."#)]
    #[serde(rename = "urn:ietf:params:jmap:error:notRequest")]
    NotRequest,

    #[error(r#" The request was not processed as it would have exceeded one of the request limits defined on the capability object, such as maxSizeRequest, maxCallsInRequest, or maxConcurrentRequests. A "limit" property MUST also be present on the "problem details" object, containing the name of the limit being applied."#)]
    #[serde(rename = "urn:ietf:params:jmap:error:limit")]
    Limit,

    #[serde(untagged)]
    #[error("{0}")]
    Other(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(transparent)]
pub struct MethodCallError((serde_json::Value, Id));

impl From<(serde_json::Value, &str)> for MethodCallError {
    fn from(err: (serde_json::Value, &str)) -> Self {
        Self((err.0, err.1.into()))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ResultReference {
    result_of: Id,
    name: String,
    path: String,
}

pub struct ResultReferenceBuilder {
    result_of: Id,
    name: String,
}

impl ResultReferenceBuilder {
    pub fn new<S: Into<String>>(result_of: Id, name: S) -> Self {
        Self {
            result_of,
            name: name.into(),
        }
    }

    pub fn build<S: Into<String>>(self, path: S) -> ResultReference {
        let Self { result_of, name } = self;

        ResultReference {
            path: path.into(),
            result_of,
            name,
        }
    }
}

fn deserialize_method_responses<'de, D>(
    d: D,
) -> Result<Vec<Result<Invocation, MethodCallError>>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = Vec::<(String, serde_json::Value, Id)>::deserialize(d)?;
    raw.into_iter()
        .map(|(name, args, id)| {
            if name == "error" {
                Ok(Err(MethodCallError((args, id))))
            } else {
                Ok(Ok(Invocation((name, args, id))))
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    mod session {
        use super::*;

        #[test]
        fn simple_session_example() {
            let session_response_str = r#"
            {
  "capabilities": {
    "urn:ietf:params:jmap:core": {
      "maxSizeUpload": 50000000,
      "maxConcurrentUpload": 8,
      "maxSizeRequest": 10000000,
      "maxConcurrentRequests": 8,
      "maxCallsInRequest": 32,
      "maxObjectsInGet": 256,
      "maxObjectsInSet": 128,
      "collationAlgorithms": [
        "i;ascii-numeric",
        "i;ascii-casemap",
        "i;unicode-casemap"
      ]
    },
    "urn:ietf:params:jmap:mail": {},
    "urn:ietf:params:jmap:contacts": {},
    "https://example.com/apis/foobar": {
      "maxFoosFinangled": 42
    }
  },
  "accounts": {
    "A13824": {
      "name": "john@example.com",
      "isPersonal": true,
      "isReadOnly": false,
      "accountCapabilities": {
        "urn:ietf:params:jmap:mail": {
          "maxMailboxesPerEmail": null,
          "maxMailboxDepth": 10
        },
        "urn:ietf:params:jmap:contacts": {
        }
      }
    },
    "A97813": {
      "name": "jane@example.com",
      "isPersonal": false,
      "isReadOnly": true,
      "accountCapabilities": {
        "urn:ietf:params:jmap:mail": {
          "maxMailboxesPerEmail": 1,
          "maxMailboxDepth": 10
        }
      }
    }
  },
  "primaryAccounts": {
    "urn:ietf:params:jmap:mail": "A13824",
    "urn:ietf:params:jmap:contacts": "A13824"
  },
  "username": "john@example.com",
  "apiUrl": "https://jmap.example.com/api/",
  "downloadUrl": "https://jmap.example.com/download/{accountId}/{blobId}/{name}?accept={type}",
  "uploadUrl": "https://jmap.example.com/upload/{accountId}/",
  "eventSourceUrl": "https://jmap.example.com/eventsource/?types={types}&closeafter={closeafter}&ping={ping}",
  "state": "75128aab4b1b"}"#;

            let session: Session = serde_json::from_str(session_response_str).unwrap();

            assert_eq!(
                session.capabilities.core,
                JmapCoreCapabilities {
                    max_size_upload: 50000000,
                    max_concurrent_upload: 8,
                    max_size_request: 10000000,
                    max_concurrent_requests: 8,
                    max_calls_in_request: 32,
                    max_objects_in_get: 256,
                    max_objects_in_set: 128,
                    collation_algorithms: vec![
                        "i;ascii-numeric".into(),
                        "i;ascii-casemap".into(),
                        "i;unicode-casemap".into()
                    ]
                }
            );

            assert_eq!(session.capabilities.mail.unwrap(), JmapMailCapabilities {});

            assert_eq!(
                session.capabilities.contacts.unwrap(),
                JmapContactsCapabilities {}
            );

            let mut other_capabilities = session.capabilities.other.iter();
            let next = other_capabilities.next().unwrap();
            assert_eq!(
                next.0,
                &CapabilityURI::Other("https://example.com/apis/foobar".into())
            );
            assert_eq!(
                next.1,
                &json!({
                    "maxFoosFinangled": 42
                })
            );

            assert!(other_capabilities.next().is_none());

            fn caps_value(caps: &AccountCapabilities) -> &serde_json::Value {
                match caps {
                    AccountCapabilities::Other(value) => value,
                }
            }

            assert_eq!(session.accounts.len(), 2);

            let john = &session.accounts[&Id::from("A13824")];
            assert_eq!(john.name, "john@example.com");
            assert!(john.is_personal);
            assert!(!john.is_read_only);
            assert_eq!(john.account_capabilities.len(), 2);
            assert_eq!(
                caps_value(&john.account_capabilities[&CapabilityURI::Mail]),
                &json!({
                    "maxMailboxesPerEmail": null,
                    "maxMailboxDepth": 10
                })
            );
            assert_eq!(
                caps_value(&john.account_capabilities[&CapabilityURI::Contacts]),
                &json!({})
            );

            let jane = &session.accounts[&Id::from("A97813")];
            assert_eq!(jane.name, "jane@example.com");
            assert!(!jane.is_personal);
            assert!(jane.is_read_only);
            assert_eq!(jane.account_capabilities.len(), 1);
            assert_eq!(
                caps_value(&jane.account_capabilities[&CapabilityURI::Mail]),
                &json!({
                    "maxMailboxesPerEmail": 1,
                    "maxMailboxDepth": 10
                })
            );
            assert!(
                !jane
                    .account_capabilities
                    .contains_key(&CapabilityURI::Contacts)
            );

            assert_eq!(session.primary_accounts.len(), 2);
            assert_eq!(
                session.primary_accounts[&CapabilityURI::Mail],
                Id::from("A13824")
            );
            assert_eq!(
                session.primary_accounts[&CapabilityURI::Contacts],
                Id::from("A13824")
            );

            assert_eq!(session.username, "john@example.com");
            assert_eq!(session.api_url, "https://jmap.example.com/api/");
            assert_eq!(
                session.download_url,
                "https://jmap.example.com/download/{accountId}/{blobId}/{name}?accept={type}"
            );
            assert_eq!(
                session.upload_url,
                "https://jmap.example.com/upload/{accountId}/"
            );
            assert_eq!(
                session.event_source_url,
                "https://jmap.example.com/eventsource/?types={types}&closeafter={closeafter}&ping={ping}"
            );
            assert_eq!(session.state, State::from("75128aab4b1b"));
        }
    }

    mod requests {
        use super::*;

        #[test]
        fn example_send_request() {
            let request = Request {
                using: vec![CapabilityURI::Core],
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
                vec![CapabilityURI::Core, CapabilityURI::Mail]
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

    mod responses {
        use super::*;

        // Example from https://jmap.io/spec/rfc8620/#section-3.4.1
        #[test]
        fn example_response() {
            let response_string = r#"
             {
  "methodResponses": [
    [ "method1", {
      "arg1": 3,
      "arg2": "foo"
    }, "c1" ],
    [ "method2", {
      "isBlah": true
    }, "c2" ],
    [ "anotherResponseFromMethod2", {
      "data": 10,
      "yetmoredata": "Hello"
    }, "c2"],
    [ "error", {
      "type":"unknownMethod"
    }, "c3" ]
  ],
  "sessionState": "75128aab4b1b"
}
         "#;

            let response: Response = serde_json::from_str(response_string).unwrap();

            assert_eq!(
                response.method_responses,
                vec![
                    Ok((
                        "method1",
                        json!({
                            "arg1": 3,
                            "arg2": "foo"
                        }),
                        "c1".into()
                    )
                        .into()),
                    Ok((
                        "method2",
                        json!({
                            "isBlah": true
                        }),
                        "c2"
                    )
                        .into()),
                    Ok((
                        "anotherResponseFromMethod2",
                        json!({
                            "data": 10,
                            "yetmoredata": "Hello"
                        }),
                        "c2"
                    )
                        .into()),
                    Err((
                        json!({
                            "type": "unknownMethod"
                        }),
                        "c3"
                    )
                        .into())
                ]
            );
            assert_eq!(response.created_ids, None);
            assert_eq!(response.session_state, "75128aab4b1b".into());
        }
    }
}
