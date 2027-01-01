use crate::core::method::Method;

#[derive(Debug)]
pub struct Query;

impl Method for Query {
    const NAME: &'static str = "query";
}
