# Migration Guide: NestJS To Nestrs

This is a skeleton for moving NestJS concepts into the Rust port. The current
crate is still scaffold-level, so use this guide to plan code shape rather than
to perform a full application migration.

## 1. Inventory The Application

- List NestJS packages in use: `@nestjs/common`, `@nestjs/core`, platform
  adapter, `@nestjs/cqrs`, microservices, websockets, testing, and integrations.
- Identify decorators used on modules, controllers, providers, routes,
  parameters, guards, pipes, interceptors, and filters.
- Note places that rely on reflected constructor types, custom decorators, or
  dynamic modules.

## 2. Map Packages

| NestJS package | Nestrs target |
| --- | --- |
| `@nestjs/common` | `nest::common` |
| `@nestjs/core` | `nest::core` |
| `@nestjs/cqrs` | `cqrs` |
| `@nestjs/cli` | `nestrs-cli` |
| `@nestjs/platform-express` / `@nestjs/platform-fastify` | future HTTP adapter crates or feature-gated modules |

See `API_MAP.md` for source path mapping from upstream TypeScript files to Rust
modules.

## 3. Rewrite Metadata

Replace TypeScript decorators with the Rust target macro shape when available:

```rust
#[module(controllers = [CatsController], providers = [CatsService])]
pub struct CatsModule;

#[controller("/cats")]
pub struct CatsController;

#[routes]
impl CatsController {
    #[get("")]
    async fn find_all(&self) -> Vec<CatDto> {
        todo!()
    }
}
```

Where macros cannot express a pattern cleanly, use explicit builders once the
runtime registry API exists.

## 4. Port Providers Deliberately

- Convert classes to Rust structs.
- Convert constructor injection to explicit fields or factories.
- Use provider tokens for interfaces, trait objects, value providers, and
  factory providers.
- Review request and transient scopes because Rust ownership and async lifetimes
  make scope boundaries more explicit than in Node.js.

## 5. Port HTTP Last

The selected HTTP direction is `axum`/`tower`/`hyper` behind a Nest-style
`HttpAdapter`. Keep application code focused on controllers and framework
contracts until adapter behavior is implemented and tested.

## Current Gaps

- DI container and module scanner are not implemented.
- Runtime route execution and HTTP adapter behavior are not implemented.
- Dynamic modules, testing helpers, websockets, and microservices are planned
  but not stable.
- Custom decorator behavior needs a typed metadata replacement.

