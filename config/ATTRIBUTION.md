# Attribution

This crate is a Rust port of selected public behavior and naming from
`@nestjs/config` 4.0.4.

Baseline used for porting:

- Package: `@nestjs/config` 4.0.4
- Upstream source tree in this workspace: `nestjs-config-upstream/`
- Baseline commit: `0a87de1834f2ebd68b9a3ebaa73524e369a233a9`

`@nestjs/config` is part of the NestJS ecosystem and is distributed under the
MIT license. This crate's `Cargo.toml` also declares `license = "MIT"`.

The Rust implementation is not a verbatim copy of the upstream TypeScript
package. It adapts concepts such as dynamic module metadata, config factories,
dotenv loading, variable expansion, validation hooks, and service lookup into
Rust types and `serde_json::Value`-based runtime behavior.

The crate is currently maintained as the `config/` member of this repository's
Cargo workspace. Optional `nest-bridge` integration converts config metadata to
the sibling `nest::core` metadata model; runtime dependency injection remains
outside this crate.

This documentation does not claim release readiness or full compatibility with
upstream `@nestjs/config`. See `README.md`, `PORT_MAP.md`, `MIGRATION.md`, and
`RELEASE.md` for the current implemented surface, known gaps, layout decision,
package contents, blockers, and release policy.
