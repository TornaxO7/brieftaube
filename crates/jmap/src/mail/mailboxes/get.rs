use crate::{
    core::{
        CapabilityURI, Id, Invocation, MethodRequest, MethodResponse, State,
        result_reference::{arg::MethodArgument, get::GetResultReferenceBuilder},
    },
    mail::mailboxes::Mailbox,
};
use ahash::AHashSet;
use bon::Builder;
use serde::{Deserialize, Serialize};

// == Method call
#[derive(Builder, Debug)]
#[builder(on(MethodArgument<_>, into), on(AHashSet<_>, into))]
pub struct MailboxGetRequest {
    account_id: Id,

    ids: Option<MethodArgument<Vec<Id>>>,
    properties: Option<AHashSet<super::MailboxProperty>>,
}

impl MethodRequest for MailboxGetRequest {
    type ResultRefBuilder = GetResultReferenceBuilder<Mailbox>;

    fn capability() -> CapabilityURI {
        CapabilityURI::Mail
    }

    fn method() -> &'static str {
        "Mailbox/get"
    }

    fn arguments(&self) -> serde_json::Value {
        todo!()
    }
}

// == Result reference
impl GetResultReferenceBuilder<Mailbox> {}

// == Response
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MailboxGetResponse {
    pub account_id: Id,
    pub state: State,
    pub list: Vec<Mailbox>,
    pub not_found: Vec<Id>,
}

impl From<Invocation> for MailboxGetResponse {
    fn from(inv: Invocation) -> Self {
        let data = inv.0;
        debug_assert_eq!(data.0, MailboxGetRequest::method());
        serde_json::from_value(data.1).unwrap()
    }
}

impl MethodResponse for MailboxGetResponse {}
