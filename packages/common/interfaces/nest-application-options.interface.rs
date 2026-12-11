use super::{CookiesOptions, NestApplicationContextOptions};
#[derive(Clone, Default)]
pub struct NestApplicationOptions {
    pub context: NestApplicationContextOptions,
    pub cookies: Option<CookiesOptions>,
}
