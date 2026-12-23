use crate::core::{Id, RequestValue, requests::MethodCallObject};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug)]
pub struct Mailbox {
    pub account_id: Id,
    pub ids: Option<Vec<Id>>,
    pub properties: Option<Vec<Property>>,
}

impl MethodCallObject for Mailbox {
    fn method_name() -> &'static str {
        "Mailbox/get"
    }

    // TODO: Find a nice way how to accept result references for ids for example
    fn arguments(&self) -> serde_json::Value {
        json!({
            "accountId": self.account_id,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, Copy)]
#[serde(rename_all = "camelCase")]
pub enum Property {
    Id,
    Name,
    ParentId,
    Role,
    SortOrder,
    TotalEmails,
    UnreadEmails,
    TotalThreads,
    UnreadThreads,
    MyRights,
    IsSubscribed,
    ShareWith,
}
