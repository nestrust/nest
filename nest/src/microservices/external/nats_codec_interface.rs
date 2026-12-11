//! Port of upstream `external/nats-codec.interface.ts`.

pub trait NatsCodec<T> {
    fn encode(&self, value: T) -> Vec<u8>;
    fn decode(&self, value: &[u8]) -> T;
}
