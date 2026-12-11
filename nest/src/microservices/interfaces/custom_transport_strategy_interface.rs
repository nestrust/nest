//! Port of upstream `interfaces/custom-transport-strategy.interface.ts`.

pub trait CustomTransportStrategy: crate::microservices::server::Server {}

impl<T> CustomTransportStrategy for T where T: crate::microservices::server::Server {}
