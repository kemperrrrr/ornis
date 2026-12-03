//! Transparent `u64` transport ids: request correlation and event cursors.

/// Transport request id: correlates an HTTP `/api/command` acknowledgement
/// with the engine's `CommandCompleted` event.
///
/// Transparent over `u64`: serializes as a plain JSON number, so ack and
/// event payloads are byte-identical to the former bare-`u64` form.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RequestId(u64);

/// Transport event sequence: the replay cursor of `/api/events`.
/// Transparent over `u64` (plain JSON number, as before).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventSeq(u64);

/// Shared implementation of the transparent `u64` transport ids above.
macro_rules! impl_transport_id {
    ($ty:ident) => {
        impl $ty {
            /// Wraps a raw id.
            pub fn new(id: u64) -> Self {
                Self(id)
            }

            /// Returns the raw id.
            pub fn get(self) -> u64 {
                self.0
            }

            /// Returns the next id, saturating instead of wrapping and
            /// skipping the reserved `0` (client cursors start there).
            #[must_use]
            pub fn next(self) -> Self {
                Self(self.0.saturating_add(1).max(1))
            }
        }

        impl From<u64> for $ty {
            /// Wraps a raw id.
            fn from(id: u64) -> Self {
                Self(id)
            }
        }

        impl From<$ty> for u64 {
            /// Unwraps back to the raw id.
            fn from(id: $ty) -> Self {
                id.0
            }
        }

        impl PartialEq<u64> for $ty {
            /// Compares against a raw id (ack/event shorthand in tests).
            fn eq(&self, other: &u64) -> bool {
                self.0 == *other
            }
        }

        impl PartialEq<$ty> for u64 {
            /// Compares a raw id against a typed id.
            fn eq(&self, other: &$ty) -> bool {
                *self == other.0
            }
        }

        impl std::fmt::Display for $ty {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl serde::Serialize for $ty {
            /// Encodes as the plain underlying number.
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_u64(self.0)
            }
        }

        impl<'de> serde::Deserialize<'de> for $ty {
            /// Decodes from the plain underlying number.
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                u64::deserialize(deserializer).map(Self)
            }
        }
    };
}

impl_transport_id!(RequestId);
impl_transport_id!(EventSeq);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transport_ids_serialize_as_plain_numbers() {
        assert_eq!(serde_json::to_string(&RequestId::new(99)).unwrap(), "99");
        assert_eq!(serde_json::to_string(&EventSeq::new(12)).unwrap(), "12");
        assert_eq!(RequestId::new(41).next(), RequestId::new(42));
        assert_eq!(EventSeq::new(0).next(), EventSeq::new(1));
    }
}
