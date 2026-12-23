pub mod push;
pub mod requests;
pub mod responses;

pub use requests::{Request, RequestError, RequestErrorType};
pub use responses::Response;

use crate::mail::capabilities::{
    AccountMailCapabilities, AccountSubmissionCapabilities, AccountVacationResponseCapabilities,
    JmapMailCapabilities, JmapSubmissionCapabilities, JmapVacationResponseCapabilities,
};
use ahash::AHashMap;
use serde::{Deserialize, Serialize};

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
    #[serde(rename = "urn:ietf:params:jmap:submission")]
    submissions: Option<JmapSubmissionCapabilities>,
    #[serde(rename = "urn:ietf:params:jmap:vacationresponse")]
    vacation_response: Option<JmapVacationResponseCapabilities>,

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
pub struct JmapContactsCapabilities {}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub name: String,
    pub is_personal: bool,
    pub is_read_only: bool,
    pub account_capabilities: AHashMap<CapabilityURI, AccountCapabilities>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub enum AccountCapabilities {
    Mail(AccountMailCapabilities),
    Submission(AccountSubmissionCapabilities),
    VacationResponse(AccountVacationResponseCapabilities),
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

#[derive(Debug, Clone)]
pub enum RequestValue<T> {
    Value(T),
    Reference(ResultReference),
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

            fn caps_value(caps: &AccountCapabilities) -> serde_json::Value {
                match caps {
                    AccountCapabilities::Mail(mail) => serde_json::to_value(mail).unwrap(),
                    AccountCapabilities::Submission(submission) => {
                        serde_json::to_value(submission).unwrap()
                    }
                    AccountCapabilities::VacationResponse(vacation_response) => {
                        serde_json::to_value(vacation_response).unwrap()
                    }
                    AccountCapabilities::Other(value) => value.clone(),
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
                json!({
                    "maxMailboxesPerEmail": null,
                    "maxMailboxDepth": 10
                })
            );
            assert_eq!(
                caps_value(&john.account_capabilities[&CapabilityURI::Contacts]),
                json!({})
            );

            let jane = &session.accounts[&Id::from("A97813")];
            assert_eq!(jane.name, "jane@example.com");
            assert!(!jane.is_personal);
            assert!(jane.is_read_only);
            assert_eq!(jane.account_capabilities.len(), 1);
            assert_eq!(
                caps_value(&jane.account_capabilities[&CapabilityURI::Mail]),
                json!({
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
}
