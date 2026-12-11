//! Source: nestjs-upstream/packages/core/hooks/before-app-shutdown.hook.ts.

pub trait BeforeApplicationShutdown {
    fn before_application_shutdown(&mut self) {}
}
