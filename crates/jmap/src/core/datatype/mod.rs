mod core;

pub use core::*;

use crate::core::CapabilityURI;

pub trait DataType: std::fmt::Debug {
    const NAME: &'static str;
    const CAPABILITY: CapabilityURI;
}
