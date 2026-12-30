use crate::{
    core::{CapabilityURI, MethodRequest, result_reference::query::QueryResultReferenceBuilder},
    mail::mailboxes::Mailbox,
};

#[derive(Debug)]
pub struct MailboxQueryRequest {}

impl MethodRequest for MailboxQueryRequest {
    type ResultRefBuilder = QueryResultReferenceBuilder<Mailbox>;

    fn capability() -> CapabilityURI {
        CapabilityURI::Mail
    }

    fn method() -> &'static str {
        "Mailbox/query"
    }

    fn arguments(&self) -> serde_json::Value {
        todo!()
    }
}

// == Result reference
impl QueryResultReferenceBuilder<Mailbox> {}

#[derive(Debug)]
pub struct MailboxQueryResponse {}
