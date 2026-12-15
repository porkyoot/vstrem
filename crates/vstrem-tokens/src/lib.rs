//! Canonical CIELAB `L*a*b*` Solarized and M3E visual tokens for `vstrem`.

mod lab;
mod telemetry_tokens;

pub use lab::{LabColor, Srgb8, TokenError};
pub use telemetry_tokens::TelemetryTokens;
