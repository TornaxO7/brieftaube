use ahash::AHashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JmapMailCapabilities {}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JmapSubmissionCapabilities {}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JmapVacationResponseCapabilities {}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AccountMailCapabilities {
    max_mailboxes_per_email: Option<u64>,
    max_mailbox_depth: Option<u64>,
    max_size_mailbox_name: u64,
    max_size_attachments_per_email: u64,
    email_query_sort_options: Vec<String>,
    may_create_top_level_mailbox: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AccountSubmissionCapabilities {
    max_delayed_send: u64,
    submission_extensions: AHashMap<String, Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AccountVacationResponseCapabilities {}
