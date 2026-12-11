# Representative behavior comparison

This matrix compares upstream `@nestjs/cli` behavior with the current Rust
`cli` crate for practical smoke flows. Upstream TypeScript remains the source
of truth; the Rust crate currently models most side effects as pure plan data
and command strings so compatibility can be tested without invoking Node,
package managers, or schematics.

`@nestjs/schematics` is a separate `nestrs` package. `cli` intentionally keeps
only a typed boundary placeholder for collection selection, schematic
validation, option formatting, and command-line construction.

## Status legend

- `Parity`: representative Rust behavior matches the upstream shape.
- `Partial`: Rust has the compatibility-facing model, but execution or an edge
  case still depends on future work.
- `Future`: intentionally deferred to another `nestrs` crate or a later CLI
  milestone.

## Matrix

| Area | Upstream representative flow | Rust representative behavior | Current tests | Status / gaps |
| --- | --- | --- | --- | --- |
| `new` command parsing | `nest new Cats API --package-manager pnpm --strict --skip-git` maps to `NewAction` with `name`, default `dry-run=false`, `skip-install=false`, default collection, normalized language, and explicit package manager. | `load_command_invocation` resolves `new`/`n`, applies the same defaults, normalizes language to `ts`/`js`, and forwards options as `Input` records. | `command_parsing.rs`, `representative_behavior.rs` | Parity for parsing defaults and option names. |
| `new` action plan | Runs the `application` schematic, derives directory from `--directory` or normalized app name, installs unless `--skip-install`/dry-run, initializes git unless `--skip-git`/dry-run, and records missing prompts. | `build_new_action_plan` builds `@nestjs/schematics:application ...`, derives `cats-api`, describes package install/git commands, suppresses git for `--skip-git`, and records missing prompt fields without prompting. | `new_generate_actions.rs`, `representative_behavior.rs` | Partial: execution, prompts, banner output, git failure warning, and Open Collective printing are modeled as plan flags rather than performed. |
| `generate` command parsing | `nest generate service Cats domain/cats` maps `schematic`, `name`, and `path`; `--no-spec` marks `spec` as explicitly passed; collection defaults to config or `@nestjs/schematics`. | Parser preserves positional inputs, negated flags, explicit `spec` marker, and collection option. | `command_parsing.rs`, `representative_behavior.rs` | Parity for local parsing shape. |
| `generate` action plan | Loads config, chooses collection, resolves project/source root/base dir, computes `spec`, `flat`, `specFileSuffix`, and invokes the schematic. | `build_generate_action_plan` resolves config defaults, project source root, project selection metadata, `baseDir`, `spec`, `flat`, and command strings like `@nestjs/schematics:service --name=cats ...`. | `new_generate_actions.rs`, `representative_behavior.rs` | Partial: interactive project selection and real schematic execution are deferred. |
| `build` command parsing | `nest build [apps...] --watch --builder swc --all ...` forwards app inputs, validates builder names, and preserves watch-related options. | `load_command_invocation` validates builders, records repeated app inputs, and maps build flags into action options. | `command_parsing.rs`, `build_start_actions.rs`, `representative_behavior.rs` | Parity for representative parser behavior. |
| `build` action plan | Loads config, selects default/all/named apps, resolves tsconfig/outDir/sourceRoot/entryFile, chooses TSC/SWC/webpack, plans output cleanup/assets/watch, and warns for `typeCheck` on non-SWC builders. | `create_build_action_plan` produces per-project `BuildPlan` data, app selection, watch/watchAssets state, asset cleanup data, builder selection, and type-check warnings. | `compiler_contracts.rs`, `build_start_actions.rs`, `representative_behavior.rs` | Partial: compiler process execution, SWC dynamic import, webpack runtime loading, and TypeScript diagnostics are not executed. |
| `start` command parsing | Allows unknown flags and `--` arguments, supports `--debug`, repeatable `--env-file`, `--shell`/`--no-shell`, and build options. | Parser collects `envFile` values, shell boolean, debug option, and extra flags for child process forwarding. | `command_parsing.rs`, `representative_behavior.rs` | Parity for representative parser behavior. |
| `start` action plan | Extends build, computes compiled output path, prepends `--enable-source-maps`, env files, debug inspect flag, shell mode, forwarded args, and restart behavior. | `create_start_action_plan` embeds a build plan plus `StartProcessPlan` for source-root and fallback commands, debug/env prefix args, shell mode, and restart flags. | `build_start_actions.rs`, `representative_behavior.rs` | Partial: child process spawn, signal forwarding, and rebuild restart execution are represented as plan data. |
| `add` command parsing | `nest add <library>` allows unknown library-specific flags, maps dry-run/skip-install/project options, and catches action errors. | Parser resolves `add`, maps known options, and preserves unknown flags in `extra_flags`. | `command_parsing.rs`, `add_info_actions.rs` | Parity for representative parser behavior. |
| `add` action plan | Splits package/collection/tag, installs collection unless skipped, resolves source root, and runs `nest-add` with extra flags. | `create_add_action_plan` preserves scoped package parsing, default tag `latest`, install command strings, source root resolution, dry-run flag, and schematic command with extra flags. | `add_info_actions.rs`, `representative_behavior.rs` | Partial: package installation and schematic execution are not performed. |
| `info` command/action | `nest info` rejects extra args, detects package manager, prints system/package manager/CLI/Nest dependency versions, and groups Nest major-version warnings. | `create_info_action_plan` accepts collected system/package data, formats Nest dependencies, and groups warnings by major version. | `command_parsing.rs`, `add_info_actions.rs`, `representative_behavior.rs` | Partial: runtime OS/Node/package-manager probing and package resolution are not fully wired to a binary. |
| Configuration loading | Searches `nest-cli.json` and `.nest-cli.json`, supports explicit config path, merges partial JSON with upstream defaults, and parses nested compiler/project/generate options. | `load_configuration`, `load_configuration_file`, and `parse_configuration` merge defaults and parse builder/project/generate shapes through serde-backed models. | `configuration.rs`, `representative_behavior.rs` | Parity for representative JSON/default merge behavior; continue adding fixtures for uncommon config keys. |
| Package manager detection | Detects `yarn.lock`, `pnpm-lock.yaml`, or `package-lock.json`, defaults to npm, and builds npm/yarn/pnpm command strings. | `detect_package_manager` and `PackageManagerClient` implement the lockfile priority and command string contracts. | `package_managers.rs`, `representative_behavior.rs` | Parity for local detection and command strings. Runtime version probing remains part of `info` wiring. |
| Schematics discovery | Built-in Nest collection hides `angular-app`, validates aliases, loads custom collection JSON, resolves `extends`, resolves package `schematics`, and formats options. | `NestCollection` keeps a minimal boundary placeholder for built-in metadata; `CustomCollection` and `CollectionDiscovery` keep CLI-specific custom collection lookup and command construction. | `schematics.rs`, `representative_behavior.rs` | Partial: enough for CLI compatibility planning; file generation belongs to the separate `schematics` package. |

