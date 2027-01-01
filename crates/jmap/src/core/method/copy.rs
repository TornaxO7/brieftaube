use crate::core::method::Method;

pub struct Copy;

impl Method for Copy {
    const NAME: &'static str = "copy";
}
