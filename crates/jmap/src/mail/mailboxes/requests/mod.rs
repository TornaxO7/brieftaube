mod get;
mod query;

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

impl Property {
    pub fn get_path_name(&self) -> String {
        serde_json::to_string(self).unwrap()
    }
}
