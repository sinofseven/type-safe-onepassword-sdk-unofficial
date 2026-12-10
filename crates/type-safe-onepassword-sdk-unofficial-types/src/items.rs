use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

use crate::serde_helpers::{optional_secret, secret};
use crate::{FieldId, FileId, ItemId, SecretString, SectionId, VaultId};

pub use crate::serde_helpers::SecretBytes;

/// Item categories supported by the Go and JavaScript SDKs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ItemCategory {
    /// Website or application login.
    Login,
    /// Secure note.
    SecureNote,
    /// Payment card.
    CreditCard,
    /// Cryptocurrency wallet.
    CryptoWallet,
    /// Personal identity.
    Identity,
    /// Standalone password.
    Password,
    /// Stored document.
    Document,
    /// API credentials.
    ApiCredentials,
    /// Bank account.
    BankAccount,
    /// Database credentials.
    Database,
    /// Driver license.
    DriverLicense,
    /// Email account.
    Email,
    /// Medical record.
    MedicalRecord,
    /// Membership.
    Membership,
    /// Outdoor license.
    OutdoorLicense,
    /// Passport.
    Passport,
    /// Rewards program.
    Rewards,
    /// Router credentials.
    Router,
    /// Server credentials.
    Server,
    /// SSH key.
    SshKey,
    /// Social security number.
    SocialSecurityNumber,
    /// Software license.
    SoftwareLicense,
    /// Person record.
    Person,
    /// Category marked unsupported by the SDK.
    Unsupported,
}

/// The wire type of an item field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ItemFieldType {
    /// Plain text.
    Text,
    /// Concealed text.
    Concealed,
    /// Payment card network.
    CreditCardType,
    /// Payment card number.
    CreditCardNumber,
    /// Telephone number.
    Phone,
    /// Web address.
    Url,
    /// Time-based one-time password.
    Totp,
    /// Email address.
    Email,
    /// Reference to another item.
    Reference,
    /// SSH key.
    SshKey,
    /// Selection from a menu.
    Menu,
    /// Month and year.
    MonthYear,
    /// Postal address.
    Address,
    /// Calendar date.
    Date,
    /// Field type marked unsupported by the SDK.
    Unsupported,
}

/// Auto-fill behavior for a website.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AutofillBehavior {
    /// Allow subdomains of the website.
    AnywhereOnWebsite,
    /// Require the exact host and port.
    ExactDomain,
    /// Disable autofill for this website.
    Never,
}

/// The item's active or archived state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemState {
    /// The item is active.
    Active,
    /// The item is archived.
    Archived,
}

/// Additional data for an OTP field.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OtpFieldDetails {
    /// A computed one-time code.
    #[serde(
        default,
        with = "optional_secret",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<SecretString>,
    /// A computation error reported by the SDK.
    #[serde(
        default,
        with = "optional_secret",
        skip_serializing_if = "Option::is_none"
    )]
    pub error_message: Option<SecretString>,
}

/// Attributes computed from an SSH key.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SshKeyAttributes {
    /// The public key.
    pub public_key: String,
    /// The public key's fingerprint.
    pub fingerprint: String,
    /// The key algorithm and optional bit length.
    pub key_type: String,
}

/// Structured address data.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddressFieldDetails {
    /// Street address.
    pub street: String,
    /// City.
    pub city: String,
    /// Country.
    pub country: String,
    /// Postal code.
    pub zip: String,
    /// State or region.
    pub state: String,
}

/// Field-type-specific information, tagged by its wire type.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
#[non_exhaustive]
pub enum ItemFieldDetails {
    /// Computed one-time password information.
    Otp {
        /// OTP computation result.
        content: OtpFieldDetails,
    },
    /// SSH key attributes, which may be absent.
    SshKey {
        /// Computed public-key attributes.
        #[serde(skip_serializing_if = "Option::is_none")]
        content: Option<SshKeyAttributes>,
    },
    /// Address components, which may be absent.
    Address {
        /// Structured address.
        #[serde(skip_serializing_if = "Option::is_none")]
        content: Option<AddressFieldDetails>,
    },
}

/// A new or decrypted item field.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ItemField {
    /// Field identifier.
    pub id: FieldId,
    /// Display name.
    pub title: String,
    /// Section containing the field, when applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section_id: Option<SectionId>,
    /// The value's field type.
    pub field_type: ItemFieldType,
    /// The field's secret text.
    #[serde(with = "secret")]
    pub value: SecretString,
    /// Computed or structured field attributes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<ItemFieldDetails>,
}

impl ItemField {
    /// Create a field without a section or computed attributes.
    pub fn new(
        id: FieldId,
        title: impl Into<String>,
        field_type: ItemFieldType,
        value: SecretString,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            section_id: None,
            field_type,
            value,
            details: None,
        }
    }
}

