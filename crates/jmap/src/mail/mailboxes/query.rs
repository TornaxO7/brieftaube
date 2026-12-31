use crate::{
    core::{
        CapabilityURI, Comparator, ComparatorProperty, Id, MethodRequest, QueryFilter,
        QueryFilterCondition, result_reference::query::QueryResultReferenceBuilder,
    },
    mail::{Role, mailboxes::Mailbox},
};
use bon::Builder;

#[derive(Builder, Debug)]
#[builder(on(Vec<_>, into))]
pub struct MailboxQueryRequest {
    account_id: Id,
    filter: Option<QueryFilter>,
    sort: Option<Vec<Comparator<MailboxComparatorProperty>>>,
    position: Option<i64>,
    anchor: Option<Id>,
    anchor_offset: Option<i64>,
    limit: Option<u64>,
    calculate_total: Option<bool>,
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
