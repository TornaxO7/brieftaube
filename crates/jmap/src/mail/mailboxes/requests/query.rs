use crate::{
    core::result_reference::{ResultReference, query::QueryResultReferenceBuilder},
    mail::mailboxes::MailboxData,
};

impl QueryResultReferenceBuilder<MailboxData> {
    pub fn ids(self) -> ResultReference<MailboxData> {
        ResultReference::new(self.method_call_id, self.method_call_name, "/ids")
    }
}
