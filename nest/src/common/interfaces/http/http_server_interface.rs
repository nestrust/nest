//! Port path for upstream `packages/common/interfaces/http/http-server.interface`.

use crate::common::interfaces::NestApplicationOptions;

pub trait HttpServer {
    fn init_http_server(&mut self, _options: NestApplicationOptions) {}
}
