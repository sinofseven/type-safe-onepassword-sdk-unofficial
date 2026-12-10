use crate::{
    Error, Item, ItemCreateParams, ItemId, ItemOverview, ItemsDeleteAllResponse,
    ItemsGetAllResponse, ItemsUpdateAllResponse, Result, VaultId,
    backend::{decode, encode},
};

/// Read and write items through an authenticated Desktop App session.
pub struct Items<'a> {
    pub(crate) inner: onepassword_sdk_unofficial::Items<'a>,
}

impl Items<'_> {
    /// List active items in one vault.
    pub fn list(&mut self, vault: &VaultId) -> Result<Vec<ItemOverview>> {
        self.inner
            .list(vault.as_str())?
            .into_iter()
            .map(decode)
            .collect()
    }

    /// Read a decrypted item in a vault.
    ///
    /// ```compile_fail
    /// use type_safe_onepassword_sdk_unofficial::{Client, ItemId, VaultId};
    /// fn swapped(client: &mut Client, vault: &VaultId, item: &ItemId) {
    ///     client.items().get(item, vault).unwrap();
    /// }
    /// ```
    pub fn get(&mut self, vault: &VaultId, item: &ItemId) -> Result<Item> {
        decode(self.inner.get(vault.as_str(), item.as_str())?)
    }

    /// Read up to 100 items from one vault and retain individual results.
    pub fn get_all(&mut self, vault: &VaultId, items: &[ItemId]) -> Result<ItemsGetAllResponse> {
        decode(self.inner.get_all(vault.as_str(), items)?)
    }

    /// Create an item and return the saved version.
    pub fn create(&mut self, params: &ItemCreateParams) -> Result<Item> {
        decode(self.inner.create(encode(params)?)?)
    }

    /// Create up to 100 items in one vault and retain individual results.
    pub fn create_all(
        &mut self,
        vault: &VaultId,
        params: &[ItemCreateParams],
    ) -> Result<ItemsUpdateAllResponse> {
        if !(1..=100).contains(&params.len()) {
            return Err(Error::InvalidArgument);
        }
        if params.iter().any(|item| item.vault_id != *vault) {
            return Err(Error::BatchVaultMismatch);
        }
        let params = params.iter().map(encode).collect::<Result<Vec<_>>>()?;
        decode(self.inner.create_all(vault.as_str(), params)?)
    }

    /// Replace an existing item using the item's current version.
    pub fn put(&mut self, item: &Item) -> Result<Item> {
        decode(self.inner.put(encode(item)?)?)
    }

    /// Permanently delete one item.
    pub fn delete(&mut self, vault: &VaultId, item: &ItemId) -> Result<()> {
        Ok(self.inner.delete(vault.as_str(), item.as_str())?)
    }

    /// Permanently delete up to 100 items and retain results by item ID.
    pub fn delete_all(
        &mut self,
        vault: &VaultId,
        items: &[ItemId],
    ) -> Result<ItemsDeleteAllResponse> {
        decode(self.inner.delete_all(vault.as_str(), items)?)
    }

    /// Move one item to the archive.
    pub fn archive(&mut self, vault: &VaultId, item: &ItemId) -> Result<()> {
        Ok(self.inner.archive(vault.as_str(), item.as_str())?)
    }
}
