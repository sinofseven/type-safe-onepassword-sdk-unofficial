use onepassword_sdk_unofficial::Error as UpstreamError;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

use crate::{Error, Result};

impl From<UpstreamError> for Error {
    fn from(error: UpstreamError) -> Self {
        match error {
            UpstreamError::UnsupportedPlatform(_) => Self::UnsupportedPlatform,
            UpstreamError::InvalidArgument(_) => Self::InvalidArgument,
            UpstreamError::Unavailable(_) => Self::Unavailable,
            UpstreamError::AuthorizationDenied => Self::AuthorizationDenied,
            UpstreamError::DesktopSessionExpired => Self::DesktopSessionExpired,
            UpstreamError::SecretResolutionFailed => Self::SecretResolutionFailed,
            UpstreamError::Protocol(_) => Self::Protocol,
        }
    }
}

pub(crate) fn encode<T: Serialize>(request: &T) -> Result<Value> {
    serde_json::to_value(request).map_err(|_| Error::Encode)
}

pub(crate) fn decode<T: DeserializeOwned>(response: Value) -> Result<T> {
    serde_json::from_value(response).map_err(|_| Error::Decode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_diagnostics_discard_dependency_text() {
        let from_upstream = Error::from(UpstreamError::Protocol("synthetic sensitive text".into()));
        let from_serde =
            decode::<u32>(Value::String("synthetic sensitive text".into())).unwrap_err();
        for error in [from_upstream, from_serde] {
            assert!(!format!("{error} {error:?}").contains("synthetic sensitive text"));
            assert!(std::error::Error::source(&error).is_none());
        }
        assert_eq!(from_upstream, Error::Protocol);
        assert_eq!(from_serde, Error::Decode);
    }
}
