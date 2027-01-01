use crate::core::method::Method;

pub struct Get;

impl Method for Get {
    const NAME: &'static str = "get";
}
