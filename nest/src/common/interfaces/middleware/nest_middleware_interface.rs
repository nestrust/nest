//! Port path for upstream `packages/common/interfaces/middleware/nest-middleware.interface`.

pub trait NestMiddleware {
    fn use_middleware(&self) {}
}
