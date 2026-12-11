# nest

`nest` is the Rust framework crate for the Nestrs port of NestJS.

Current status: scaffold. The crate mirrors the upstream `@nestjs/common` and
`@nestjs/core` package boundaries so implementation work can land in small,
traceable slices.

## Scope

- `nest::common`: public framework contracts, metadata models, exceptions,
  pipes, guards, interceptors, filters, and decorator equivalents.
- `nest::core`: dependency injection, module graph, lifecycle hooks,
  discovery, routing orchestration, and runtime execution pipeline.

The upstream reference is `nestjs-upstream/` at the baseline documented in
`../docs/API_MAP.md`.

## Design Direction

- Async runtime: `tokio`.
- HTTP stack: `axum`, `tower`, and `hyper` behind a Nest-style `HttpAdapter`
  abstraction.
- Metadata: Rust proc macros where possible, with explicit builders as a
  fallback for cases that TypeScript solves with decorators and
  `reflect-metadata`.

## Minimal Shape

```rust
#[module(
    controllers = [CatsController],
    providers = [CatsService],
    exports = [CatsService]
)]
pub struct AppModule;

#[controller("/cats")]
pub struct CatsController {
    service: Inject<CatsService>,
}

#[routes]
impl CatsController {
    #[get("")]
    async fn find_all(&self) -> Vec<CatDto> {
        self.service.find_all().await
    }
}
```

The macro API above is the target shape, not a completed implementation.

## Related Docs

- `../docs/ARCHITECTURE.md`
- `../docs/API_MAP.md`
- `../docs/DECORATORS_AND_REFLECTION.md`
- `../docs/COMPATIBILITY.md`
- `../docs/MIGRATION.md`
