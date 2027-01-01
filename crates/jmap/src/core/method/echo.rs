use crate::core::method::Method;

pub struct Echo;

impl Method for Echo {
    const NAME: &'static str = "echo";
}
