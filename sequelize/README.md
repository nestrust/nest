# nestrs-sequelize

Rust port of `@nestjs/sequelize`.

Source baseline: `sequelize-upstream` commit
`1534748aee96f94d072fa01a80477e496ba91ef8`.

There is no mature, direct Rust replacement for Sequelize's decorator/reflection
runtime. This crate keeps the NestJS module, provider, token, model registry,
retry, and shutdown semantics traceable while using `sea-orm` as the Rust ORM
backend.
