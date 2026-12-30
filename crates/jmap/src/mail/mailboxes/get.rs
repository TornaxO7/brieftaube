use crate::{
    core::{CapabilityURI, Id, MethodCallObject, result_reference::get::GetResultReferenceBuilder},
    mail::mailboxes::Mailbox,
};
use ahash::AHashSet;

// == Method call
#[derive(Debug)]
pub struct MailboxGetRequest {
    pub account_id: Id,
    pub ids: Option<Vec<Id>>,
    pub properties: Option<AHashSet<super::Property>>,
}

impl MethodCallObject for MailboxGetRequest {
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

// == Response
#[derive(Debug)]
pub struct MailboxGetResponse {}
