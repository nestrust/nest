//! Source: nestjs-upstream/packages/microservices/interfaces/packet.interface.ts.

pub type PacketId = crate::microservices::packets::PacketId;
pub type ReadPacket<T = String, P = crate::microservices::patterns::MicroservicePattern> =
    crate::microservices::packets::ReadPacket<T, P>;
pub type WritePacket<T = String, E = String> = crate::microservices::packets::WritePacket<T, E>;
pub type OutgoingRequest<T = String> = crate::microservices::packets::OutgoingRequest<T>;
pub type IncomingRequest<T = String> = crate::microservices::packets::IncomingRequest<T>;
pub type OutgoingEvent<T = String> = crate::microservices::packets::OutgoingEvent<T>;
pub type IncomingEvent<T = String> = crate::microservices::packets::IncomingEvent<T>;
pub type IncomingResponse<T = String, E = String> =
    crate::microservices::packets::IncomingResponse<T, E>;
pub type OutgoingResponse<T = String, E = String> =
    crate::microservices::packets::OutgoingResponse<T, E>;
