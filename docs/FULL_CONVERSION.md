# Full Conversion Tracking

The current Rust crate contains broad scaffold coverage, but full conversion
means every upstream source file has an equivalent Rust module, behavior, and
test coverage where applicable.

## Definition Of Done

- Every `nestjs-upstream/packages/**` TypeScript source file is listed in a
  package parity manifest.
- Each listed file is marked one of:
  - `done`: behavior ported and covered by Rust tests.
  - `partial`: Rust API exists, but behavior or tests are incomplete.
  - `missing`: no meaningful Rust equivalent yet.
  - `not-applicable`: Node-specific behavior intentionally replaced by a
    documented Rust design.
- `done` must not mean "scaffold exists"; it means usable behavior exists.
- Rust files should preserve upstream naming in snake_case/kebab-case form.
- If a reputable Rust crate replaces a TypeScript dependency, document the crate
  and why it is the right equivalent.

## Package Manifests

- `docs/PARITY_COMMON.md`
- `docs/PARITY_CORE.md`
- `docs/PARITY_MICROSERVICES.md`
- `docs/PARITY_WEBSOCKETS.md`
- `docs/PARITY_PLATFORMS.md`
- `docs/PARITY_TESTING.md`

## Current Reality

The crate is currently a scaffold with selected functional slices. Treat all
package-level scaffold checkmarks in `TASKS.md` as foundation work, not proof of
full upstream parity.

