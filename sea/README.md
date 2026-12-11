# Sea

Rust port of `@nestjs/typeorm`.

Source baseline: `typeorm-upstream` commit `017a7cf34b74773e99b3fb5d9b15c836604a9a34`.

There is no 1:1 Rust replacement for Sea's decorator/reflection-driven
runtime repository system. This crate keeps the NestJS module, provider, token,
registry, and retry semantics traceable while using SeaORM as the Rust ORM
backend.