/// A named group of fields within an item.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemSection {
    /// Section identifier.
    pub id: SectionId,
    /// Display name.
    pub title: String,
}

/// A site used for autofill.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Website {
    /// Site URL.
    pub url: String,
    /// Display label.
    pub label: String,
    /// Controls where the item is offered for autofill.
    pub autofill_behavior: AutofillBehavior,
}

/// Metadata for an existing file or document.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileAttributes {
    /// File name.
    pub name: String,
    /// Server-side identifier for the file.
    pub id: FileId,
    /// File size in bytes.
    pub size: u32,
}

/// An existing item attachment.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ItemFile {
    /// File metadata.
    pub attributes: FileAttributes,
    /// Section where the file is stored.
    pub section_id: SectionId,
    /// Field where the file is stored.
    pub field_id: FieldId,
}

/// An attachment to upload when creating an item.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FileCreateParams {
    /// File name.
    pub name: String,
    /// File bytes.
    pub content: SecretBytes,
    /// Destination section.
    pub section_id: SectionId,
    /// Destination field.
    pub field_id: FieldId,
}

/// A document to upload when creating a Document item.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentCreateParams {
    /// File name.
    pub name: String,
    /// Document bytes.
    pub content: SecretBytes,
}

/// A decrypted item. Serialize the entire item for a replacement operation.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Item {
    /// Item identifier.
    pub id: ItemId,
    /// Display name.
    pub title: String,
    /// Item category.
    pub category: ItemCategory,
    /// Containing vault.
    pub vault_id: VaultId,
    /// Decrypted fields.
    pub fields: Vec<ItemField>,
    /// Sections grouping fields.
    pub sections: Vec<ItemSection>,
    /// Secure notes.
    #[serde(with = "secret")]
    pub notes: SecretString,
    /// Tags.
    pub tags: Vec<String>,
    /// Websites used for autofill.
    pub websites: Vec<Website>,
    /// Item version used for optimistic concurrency.
    pub version: u32,
    /// Attachment metadata.
    pub files: Vec<ItemFile>,
    /// Document metadata for a Document item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<FileAttributes>,
    /// Creation timestamp.
    pub created_at: DateTime<FixedOffset>,
    /// Last update timestamp.
    pub updated_at: DateTime<FixedOffset>,
}

/// A decrypted overview returned by item listing.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemOverview {
    /// Item identifier.
    pub id: ItemId,
    /// Display name.
    pub title: String,
    /// Item category.
    pub category: ItemCategory,
    /// Containing vault.
    pub vault_id: VaultId,
    /// Websites used for autofill.
    pub websites: Vec<Website>,
    /// Tags.
    pub tags: Vec<String>,
    /// Creation timestamp.
    pub created_at: DateTime<FixedOffset>,
    /// Last update timestamp.
    pub updated_at: DateTime<FixedOffset>,
    /// Current item state.
    pub state: ItemState,
}

/// Parameters for creating an item.
///
/// Empty optional collections are omitted, matching the official Go serializer.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ItemCreateParams {
    /// Category of the new item.
    pub category: ItemCategory,
    /// Destination vault.
    pub vault_id: VaultId,
    /// Display name.
    pub title: String,
    /// Initial fields.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<ItemField>,
    /// Initial sections.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<ItemSection>,
    /// Initial notes.
    #[serde(
        default,
        with = "optional_secret",
        skip_serializing_if = "Option::is_none"
    )]
    pub notes: Option<SecretString>,
    /// Initial tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Initial autofill websites.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub websites: Vec<Website>,
    /// Attachments to upload.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<FileCreateParams>,
    /// Document to upload for a Document item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<DocumentCreateParams>,
}

impl ItemCreateParams {
    /// Create a request with only the required fields.
    pub fn new(vault_id: VaultId, category: ItemCategory, title: impl Into<String>) -> Self {
        Self {
            category,
            vault_id,
            title: title.into(),
            fields: Vec::new(),
            sections: Vec::new(),
            notes: None,
            tags: Vec::new(),
            websites: Vec::new(),
            files: Vec::new(),
            document: None,
        }
    }
}

macro_rules! redact_debug {
    ($($ty:ident),+ $(,)?) => {
        $(
            impl std::fmt::Debug for $ty {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    f.write_str(concat!(stringify!($ty), "([REDACTED])"))
                }
            }
        )+
    };
}

redact_debug!(
    SshKeyAttributes,
    AddressFieldDetails,
    ItemField,
    ItemSection,
    Website,
    FileAttributes,
    ItemFile,
    FileCreateParams,
    DocumentCreateParams,
    Item,
    ItemOverview,
    ItemCreateParams,
);
