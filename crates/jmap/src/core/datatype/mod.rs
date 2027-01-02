mod core;

pub use core::*;

use crate::core::CapabilityURI;
use serde::Serialize;

pub trait DataType: std::fmt::Debug {
    type Property: DataTypeProperty;

    const NAME: &'static str;
    const CAPABILITY: CapabilityURI;
}

pub trait DataTypeProperty: Serialize {
    fn name(&self) -> &'static str;
}
