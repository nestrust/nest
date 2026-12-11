//! Port path for upstream `packages/common/interfaces/hooks/on-application-bootstrap.interface`.

pub trait OnApplicationBootstrap {
    fn on_application_bootstrap(&mut self) {}
}
