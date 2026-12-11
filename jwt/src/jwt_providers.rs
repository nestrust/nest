//! Port map for upstream `lib/jwt.providers.ts`.

use crate::interfaces::JwtModuleOptions;
use crate::jwt_constants::JWT_MODULE_OPTIONS;
use crate::jwt_module::Provider;

pub fn createJwtProvider(options: JwtModuleOptions) -> Vec<Provider> {
    vec![Provider::value(JWT_MODULE_OPTIONS, options)]
}
