use crate::core::{CapabilityURI, MethodCallObject};

#[derive(Debug)]
pub struct MailboxQueryRequest {}

impl MethodCallObject for MailboxQueryRequest {
    type ResultRefBuilder = todo!();

    fn capability() -> CapabilityURI {
        CapabilityURI::Mail
    }

    fn method() -> &'static str {
        "Mailbox/query"
    }

    fn arguments(&self) -> serde_json::Value {
        todo!()
    }
}

#[derive(Debug)]
pub struct MailboxQueryResponse {}
