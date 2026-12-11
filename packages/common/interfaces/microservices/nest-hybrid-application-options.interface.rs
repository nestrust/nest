#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NestHybridApplicationOptions {
    pub inheritAppConfig: bool,
    pub deferInitialization: bool,
}
