//! Port path for upstream `packages/common/interfaces/nest-microservice.interface`.

use super::nest_application_context_interface::NestApplicationContext;

pub trait NestMicroservice: NestApplicationContext {
    fn listen(&self) {}
}
