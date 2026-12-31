use crate::{
    core::{
        CapabilityURI, Id, MethodRequest, QueryFilter, QueryFilterCondition,
        result_reference::query::QueryResultReferenceBuilder,
    },
    mail::{Role, mailboxes::Mailbox},
};

#[derive(Debug)]
pub struct MailboxQueryRequest {
    pub account_id: Id,
    pub filter: Option<QueryFilter>,
}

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

// Filter
#[derive(Debug)]
pub enum MailboxFilter {
    ParentId(Option<Id>),
    Name(String),
    Role(Option<Role>),
    HasAnyRole(bool),
    IsSubscribed(bool),
}

impl QueryFilterCondition for MailboxFilter {}
