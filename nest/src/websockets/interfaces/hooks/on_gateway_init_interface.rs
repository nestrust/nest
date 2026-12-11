//! Source: nestjs-upstream/packages/websockets/interfaces/hooks/on-gateway-init.interface.ts.

pub trait OnGatewayInit<T = ()> {
    type Output;

    fn after_init(&mut self, server: T) -> Self::Output;
}
