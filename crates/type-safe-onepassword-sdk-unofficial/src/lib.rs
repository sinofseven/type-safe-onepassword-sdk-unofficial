//! A third-party, type-safe wrapper around `onepassword-sdk-unofficial` for Desktop App authentication.
//!
//! The low-level SDK owns the client session and implements IPC and FFI.
//! Keep one [Client] alive to reuse its authenticated session.
//!
//! ```no_run
//! use type_safe_onepassword_sdk_unofficial::{Client, SecretReference};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let mut client = Client::builder("my.1password.com")
//!     .integration_name("example")
//!     .build()?;
//! let reference: SecretReference = "op://Private/example/password".parse()?;
//! let secret = client.secrets().resolve(&reference)?;
//! let _ = secret;
//! # Ok(())
//! # }
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod api;
mod backend;
mod builder;
mod client;
mod error;

pub use api::{Items, Secrets, Vaults};
pub use builder::ClientBuilder;
pub use client::Client;
pub use error::{Error, Result};
pub use type_safe_onepassword_sdk_unofficial_types::*;
