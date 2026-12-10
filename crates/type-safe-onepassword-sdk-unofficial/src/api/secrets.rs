use crate::{Result, SecretReference, SecretString};

/// Resolve validated secret references through the authorized account.
pub struct Secrets<'a> {
    pub(crate) inner: onepassword_sdk_unofficial::Secrets<'a>,
}

impl Secrets<'_> {
    /// Resolve a reference into protected plaintext.
    pub fn resolve(&mut self, reference: &SecretReference) -> Result<SecretString> {
        Ok(self
            .inner
            .resolve(reference.as_str())
            .map(SecretString::new)?)
    }

    /// Resolve 1 to 100 references, preserving input order and duplicates.
    ///
    /// The underlying SDK returns a batch-level error if any reference fails.
    pub fn resolve_all(&mut self, references: &[SecretReference]) -> Result<Vec<SecretString>> {
        Ok(self
            .inner
            .resolve_all(references)?
            .into_iter()
            .map(SecretString::new)
            .collect())
    }
}
