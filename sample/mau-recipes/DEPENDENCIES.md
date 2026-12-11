# Dependency notes

No credible Rust replacement for `nestjs/mau-recipes` was found. The crates.io
crate named `mau` is a procedural macro helper crate, not a NestJS Mau recipes
port.

The upstream examples depend on the NestJS runtime and runtime-specific Node
packages. This Rust port replaces those runtime boundaries with small local
types so the recipe behavior can be tested directly:

| Upstream dependency/use | Rust replacement |
| --- | --- |
| `@nestjs/common`, `@nestjs/core` decorators and DI | plain structs and module wiring |
| `@nestjs/microservices` `ClientProxy` | local `ClientProxy` trait and `StaticClientProxy` |
| Kafka client emit | local `KafkaClient` trait and `RecordedKafkaClient` |
| gRPC generated client/server | shared `Hero`, `HeroById`, `HeroesServiceClient` trait and copied `hero.proto` |
| `ioredis` lifecycle | local `IoRedisClient` lifecycle state utility |
| AWS Lambda `Handler` | local `handler`, `LambdaEvent`, `LambdaResponse` |
| Runtime JSON output | `serde` and `serde_json` |
