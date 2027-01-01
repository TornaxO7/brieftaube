use crate::core::method::Method;

#[derive(Debug)]
pub struct Copy;

impl Method for Copy {
    const NAME: &'static str = "copy";
}
