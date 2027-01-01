use crate::core::method::Method;

#[derive(Debug)]
pub struct QueryChanges;

impl Method for QueryChanges {
    const NAME: &'static str = "queryChanges";
}
