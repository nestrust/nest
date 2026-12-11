# nest Agent Rules

## Scope

- Applies to the Rust crate in this `nest/` directory.
- Upstream TypeScript source lives in `../nestjs-upstream`; treat it as read-only reference unless a task explicitly says otherwise.
- Root `../TASKS.md` tracks conversion progress. Update it only when you own checklist coordination for the current task.

## Conversion Goal

- Convert the behavior of `nestjs/nest` into a Rust crate named `nest` under the `nestrs` organization.
- Prefer behavior compatibility with upstream over inventing new framework semantics.
- Preserve upstream concept names, public API intent, lifecycle ordering, diagnostics, and tests where practical.
- When Rust cannot directly reproduce a TypeScript decorator/reflection behavior, document the compatibility decision near the API or in `../docs/`.

## Layout Rules

- Keep Rust code under `nest/`; do not place `Cargo.toml` or `src/` at the organization root.
- Keep modules aligned with upstream packages:
  - `src/common` maps to `../nestjs-upstream/packages/common`.
  - `src/core` maps to `../nestjs-upstream/packages/core`.
  - Future adapter modules/crates map to `platform-*`, `websockets`, `microservices`, and `testing`.
- Use `mod.rs` for upstream `index.ts`.
- Preserve upstream suffixes where useful for traceability:
  - `.decorator.ts` -> `_decorator.rs`
  - `.interface.ts` -> `_interface.rs`
  - `.exception.ts` -> `_exception.rs`
  - `.pipe.ts` -> `_pipe.rs`
  - `.util.ts` -> `_util.rs`
  - `.service.ts` -> `_service.rs`
  - `.enum.ts` -> `_enum.rs`

## Rust Architecture Rules

- `tokio` is the required async runtime once async dependencies are introduced.
- The default HTTP stack decision is `axum` + `tower` + `hyper`, behind a Nest-style `HttpAdapter` abstraction.
- Replace TypeScript decorators and `reflect-metadata` with proc-macro-generated metadata plus explicit builder fallback APIs.
- Keep `nest::core` independent from concrete HTTP server crates.
- Use typed metadata and tokens instead of stringly reflection where possible.

## Dependency Rules

- Prefer reputable Rust crates that correspond to upstream TypeScript dependencies or platform capabilities.
- Use mature ecosystem crates for core infrastructure when they fit the Nest mental model, for example `tokio`, `axum`, `tower`, `hyper`, `serde`, `thiserror`, `tracing`, and established transport clients.
- If there is no good Rust equivalent, port only the needed behavior from the TypeScript package into Rust and document the compatibility decision.
- Do not vendor or copy broad TypeScript packages wholesale; keep self-coded replacements narrow, tested, and traceable to upstream paths.
- Add a dependency only when it reduces real implementation risk or avoids rebuilding mature infrastructure.

## Rust Code Style

- Run `cargo fmt` after edits.
- Keep `cargo check` green.
- Run `cargo clippy --all-targets -- -D warnings` for code changes.
- Use `snake_case` for modules, functions, and variables.
- Use `PascalCase` for types, traits, and enum variants.
- Use `SCREAMING_SNAKE_CASE` only for true constants.
- Add concise comments only for non-obvious compatibility choices.

## Testing Rules

- Port upstream unit tests into focused Rust tests when behavior is local and deterministic.
- Tests should verify compatibility-facing behavior: metadata shape, tokens, lifecycle ordering, route mapping, exceptions, and diagnostics.
- If a test cannot run locally because of missing platform tooling, document the blocker in final status.

## Multi-Agent Coordination

- Agents are not alone in this codebase. Do not revert edits made by others.
- Each agent must keep to its assigned write scope.
- If another agent changed a shared file, adapt to it instead of overwriting it.
- Shared files such as `Cargo.toml`, `src/lib.rs`, and `../TASKS.md` should be edited carefully and minimally.
- Prefer adding module-local files over large edits to shared files.
- In final status, list changed files and remaining TODOs.
