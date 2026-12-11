//! Source: nestjs-upstream/packages/microservices/interfaces/serializer.interface.ts.

pub trait Serializer<TInput, TOutput = TInput>:
    crate::microservices::serialization::Serializer<TInput, TOutput>
{
}

impl<T, TInput, TOutput> Serializer<TInput, TOutput> for T where
    T: crate::microservices::serialization::Serializer<TInput, TOutput>
{
}

pub type SerializerRecord<S> = crate::microservices::serialization::SerializerRecord<S>;
