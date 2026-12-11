# cli Agent Rules

## Scope

- Applies to all Rust code and documentation in this crate.
- Upstream TypeScript source lives in `../nest-cli`; treat it as read-only reference unless a task explicitly says otherwise.
- Track conversion progress in `TASKS.md` whenever a task is completed or newly discovered.

## Conversion Goal

- Convert the behavior of `@nestjs/cli` into a Rust crate named `cli`.
- Prefer behavior compatibility with upstream over inventing new CLI semantics.
- Preserve upstream command names, option names, defaults, warnings, and error behavior where practical.
- When Rust cannot directly reproduce a Node-specific behavior, document the compatibility decision near the API or in `TASKS.md`.

## Rust Architecture Rules

- Keep modules aligned with upstream domains:
  - `commands` maps to `../nest-cli/commands`.
  - `actions` maps to `../nest-cli/actions`.
  - `configuration` maps to `../nest-cli/lib/configuration`.
  - `compiler` maps to `../nest-cli/lib/compiler`.
  - `schematics` maps to `../nest-cli/lib/schematics`.
  - `package_managers` maps to `../nest-cli/lib/package-managers`.
  - `runners` maps to `../nest-cli/lib/runners`.
  - `ui` maps to `../nest-cli/lib/ui`.
  - `utils` maps to `../nest-cli/lib/utils`.
- Expose small typed APIs from each module; avoid stringly typed command logic once a shape is known.
- Use traits for external process execution and filesystem-facing boundaries so tests can mock them.
- Keep OS-specific behavior behind small functions or traits.
- Prefer `Path` and `PathBuf` for filesystem data, not raw strings.
- Prefer `Result<T, CliError>` over panics for user-facing or IO behavior.
- Do not add broad abstractions before at least two call sites need them.

## Naming And Traceability Rules

- Folder names must match the upstream folder names as closely as possible so lookup stays mechanical.
- File names must match the upstream file names as closely as possible. Convert casing only when needed for Rust conventions, for example TypeScript kebab-case or dotted names into Rust module-friendly `snake_case`.
- Function and method names must match upstream names as closely as possible. Convert TypeScript `camelCase` into Rust `snake_case`; keep the semantic words and ordering intact.
- Type, trait, and enum names must match upstream exported class/interface/type names as closely as possible. Convert only to Rust `UpperCamelCase` and avoid unrelated renames.
- When a Rust name cannot obviously map back to upstream, add a short module doc or item doc with the upstream source path/name.
- Do not collapse several upstream files into one Rust file unless the conversion task explicitly calls for it; preserving file-level traceability is more important than early consolidation.

## Rust Code Style

- Run `cargo fmt` after edits.
- Keep `cargo check` green.
- Run `cargo clippy --all-targets -- -D warnings` once dependencies and linker setup allow it.
- Use `snake_case` for modules, functions, and variables.
- Use `UpperCamelCase` for types, traits, and enum variants.
- Use `SCREAMING_SNAKE_CASE` only for true constants.
- Add concise comments only for non-obvious compatibility choices.
- Keep public documentation comments focused on behavior and compatibility with upstream.

## Dependency Rules

- Add dependencies only when they carry their weight.
- Treat Nest-owned packages such as `@nestjs/schematics` as separate Rust projects/crates in the `nestrs` organization. Keep `cli` on a small typed boundary/placeholder contract instead of binding directly to sibling implementation crates.
- Placeholder data in `cli` is allowed only when it represents a stable boundary contract for another package. Do not grow it into a full duplicate implementation.
- For non-Nest third-party dependencies, prefer reputable existing Rust crates that match the TypeScript dependency's role and behavior.
- If no suitable Rust crate exists, implement the required behavior locally, matching the TypeScript library behavior as closely as practical and documenting the compatibility decision.
- Prefer common, maintained Rust crates for CLI fundamentals:
  - `clap` for command parsing.
  - `serde` and `serde_json` for configuration.
  - `thiserror` for error types.
  - `camino` or `PathBuf` depending on path needs.
  - `assert_cmd`, `tempfile`, and `insta` only when tests need them.
- Do not introduce async runtimes until a converted feature clearly needs async behavior.

## Testing Rules

- Port upstream unit tests into focused Rust tests when the behavior is local and deterministic.
- Use fixtures for configuration, schematics, and compiler path behavior.
- Mock command execution for package manager and runner tests.
- Tests should verify compatibility-facing behavior: flags, defaults, generated command strings, warnings, and error cases.
- If a test cannot run locally because of missing platform tooling, document the blocker in the final status.

## Multi-Agent Coordination

- Agents are not alone in this codebase. Do not revert edits made by others.
- Each agent must keep to its assigned write scope.
- If another agent changed a shared file, adapt to it instead of overwriting it.
- Shared files such as `Cargo.toml`, `src/lib.rs`, and `TASKS.md` should be edited carefully and minimally.
- Prefer adding module-local files over large edits to shared files.
- In final status, list changed files and remaining TODOs.

## Change Management

- Keep changes small, coherent, and tied to checklist items.
- Update `TASKS.md` when a checklist item is completed.
- Add newly discovered upstream behavior as unchecked tasks instead of losing it in chat.
- Do not modify `../nest-cli` except for explicitly requested experiments.
