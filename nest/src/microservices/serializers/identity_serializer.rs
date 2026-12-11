//! Source: nestjs-upstream/packages/microservices/serializers/identity.serializer.ts.

use crate::microservices::serialization::{SerializationOptions, Serializer};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IdentitySerializer;

impl<T> Serializer<T, T> for IdentitySerializer {
    fn serialize(&self, value: T, _options: Option<&SerializationOptions>) -> T {
        value
    }
}
