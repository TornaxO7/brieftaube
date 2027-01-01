use crate::core::method::Method;

pub struct Query;

impl Method for Query {
    const NAME: &'static str = "query";
}
