use crate::core::method::Method;

#[derive(Debug)]
pub struct Set;

impl Method for Set {
    const NAME: &'static str = "set";
}
