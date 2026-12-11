//! Port path for upstream `packages/common/interfaces/hooks/before-application-shutdown.interface`.

use crate::common::enums::ShutdownSignal;

pub trait BeforeApplicationShutdown {
    fn before_application_shutdown(&mut self, _signal: Option<ShutdownSignal>) {}
}
