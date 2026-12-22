mod echo;

pub use echo::*;

use crate::core::Invocation;

pub trait MethodResponse: From<Invocation> {}
