use crate::core::method::Method;

#[derive(Debug)]
pub struct Changes;

impl Method for Changes {
    const NAME: &'static str = "changes";
}
