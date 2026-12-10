use thiserror::Error;

/// Result of a Desktop App SDK operation.
pub type Result<T> = std::result::Result<T, Error>;

/// A sanitized SDK error. Diagnostic text and payloads from dependencies are discarded.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The platform lacks a supported Desktop App transport.
    #[error("unsupported platform for 1Password Desktop App integration")]
    UnsupportedPlatform,
    /// The account, client metadata or operation input failed validation.
    #[error("invalid 1Password SDK argument")]
    InvalidArgument,
    /// A create request targeted a different vault from its enclosing batch.
    #[error("all create requests must target the batch vault")]
    BatchVaultMismatch,
    /// The Desktop App or its IPC library could not be reached.
    #[error("1Password Desktop App SDK is unavailable")]
    Unavailable,
    /// The Desktop App denied authorization.
    #[error("1Password Desktop App authorization denied")]
    AuthorizationDenied,
    /// The Desktop App session expired.
    #[error("1Password Desktop App session expired")]
    DesktopSessionExpired,
    /// At least one requested secret could not be resolved.
    #[error("1Password could not resolve one or more secret references")]
    SecretResolutionFailed,
    /// The low-level SDK reported a protocol error.
    #[error("1Password Desktop App SDK protocol error")]
    Protocol,
    /// A typed request could not be converted to the low-level SDK format.
    #[error("could not encode the typed 1Password request")]
    Encode,
    /// The response did not match the expected typed model.
    #[error("could not decode the typed 1Password response")]
    Decode,
}
