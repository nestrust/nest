# mau-recipes

Rust port of [`nestjs/mau-recipes`](https://github.com/nestjs/mau-recipes).

This crate keeps the upstream recipe boundaries and source names in Rust-friendly
snake case. It is intentionally example-oriented: NestJS decorators, dependency
injection, transports, gRPC, Redis, cron and Lambda entrypoints are represented as
small Rust structs, traits and utility types so the behavior can be tested without
requiring the original TypeScript runtime.
