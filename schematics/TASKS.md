# schematics Rust port checklist

Source cloned from `https://github.com/nestjs/schematics` into `../schematics-upstream`.

## Foundation

- [x] Create Rust crate named `schematics`.
- [x] Copy upstream `src/collection.json`.
- [x] Replace upstream `src/lib/**/{files,workspace}` assets with Rust-native `.rs` and `Cargo.toml` templates.
- [x] Parse collection metadata and aliases.
- [x] Port `NameParser.parse`.
- [x] Port `PathSolver.relative`.
- [x] Port kebab/snake/class/camel/singular naming helpers.
- [x] Add a minimal CLI: `schematics generate <schematic> <name>`.
- [x] Replace simple string renderer with a basic Angular schematic template evaluator for `<% if ... %>` blocks.
- [x] Add a virtual tree abstraction equivalent to `@angular-devkit/schematics Tree`.
- [x] Add formatting integration equivalent to `formatFiles`.
- [x] Add JSONC read/write utilities equivalent to `comment-json` and `jsonc-parser`.

## Dependency mapping

- [x] `@angular-devkit/core` path/string helpers -> Rust `std::path` plus local naming helpers.
- [x] `@angular-devkit/schematics` template copy primitives -> local recursive generator.
- [x] `@angular-devkit/schematics` virtual tree -> local `Tree`.
- [x] `@angular-devkit/schematics` rule chain/merge/tree -> local rule engine.
- [x] `comment-json` -> local comment-stripping JSONC utility.
- [x] `jsonc-parser` -> local top-level JSONC edit utility.
- [x] `pluralize` -> local robust singular/plural helper with common irregulars and case preservation.
- [x] `prettier` optional peer -> typed formatter adapter with std-only no-op fallback.
- [x] `typescript` optional peer -> typed module editor adapter with text fallback, ready for SWC/oxc/tree-sitter.

## Schematics

- [x] `application`
- [x] `angular-app`
- [x] `class` template generation scaffold
- [x] `controller` template generation scaffold
- [x] `decorator` template generation scaffold
- [x] `filter` template generation scaffold
- [x] `gateway` template generation scaffold
- [x] `guard` template generation scaffold
- [x] `interceptor` template generation scaffold
- [x] `interface` template generation scaffold
- [x] `middleware` template generation scaffold
- [x] `module` template generation scaffold
- [x] `pipe` template generation scaffold
- [x] `provider` template generation scaffold
- [x] `service` template generation scaffold
- [x] `resolver` template generation scaffold
- [x] `configuration`
- [x] `library`
- [x] `sub-app`
- [x] `resource`
- [x] `application` option defaults/transform factory.
- [x] `angular-app` option defaults/transform factory.
- [x] `configuration` option defaults/transform factory.
- [x] `library` option defaults/transform factory.
- [x] `sub-app` option defaults/transform factory.
- [x] `resource` option defaults/transform factory with `type`/`crud` template extras.

## Module mutation utilities

- [x] Port `module.finder` initial filesystem helper.
- [x] Port `module.declarator` initial text-based helper.
- [x] Port `module-metadata.declarator` initial text-based helper.
- [x] Port `module-import.declarator` initial text-based helper.
- [x] Port `metadata.manager` initial text-based helper.
- [x] Port tests from `test/utils/*`.

## Verification

- [x] Add direct Rust smoke tests for controller, service `--no-spec`, alias handling, and flat path module generation.
- [x] Golden tests for every upstream factory test.
- [x] Compare simple schematic generated Rust output against Rust templates for class, decorator, filter, gateway, guard, interceptor, interface, middleware, pipe, provider, and resolver.
- [x] Verify Rust language mode for simple controller generation.
- [x] Verify `--flat`, `--no-spec`, `--path`, alias handling for simple generation cases.
- [x] Verify monorepo app/library generation.
- [x] Verify resource generation for REST, microservice, GraphQL code first, GraphQL schema first, and WebSocket modes.

- [x] Generate native Core and adapter dependency entries on the consolidated release line. Compile generated Config, CQRS, and Microservices modules in a consumer project.
