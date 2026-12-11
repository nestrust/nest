//! Source: nestjs-upstream/packages/websockets/factories/server-and-event-streams-factory.ts.

use crate::websockets::interfaces::server_and_event_streams_host_interface::{
    ReplaySubject, ServerAndEventStreamsHost, Subject,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ServerAndEventStreamsFactory;

impl ServerAndEventStreamsFactory {
    pub fn create<TServer: Clone>(server: TServer) -> ServerAndEventStreamsHost<TServer> {
        let mut init = ReplaySubject::new();
        init.next(server.clone());

        ServerAndEventStreamsHost {
            init,
            connection: Subject::new(),
            disconnect: Subject::new(),
            server,
        }
    }
}
