//! Source: nestjs-upstream/packages/core/hooks/on-app-shutdown.hook.ts.

pub trait OnApplicationShutdown {
    fn on_application_shutdown(&mut self) {}
}
