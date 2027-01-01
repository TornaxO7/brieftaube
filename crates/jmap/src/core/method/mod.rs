mod changes;
mod copy;
mod echo;
mod get;
mod query;
mod query_changes;
mod set;

pub use changes::*;
pub use copy::*;
pub use echo::*;
pub use get::*;
pub use query::*;
pub use query_changes::*;
pub use set::*;

pub trait Method: std::fmt::Debug {
    const NAME: &'static str;
}
