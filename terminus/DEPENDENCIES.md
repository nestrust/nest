# Dependencies

- `reqwest`: Rust replacement for the upstream `@nestjs/axios`/Axios HTTP client.
- `tokio`: timeout and async runtime support replacing Promise timeouts.
- `serde`/`serde_json`: dynamic health detail payloads.
- `sysinfo`: process memory metrics replacing `process.memoryUsage()`.
- `futures-util`: boxed futures for user-supplied indicator functions.
- `thiserror`: typed error definitions.

Upstream optional Nest integrations such as TypeORM, Mongoose, Sequelize, MikroORM,
Prisma, gRPC, and microservices are represented as Rust traits so applications can
adapt any concrete client without forcing a single ecosystem dependency.
