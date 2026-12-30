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
}

// impl Property {
//     pub fn get_path_name(&self) -> String {
//         match serde_json::to_value(self).unwrap() {
//             serde_json::Value::String(property) => property,
//             _ => unreachable!(),
//         }
//     }
// }
