use crate::core::{Id, State};
use ahash::AHashMap;
use serde::Deserialize;

pub mod event_source;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, Hash)]
pub enum TypeState {
    Email,
    EmailDelivery,
    CalendarEvent,
    Mailbox,
    #[serde(untagged)]
    Other(String),
}

#[derive(Debug, Clone, Deserialize)]
pub struct StateChangeObject {
    changed: AHashMap<Id, AHashMap<TypeState, State>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc_example() {
        let response_str = r#"
{
  "@type": "StateChange",
  "changed": {
    "a3123": {
      "Email": "d35ecb040aab",
      "EmailDelivery": "428d565f2440",
      "CalendarEvent": "87accfac587a"
    },
    "a43461d": {
      "Mailbox": "0af7a512ce70",
      "CalendarEvent": "7a4297cecd76"
    }
  }
}
        "#;

        let response: StateChangeObject = serde_json::from_str(response_str).unwrap();

        assert_eq!(
            response.changed,
            AHashMap::from([
                (
                    "a3123".into(),
                    AHashMap::from([
                        (TypeState::Email, "d35ecb040aab".into()),
                        (TypeState::EmailDelivery, "428d565f2440".into()),
                        (TypeState::CalendarEvent, "87accfac587a".into())
                    ])
                ),
                (
                    "a43461d".into(),
                    AHashMap::from([
                        (TypeState::Mailbox, "0af7a512ce70".into()),
                        (TypeState::CalendarEvent, "7a4297cecd76".into())
                    ])
                )
            ])
        );
    }
}
