//! Source: nestjs-upstream/packages/websockets/interfaces/hooks/on-gateway-connection.interface.ts.

pub trait OnGatewayConnection<TClient = (), TArg = ()> {
    type Output;

    fn handle_connection(&mut self, client: TClient, args: &[TArg]) -> Self::Output;
}
