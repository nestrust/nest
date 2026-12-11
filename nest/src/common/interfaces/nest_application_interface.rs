//! Port path for upstream `packages/common/interfaces/nest-application.interface`.

use super::nest_application_context_interface::NestApplicationContext;

pub trait NestApplication<TServer = ()>: NestApplicationContext {
    fn listen(&self, _port: u16) {}
    fn get_http_server(&self) -> Option<&TServer> {
        None
    }
}
