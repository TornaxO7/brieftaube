mod core;

pub use core::*;

use crate::core::CapabilityURI;
use serde::Serialize;

pub trait DataType: std::fmt::Debug {
    type Property: Serialize;

    const NAME: &'static str;
    const CAPABILITY: CapabilityURI;
}
