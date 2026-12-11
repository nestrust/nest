//! Nest microservice port for upstream `nest-microservice.ts`.

use crate::microservices::options::MicroserviceOptions;
use crate::microservices::server::{Server, ServerFactory, ServerInstance, ServerState};

pub struct NestMicroservice {
    server: ServerInstance,
}

impl NestMicroservice {
    pub fn new(options: MicroserviceOptions) -> Self {
        Self {
            server: ServerFactory::create(options),
        }
    }

    pub fn server(&self) -> &ServerInstance {
        &self.server
    }

    pub fn server_mut(&mut self) -> &mut ServerInstance {
        &mut self.server
    }

    pub fn listen(&mut self) -> Result<(), String> {
        self.server.listen()
    }

    pub fn close(&mut self) -> Result<(), String> {
        self.server.close()
    }

    pub fn state(&self) -> ServerState {
        self.server.state()
    }
}
