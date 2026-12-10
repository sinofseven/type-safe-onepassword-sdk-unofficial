use crate::{ClientBuilder, Items, Secrets, Vaults};

/// An authenticated, synchronous Desktop App session.
///
/// Reuse a client for multiple calls. The low-level SDK refreshes expired sessions
/// and releases the session when this client is dropped.
pub struct Client {
    pub(crate) inner: onepassword_sdk_unofficial::Client,
}

impl Client {
    /// Begin configuring a connection to a signed-in Desktop App account.
    ///
    /// Supply the account identifier recognized by the Desktop App.
    pub fn builder(account: impl Into<String>) -> ClientBuilder {
        ClientBuilder::new(account.into())
    }

    /// Borrow the session to resolve secret references.
    pub fn secrets(&mut self) -> Secrets<'_> {
        Secrets {
            inner: self.inner.secrets(),
        }
    }

    /// Borrow the session to read or write items.
    pub fn items(&mut self) -> Items<'_> {
        Items {
            inner: self.inner.items(),
        }
    }

    /// Borrow the session to list vaults.
    pub fn vaults(&mut self) -> Vaults<'_> {
        Vaults {
            inner: self.inner.vaults(),
        }
    }
}
