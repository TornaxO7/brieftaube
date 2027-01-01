use crate::{
    core::{
        CapabilityURI, Comparator, ComparatorProperty, Id, Invocation, MethodArgument,
        MethodArguments, MethodRequest, MethodResponse, QueryFilter, QueryFilterCondition,
        QueryResultReferenceBuilder, State,
    },
    mail::{Role, mailboxes::Mailbox},
};
use bon::Builder;
use serde::Deserialize;
use serde_json::json;

#[derive(Builder, Debug)]
#[builder(on(MethodArgument<_>, into))]
pub struct MailboxQueryRequest {
    account_id: MethodArgument<Id>,
    #[builder(default = MethodArgument::Null)]
    filter: MethodArgument<QueryFilter>,
    #[builder(
        default = MethodArgument::Null,
        with = |properties: impl IntoIterator<Item = Comparator<crate::mail::MailboxComparatorProperty>>| {
            MethodArgument::Value(properties.into_iter().collect())
        }
    )]
    sort: MethodArgument<Vec<Comparator<MailboxComparatorProperty>>>,
    #[builder(default = MethodArgument::Unset)]
    position: MethodArgument<i64>,
    #[builder(default = MethodArgument::Null)]
    anchor: MethodArgument<Id>,
    #[builder(default = MethodArgument::Unset)]
    anchor_offset: MethodArgument<i64>,
    #[builder(default = MethodArgument::Null)]
    limit: MethodArgument<u64>,
    #[builder(default = MethodArgument::Unset)]
    calculate_total: MethodArgument<bool>,
    #[builder(default = MethodArgument::Unset)]
    sort_as_tree: MethodArgument<bool>,
    #[builder(default = MethodArgument::Unset)]
    filter_as_tree: MethodArgument<bool>,
}

impl MethodRequest for MailboxQueryRequest {
    type ResultRefBuilder = QueryResultReferenceBuilder<Mailbox>;

    fn capability() -> CapabilityURI {
        CapabilityURI::Mail
    }

    fn method() -> &'static str {
        "Mailbox/query"
    }

    fn arguments(&self) -> MethodArguments {
        MethodArguments::builder()
            .insert("accountId", &self.account_id)
            .insert("filter", &self.filter)
            .insert("sort", &self.sort)
            .insert("position", &self.position)
            .insert("anchor", &self.anchor)
            .insert("anchorOffset", &self.anchor_offset)
            .insert("limit", &self.limit)
            .insert("calculateTotal", &self.calculate_total)
            .insert("sortAsTree", &self.sort_as_tree)
            .insert("filterAsTree", &self.filter_as_tree)
            .build()
    }
}

#[derive(Debug)]
pub enum MailboxComparatorProperty {
    SortOrder,
    Name,
}

impl ComparatorProperty for MailboxComparatorProperty {
    fn name(&self) -> String {
        match self {
            MailboxComparatorProperty::SortOrder => "sortOrder".into(),
            MailboxComparatorProperty::Name => "name".into(),
        }
    }
}

// == Result reference
impl QueryResultReferenceBuilder<Mailbox> {}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MailboxQueryResponse {
    pub account_id: Id,
    pub query_state: State,
    pub can_calculate_changes: bool,
    pub position: u64,
    pub ids: Vec<Id>,
    #[serde(default)]
    pub total: Option<u64>,
    #[serde(default)]
    pub limit: Option<u64>,
}

impl MethodResponse for MailboxQueryResponse {}

impl From<Invocation> for MailboxQueryResponse {
    fn from(invocation: Invocation) -> Self {
        let data = invocation.0;

        debug_assert_eq!(MailboxQueryRequest::method(), &data.0);

        serde_json::from_value(data.1).unwrap()
    }
}

// == Additional structs

// Filter
#[derive(Builder, Debug, Default)]
#[builder(on(String, into))]
pub struct MailboxFilter {
    parent_id: Option<Option<Id>>,
    name: Option<String>,
    role: Option<Option<Role>>,
    has_any_role: Option<bool>,
    is_subscribed: Option<bool>,
}

impl QueryFilterCondition for MailboxFilter {
    fn to_value(&self) -> serde_json::Value {
        let mut condition = serde_json::Map::new();

        if let Some(parent_id) = &self.parent_id {
            condition.insert("parentId".into(), json!(parent_id));
        }
        if let Some(name) = &self.name {
            condition.insert("name".into(), json!(name));
        }
        if let Some(role) = &self.role {
            condition.insert("role".into(), json!(role));
        }
        if let Some(has_any_role) = self.has_any_role {
            condition.insert("hasAnyRole".into(), json!(has_any_role));
        }
        if let Some(is_subscribed) = self.is_subscribed {
            condition.insert("isSubscribed".into(), json!(is_subscribed));
        }

        serde_json::Value::Object(condition)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn serialize_condition(filter: MailboxFilter) -> serde_json::Value {
        serde_json::to_value(QueryFilter::from(filter)).unwrap()
    }

    #[test]
    fn empty_mailbox_filter_serializes_as_empty_object() {
        assert_eq!(serialize_condition(MailboxFilter::default()), json!({}));
    }

    #[test]
    fn mailbox_filter_distinguishes_omitted_and_null_properties() {
        let filter = MailboxFilter::builder().parent_id(None).role(None).build();

        assert_eq!(
            serialize_condition(filter),
            json!({ "parentId": null, "role": null })
        );

        let filter = MailboxFilter::builder().name("Archive").build();

        assert_eq!(serialize_condition(filter), json!({ "name": "Archive" }));
    }

    #[test]
    fn mailbox_filter_serializes_all_properties_together() {
        let filter = MailboxFilter::builder()
            .parent_id(Some(Id::from("parent-id")))
            .name("Archive")
            .role(Some(Role::Archive))
            .has_any_role(true)
            .is_subscribed(false)
            .build();

        assert_eq!(
            serialize_condition(filter),
            json!({
                "parentId": "parent-id",
                "name": "Archive",
                "role": "archive",
                "hasAnyRole": true,
                "isSubscribed": false
            })
        );
    }
}
