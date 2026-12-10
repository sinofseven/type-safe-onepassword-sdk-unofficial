use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use zeroize::Zeroizing;

/// Secret text with redacted formatting and zeroization on drop.
pub struct SecretString(Zeroizing<String>);

impl SecretString {
    /// Take ownership of secret text.
    pub fn new(value: impl Into<String>) -> Self {
        Self(Zeroizing::new(value.into()))
    }

    /// Explicitly borrow the plaintext value for use by the caller.
    pub fn expose_secret(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretString([REDACTED])")
    }
}

/// A secret reference with a locally validated scheme and path shape.
///
/// Copy references from 1Password to preserve escaping. Desktop App performs
/// the remaining syntax, lookup and access checks.
#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct SecretReference(String);

impl SecretReference {
    /// Validate an owned or borrowed reference, preserving its wire spelling.
    pub fn new(reference: impl Into<String>) -> Result<Self, InvalidSecretReference> {
        Self::try_from(reference.into())
    }

    /// Borrow the reference for transmission.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for SecretReference {
    type Error = InvalidSecretReference;

    fn try_from(reference: String) -> Result<Self, Self::Error> {
        let body = reference
            .strip_prefix("op://")
            .ok_or(InvalidSecretReference)?;
        let path = body.split_once('?').map_or(body, |(path, _)| path);
        let segments = path.split('/');
        if reference.len() > 4096
            || reference.chars().any(char::is_control)
            || !(3..=4).contains(&segments.clone().count())
            || segments.into_iter().any(str::is_empty)
        {
            return Err(InvalidSecretReference);
        }
        Ok(Self(reference))
    }
}

impl FromStr for SecretReference {
    type Err = InvalidSecretReference;
    fn from_str(reference: &str) -> Result<Self, Self::Err> {
        Self::new(reference)
    }
}

impl AsRef<str> for SecretReference {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Debug for SecretReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretReference([REDACTED])")
    }
}

/// The reference failed local scheme, length or path validation.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("invalid 1Password secret reference")]
pub struct InvalidSecretReference;
