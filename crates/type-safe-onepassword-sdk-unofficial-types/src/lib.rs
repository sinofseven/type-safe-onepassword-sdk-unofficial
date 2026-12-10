//! Typed models for the third-party 1Password SDK wrapper, independent of Desktop App IPC.
//!
//! Serializing an item or create request includes its secret values in the wire payload.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod batch;
mod ids;
mod items;
mod secrets;
mod serde_helpers;
mod vaults;

pub use batch::*;
pub use ids::*;
pub use items::*;
pub use secrets::*;
pub use vaults::*;
