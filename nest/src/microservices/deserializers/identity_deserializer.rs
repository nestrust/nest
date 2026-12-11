//! Source: nestjs-upstream/packages/microservices/deserializers/identity.deserializer.ts.

use crate::microservices::serialization::{Deserializer, SerializationOptions};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IdentityDeserializer;

impl<T> Deserializer<T, T> for IdentityDeserializer {
    fn deserialize(&self, value: T, _options: Option<&SerializationOptions>) -> T {
        value
    }
}
