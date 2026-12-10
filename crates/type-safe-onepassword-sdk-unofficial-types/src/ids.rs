use serde::{Deserialize, Serialize};

macro_rules! id {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            /// Wrap an ID obtained from 1Password or supplied by the caller.
            pub fn new(id: impl Into<String>) -> Self {
                Self(id.into())
            }

            /// Borrow the ID as wire text.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                self.as_str()
            }
        }
    };
}

id!(VaultId, "An opaque vault identifier.");
id!(ItemId, "An opaque item identifier.");
id!(FieldId, "An opaque item field identifier.");
id!(SectionId, "An opaque item section identifier.");
id!(FileId, "An opaque file identifier.");
