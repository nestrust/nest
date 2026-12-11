# Dependency Mapping

| Upstream dependency | Rust replacement | Notes |
| --- | --- | --- |
| `passport` | internal `src/passport` shim | Rust crates found are not 1:1 Passport.js replacements. |
| `@nestjs/common` / `@nestjs/core` | local Rust module/provider/context structs | Mirrors the minimal Nest surface used by this package. |
| `passport-jwt`, `passport-local`, `passport-cookie` tests | internal `Strategy` trait test fixtures | Strategy-specific crates are outside `@nestjs/passport` core. |
| TypeScript `any` | `serde_json::Value` | Used for request/user/info/status payloads. |
