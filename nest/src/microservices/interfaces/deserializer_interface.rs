//! Source: nestjs-upstream/packages/microservices/interfaces/deserializer.interface.ts.

pub trait Deserializer<TInput, TOutput = TInput>:
    crate::microservices::serialization::Deserializer<TInput, TOutput>
{
}

impl<T, TInput, TOutput> Deserializer<TInput, TOutput> for T where
    T: crate::microservices::serialization::Deserializer<TInput, TOutput>
{
}

pub type DeserializerRecord<D> = crate::microservices::serialization::DeserializerRecord<D>;
