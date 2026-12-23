use crate::{core::result_reference::get::GetRef, mail::mailboxes::requests::Mailbox};
use serde::{Deserialize, Serialize};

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

impl GetRef<Mailbox> {
    pub fn property(&self) -> Self {
        todo!()
    }
}
