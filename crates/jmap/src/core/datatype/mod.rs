mod core;

pub use core::*;

use crate::core::CapabilityURI;

pub trait DataType {
    const NAME: &'static str;
    const CAPABILITY: CapabilityURI;
}
