//! Typed error hierarchy for pure VRM 0.x / 1.0 parsing and bounds validation.

use thiserror::Error;

/// Error returned when parsing or validating a VRM 0.x / 1.0 glTF container.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum VrmError {
    /// Malformed or unsupported glTF / VRM container structure.
    #[error("invalid VRM asset: {0}")]
    Parse(String),
    /// Geometry, texture, or skeleton index out of bounds.
    #[error("VRM bounds validation failed: {0}")]
    InvalidBounds(String),
}

#[cfg(test)]
mod tests {
    use super::VrmError;

    #[test]
    fn formats_vrm_error_variants() {
        let parse = VrmError::Parse("bad header".to_owned());
        assert!(parse.to_string().contains("bad header"));

        let bounds = VrmError::InvalidBounds("index out of range".to_owned());
        assert!(bounds.to_string().contains("index out of range"));
    }
}
