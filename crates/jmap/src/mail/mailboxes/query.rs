use crate::{
    core::{
        CapabilityURI, Comparator, ComparatorProperty, Id, MethodRequest, QueryFilter,
        QueryFilterCondition, result_reference::query::QueryResultReferenceBuilder,
    },
    mail::{Role, mailboxes::Mailbox},
};

#[derive(Debug)]
pub struct MailboxQueryRequest {
    pub account_id: Id,
    pub filter: Option<QueryFilter>,
    pub sort: Option<Vec<Comparator<MailboxComparatorProperty>>>,
    pub position: i64,
    pub anchor: Option<Id>,
    pub anchor_offset: i64,
    pub limit: Option<u64>,
    pub calculate_total: bool,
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

#[derive(Debug)]
pub enum MailboxComparatorProperty {
    SortOrder,
    Name(String),
}

impl ComparatorProperty for MailboxComparatorProperty {}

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
