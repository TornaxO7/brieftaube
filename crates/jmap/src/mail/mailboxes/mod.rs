mod get;
mod query;

pub use get::*;
pub use query::*;
use serde_json::json;

use crate::core::{
    CapabilityURI, Id,
    datatype::{DataType, DataTypeProperty},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Mailbox {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<Id>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "::serde_with::rust::double_option"
    )]
    pub parent_id: Option<Option<Id>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "::serde_with::rust::double_option"
    )]
    pub role: Option<Option<Role>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_emails: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unread_emails: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_threads: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unread_threads: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub my_rights: Option<MailboxRights>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_subscribed: Option<bool>,
}

impl Mailbox {
    pub fn merge(&mut self, other: Mailbox) {
        if let Some(id) = other.id {
            self.id = Some(id);
        }

        if let Some(name) = other.name {
            self.name = Some(name);
        }

        if let Some(parent_id) = other.parent_id {
            self.parent_id = Some(parent_id);
        }

        if let Some(role) = other.role {
            self.role = Some(role);
        }

        if let Some(sort_order) = other.sort_order {
            self.sort_order = Some(sort_order);
        }

        if let Some(total_emails) = other.total_emails {
            self.total_emails = Some(total_emails);
        }

        if let Some(unread_mails) = other.unread_emails {
            self.unread_emails = Some(unread_mails);
        }

        if let Some(total_threads) = other.total_threads {
            self.total_threads = Some(total_threads);
        }

        if let Some(unread_threads) = other.unread_threads {
            self.unread_threads = Some(unread_threads);
        }

        if let Some(my_rights) = other.my_rights {
            self.my_rights = Some(my_rights);
        }

        if let Some(is_subscribed) = other.is_subscribed {
            self.is_subscribed = Some(is_subscribed);
        }
    }
}

impl DataType for Mailbox {
    type Property = MailboxProperty;
    const NAME: &'static str = "Mailbox";
    const CAPABILITY: CapabilityURI = CapabilityURI::Mail;
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Role {
    Archive,
    Drafts,
    Important,
    Inbox,
    Junk,
    Sent,
    Trash,
    #[serde(untagged)]
    Other(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct MailboxRights {
    pub may_read_items: bool,
    pub may_add_items: bool,
    pub may_remove_items: bool,
    pub may_set_seen: bool,
    pub may_set_keywords: bool,
    pub may_create_child: bool,
    pub may_rename: bool,
    pub may_delete: bool,
    pub may_submit: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, Copy)]
#[serde(rename_all = "camelCase")]
pub enum MailboxProperty {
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
}

impl DataTypeProperty for MailboxProperty {
    fn name(&self) -> String {
        match json!(self) {
            serde_json::Value::String(s) => s,
            _ => unreachable!(),
        }
    }
}
