mod echo;

use crate::core::{CapabilityURI, datatype::DataType};

#[derive(Debug)]
pub struct Core;

impl DataType for Core {
    const NAME: &'static str = "Core";

    const CAPABILITY: CapabilityURI = CapabilityURI::Core;
}
