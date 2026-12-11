//! Port path for upstream `packages/common/interfaces/nest-application-context.interface`.

use crate::core::metadata::InjectionToken;

pub trait NestApplicationContext {
    type Output;

    fn get(&self, token: InjectionToken, options: Option<GetOrResolveOptions>) -> Self::Output;

    fn resolve(&self, token: InjectionToken, options: Option<GetOrResolveOptions>) -> Self::Output {
        self.get(token, options)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetOrResolveOptions {
    pub strict: bool,
    pub each: bool,
}
