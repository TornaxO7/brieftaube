use crate::core::method::Method;

#[derive(Debug)]
pub struct Get;

impl Method for Get {
    const NAME: &'static str = "get";
}
