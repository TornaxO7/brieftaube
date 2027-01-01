use crate::core::method::Method;

pub struct QueryChanges;

impl Method for QueryChanges {
    const NAME: &'static str = "queryChanges";
}
