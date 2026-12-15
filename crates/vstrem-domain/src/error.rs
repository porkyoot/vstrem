//! Typed algebraic errors for `vstrem-domain`.

use thiserror::Error;

/// Domain invariant violation error.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum DomainError {
    /// A numeric value was `NaN` or infinite.
    #[error("{0} must be finite")]
    NonFinite(&'static str),
    /// A numeric value fell outside its legal domain interval.
    #[error("{field} value {value} is out of range")]
    OutOfRange {
        /// Name of the bounded domain type or field.
        field: &'static str,
        /// Rejected value.
        value: f32,
    },
    /// An avatar asset path failed structural validation.
    #[error("invalid avatar asset path: {0}")]
    InvalidAvatarPath(&'static str),
}
