use crate::{
    core::result_reference::{ResultReference, get::GetResultReferenceBuilder},
    mail::mailboxes::{MailboxData, requests::Property},
};

impl GetResultReferenceBuilder<MailboxData> {
    pub fn property(self, property: Property) -> ResultReference<MailboxData> {
        ResultReference::new(
            self.method_call_id,
            self.method_call_name,
            format!("/list/*/{}", property.get_path_name()),
        )
    }
}
