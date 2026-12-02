pub mod entity;
pub mod executor;
pub mod field;
pub mod query;
pub mod sql;
pub mod types;  // ← ADD THIS
pub mod value;
pub use serde;
pub mod error;
pub use error::{Error, MigrationError, Result};
// Re-export wrapper types at crate root
pub use types::{DateTime, Decimal, JsonValue};

pub use entity::{Column, Entity};
pub use field::Field;
pub use query::Query;

#[cfg(test)]
mod tests;