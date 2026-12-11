# schematics Agent Rules

## Scope

- Applies to all Rust code and documentation in this crate.
- Upstream TypeScript source lives in `../schematics-upstream`; treat it as read-only reference unless a task explicitly says otherwise.
- Track conversion progress in `TASKS.md` whenever a task is completed or newly discovered.

## Conversion Goal

- Convert the behavior of `@nestjs/schematics` into a Rust crate named `schematics`.
- Preserve upstream schematic names, aliases, option names, defaults, folder names, template file names, and generated output where practical.
- Rust modules may use snake_case, but names should remain mechanically traceable to upstream TypeScript files and functions.

## Rust Architecture Rules

- Keep modules aligned with upstream domains:
  - `collection` maps to `src/collection.json`.
  - `template` maps to Angular schematic template rendering.
  - `tree` maps to `@angular-devkit/schematics Tree`.
  - `jsonc` maps to `comment-json` and `jsonc-parser` usage.
  - `factories` maps to `src/lib/*/*.factory.ts`.
  - module mutation utilities map to `src/utils/module*.ts` and `metadata.manager.ts`.
- Prefer typed APIs around schematic options instead of passing raw strings after parsing.
- Use `Path` and `PathBuf` for filesystem data, not raw path strings.
- Keep external crate usage deliberate; document compatibility choices in `TASKS.md` when a Rust replacement is partial.

## Naming And Traceability Rules

- Folder names and asset paths should match upstream as closely as possible.
- File names may become Rust-friendly snake_case, but keep the same semantic words.
- Function names should match upstream names after converting TypeScript camelCase to Rust snake_case.
- When a Rust name cannot obviously map back to upstream, add a short module doc or item doc with the upstream source path/name.

## Testing Rules

- Keep `cargo check --manifest-path schematics/Cargo.toml` green.
- Run `cargo fmt --manifest-path schematics/Cargo.toml` after edits.
- Add focused unit or smoke tests for every ported behavior.
- `cargo test` may fail on this Windows machine until MSVC `link.exe` is installed; document that blocker instead of removing tests.

## Multi-Agent Coordination

- Agents are not alone in this codebase. Do not revert edits made by others.
- Each agent must keep to its assigned write scope.
- Shared files such as `Cargo.toml`, `src/lib.rs`, `README.md`, and `TASKS.md` should be edited carefully and minimally.
- Prefer adding module-local files over large edits to shared files.
- In final status, list changed files and remaining TODOs.
