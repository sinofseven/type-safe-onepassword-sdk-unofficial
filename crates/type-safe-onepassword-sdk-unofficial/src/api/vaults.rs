use crate::{Result, VaultOverview, backend::decode};

/// Read vault metadata through an authenticated Desktop App session.
pub struct Vaults<'a> {
    pub(crate) inner: onepassword_sdk_unofficial::Vaults<'a>,
}

impl Vaults<'_> {
    /// List vaults visible to the authorized account.
    pub fn list(&mut self) -> Result<Vec<VaultOverview>> {
        self.inner.list()?.into_iter().map(decode).collect()
    }
}
