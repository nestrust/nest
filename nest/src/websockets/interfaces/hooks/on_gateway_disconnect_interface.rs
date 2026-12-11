//! Source: nestjs-upstream/packages/websockets/interfaces/hooks/on-gateway-disconnect.interface.ts.

pub trait OnGatewayDisconnect<TClient = ()> {
    type Output;

    fn handle_disconnect(&mut self, client: TClient) -> Self::Output;
}
