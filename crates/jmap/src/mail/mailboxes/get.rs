use crate::{
    core::{
        CapabilityURI, Id, Invocation, MethodRequest, MethodResponse, State,
        result_reference::{
            arg::{MethodArgument, MethodArguments},
            get::GetResultReferenceBuilder,
        },
    },
    mail::mailboxes::Mailbox,
};
use ahash::AHashSet;
use bon::Builder;
use serde::Deserialize;

// == Method call
#[derive(Builder, Debug)]
#[builder(on(MethodArgument<_>, into))]
pub struct MailboxGetRequest {
    account_id: MethodArgument<Id>,

    #[builder(default = MethodArgument::Null)]
    ids: MethodArgument<Vec<Id>>,

    #[builder(
        default = MethodArgument::Null,
        with = |properties: impl IntoIterator<Item = crate::mail::MailboxProperty>| {
            MethodArgument::Value(properties.into_iter().collect())
        }
    )]
    properties: MethodArgument<AHashSet<super::MailboxProperty>>,
}

impl MethodRequest for MailboxGetRequest {
    type ResultRefBuilder = GetResultReferenceBuilder<Mailbox>;

    fn capability() -> CapabilityURI {
        CapabilityURI::Mail
    }

    fn method() -> &'static str {
        "Mailbox/get"
    }

    fn arguments(&self) -> MethodArguments {
        MethodArguments::builder()
            .insert("accountId", &self.account_id)
            .insert("ids", &self.ids)
            .insert("properties", &self.properties)
            .build()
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{core::result_reference::ResultReference, mail::MailboxProperty};
    use serde_json::json;

    #[test]
    fn arguments_use_null_for_unset_ids_and_properties() {
        let request = MailboxGetRequest::builder()
            .account_id(Id::from("account-id"))
            .build();

        assert_eq!(
            request.arguments().into_json(),
            json!({
                "accountId": "account-id",
                "ids": null,
                "properties": null
            })
        );
    }

    #[test]
    fn arguments_serialize_ids_and_properties() {
        let request = MailboxGetRequest::builder()
            .account_id(Id::from("account-id"))
            .ids(vec![Id::from("mailbox-1"), Id::from("mailbox-2")])
            .properties([MailboxProperty::Name, MailboxProperty::Id])
            .build();

        let arguments = request.arguments().into_json();

        assert_eq!(arguments["accountId"], json!("account-id"));
        assert_eq!(arguments["ids"], json!(["mailbox-1", "mailbox-2"]));
        assert!(arguments.get("#ids").is_none());

        let mut properties = arguments["properties"]
            .as_array()
            .unwrap()
            .iter()
            .map(|property| property.as_str().unwrap())
            .collect::<Vec<_>>();
        properties.sort_unstable();

        assert_eq!(properties, vec!["id", "name"]);
    }

    #[test]
    fn arguments_serialize_result_references_with_prefixed_name() {
        let ids = ResultReference::<Vec<Id>>::new(Id::from("b0"), "Mailbox/query", "/ids");
        let request = MailboxGetRequest::builder()
            .account_id(Id::from("account-id"))
            .ids(ids)
            .build();

        assert_eq!(
            request.arguments().into_json(),
            json!({
                "accountId": "account-id",
                "#ids": {
                    "resultOf": "b0",
                    "name": "Mailbox/query",
                    "path": "/ids"
                },
                "properties": null
            })
        );
    }
}
