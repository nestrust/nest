use crate::terminus_options_interface::TerminusModuleOptions;
use crate::utils::sleep;

#[derive(Clone, Default)]
pub struct GracefulShutdownService {
    pub options: TerminusModuleOptions,
}

impl GracefulShutdownService {
    pub fn new(options: TerminusModuleOptions) -> Self {
        Self { options }
    }

    pub async fn beforeApplicationShutdown(&self, signal: Option<&str>) {
        if signal == Some("SIGTERM") {
            if let Some(ms) = self.options.gracefulShutdownTimeoutMs {
                sleep(ms).await;
            }
        }
    }
}
