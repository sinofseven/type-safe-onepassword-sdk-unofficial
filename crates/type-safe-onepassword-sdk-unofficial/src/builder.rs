use onepassword_sdk_unofficial as upstream;

use crate::{Client, Result};

/// Configures a Desktop App integration before requesting authorization.
pub struct ClientBuilder {
    account: String,
    integration_name: String,
    integration_version: String,
}

impl ClientBuilder {
    pub(crate) fn new(account: String) -> Self {
        Self {
            account,
            integration_name: env!("CARGO_PKG_NAME").to_owned(),
            integration_version: env!("CARGO_PKG_VERSION").to_owned(),
        }
    }

    /// Set the integration name shown to the user during authorization.
    pub fn integration_name(mut self, name: impl Into<String>) -> Self {
        self.integration_name = name.into();
        self
    }

    /// Set the integration version sent to 1Password.
    pub fn integration_version(mut self, version: impl Into<String>) -> Self {
        self.integration_version = version.into();
        self
    }

    /// Connect and request authorization through the Desktop App.
    pub fn build(self) -> Result<Client> {
        let auth = upstream::DesktopAuth::new(self.account)?;
        let inner = upstream::Client::builder(auth)
            .integration_name(self.integration_name)
            .integration_version(self.integration_version)
            .build()?;
        Ok(Client { inner })
    }
}
