mod echo;

use crate::core::{CapabilityURI, datatype::DataType};
use serde::Serialize;

#[derive(Debug)]
pub struct Core;

#[derive(Debug, Serialize)]
pub enum CoreProperty {}

impl DataType for Core {
    type Property = CoreProperty;

    const NAME: &'static str = "Core";

    const CAPABILITY: CapabilityURI = CapabilityURI::Core;
}
