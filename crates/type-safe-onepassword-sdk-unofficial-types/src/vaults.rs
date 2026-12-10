use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

use crate::VaultId;

/// The kind of vault visible to the authorized account.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum VaultType {
    /// A personal vault.
    Personal,
    /// A vault shared with everyone.
    Everyone,
    /// A transfer vault.
    Transfer,
    /// A vault created by a user.
    UserCreated,
    /// An unsupported vault type.
    #[serde(other)]
    Unsupported,
}

/// A vault overview returned by the Desktop App.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultOverview {
    /// Vault identifier.
    pub id: VaultId,
    /// Display name.
    pub title: String,
    /// Vault description.
    pub description: String,
    /// Vault type.
    pub vault_type: VaultType,
    /// Number of active items.
    pub active_item_count: u32,
    /// Version of the vault contents.
    pub content_version: u32,
    /// Version of the vault attributes.
    pub attribute_version: u32,
    /// Creation timestamp.
    pub created_at: DateTime<FixedOffset>,
    /// Last update timestamp.
    pub updated_at: DateTime<FixedOffset>,
}

impl std::fmt::Debug for VaultOverview {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("VaultOverview([REDACTED])")
    }
}

/// Vault details in the official SDK wire format, including optional access information.
///
/// The Desktop App wrapper currently exposes vault overviews through its list API.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Vault {
    /// Vault identifier.
    pub id: VaultId,
    /// Display name.
    pub title: String,
    /// Vault description.
    pub description: String,
    /// Vault type.
    pub vault_type: VaultType,
    /// Number of active items.
    pub active_item_count: u32,
    /// Version of the vault contents.
    pub content_version: u32,
    /// Version of the vault attributes.
    pub attribute_version: u32,
    /// Access information, when requested and supplied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access: Option<Vec<VaultAccess>>,
}

impl std::fmt::Debug for Vault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Vault([REDACTED])")
    }
}

/// An account entity with a grant on a vault.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum VaultAccessorType {
    /// A user.
    User,
    /// A group.
    Group,
    /// A broker.
    Broker,
}

/// A permission grant for a vault accessor.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultAccess {
    /// Vault receiving the grant.
    pub vault_uuid: VaultId,
    /// Kind of entity receiving the permissions.
    pub accessor_type: VaultAccessorType,
    /// Identifier of the accessor.
    pub accessor_uuid: String,
    /// Permissions as a bitmask.
    pub permissions: u32,
}
