use crate::core::method::Method;

#[derive(Debug)]
pub struct Echo;

impl Method for Echo {
    const NAME: &'static str = "echo";
}
