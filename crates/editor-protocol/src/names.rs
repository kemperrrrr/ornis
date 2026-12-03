//! `Box<str>` wire names: component registry keys and command/event tags.

/// Wire-level component name: the registry key of a `set_component` payload.
///
/// Owned (`Box<str>`) mirror of `ornis_core::ComponentName` without pulling
/// the whole ECS into this crate; lookups accept `&str`, so existing
/// `type_name: "Health".into()` call sites keep compiling.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ComponentName(Box<str>);

/// Arbitrary command/event tag for forward-compat `Custom` payloads
/// (`"ping"`, `"scene_saved"`, …).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CommandName(Box<str>);

/// Shared implementation of the `Box<str>` wire names above.
macro_rules! impl_wire_name {
    ($ty:ident) => {
        impl $ty {
            /// Wraps a `'static` wire name without extra bookkeeping.
            pub fn from_static(name: &'static str) -> Self {
                Self(name.into())
            }

            /// Wire name as a string slice.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::borrow::Borrow<str> for $ty {
            fn borrow(&self) -> &str {
                self.as_str()
            }
        }

        impl AsRef<str> for $ty {
            fn as_ref(&self) -> &str {
                self.as_str()
            }
        }

        impl std::fmt::Display for $ty {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl From<&str> for $ty {
            fn from(name: &str) -> Self {
                Self(name.into())
            }
        }

        impl From<String> for $ty {
            fn from(name: String) -> Self {
                Self(name.into_boxed_str())
            }
        }

        impl From<&String> for $ty {
            fn from(name: &String) -> Self {
                Self(name.as_str().into())
            }
        }

        impl PartialEq<&str> for $ty {
            /// Compares against a plain tag (wire shorthand in handlers).
            fn eq(&self, other: &&str) -> bool {
                self.as_str() == *other
            }
        }

        impl serde::Serialize for $ty {
            /// Encodes as the plain wire string.
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> serde::Deserialize<'de> for $ty {
            /// Decodes from the plain wire string.
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                String::deserialize(deserializer).map(Self::from)
            }
        }
    };
}

impl_wire_name!(ComponentName);
impl_wire_name!(CommandName);