## Practical upstream comparison plan

Use these fixtures when running upstream `@nestjs/cli` side-by-side with Rust
plans:

1. Single application workspace:
   - `nest new Cats API --package-manager pnpm --strict --skip-git`
   - Compare normalized project directory, schematic options, install command,
     git suppression, and default collection/language.
2. Generate with config defaults:
   - `nest generate service Cats domain/cats`
   - Use config with `generateOptions.spec.service=false`,
     `generateOptions.flat=true`, `specFileSuffix=test`, and `baseDir=features`.
   - Compare final schematic command and source root.
3. Monorepo build/start:
   - `nest build api --watch --builder swc`
   - `nest start api --watch --debug 127.0.0.1:9229 --env-file .env --no-shell -- --trace-warnings`
   - Compare app selection, builder, output path, watch flags, debug/env args,
     shell mode, and forwarded child args.
4. Library add:
   - `nest add @nestjs/swagger@next --project api --document-builder=true`
   - Compare package name, collection name, tag, package-manager install command,
     source root, and extra schematic flags.
5. Info and local environment:
   - `nest info`
   - Compare dependency filtering and major-version warning grouping using a
     controlled `package.json`; keep OS/Node/version text as environment data.
6. Configuration, package manager, and schematics:
   - Compare default config loading, explicit config path loading, lockfile
     priority, built-in schematic alias validation, and custom collection
     `extends` flattening.

## Remaining compatibility TODOs

- Run the matrix against the real upstream CLI in controlled fixtures and save
  any observed message or ordering differences as new checklist items.
- Add snapshots for generated command strings and warnings once the output
  wording stabilizes.
- Wire runtime execution around the pure plans: prompts, process spawning,
  package-manager version probing, compiler execution, and signal forwarding.
- Add an explicit adapter between `cli` and the separate `schematics` package
  when moving from plan data to real file generation.
