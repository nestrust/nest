# mau-recipes port map

Upstream: `nestjs/mau-recipes`

Rust crate: `mau-recipes` / package `nestrs-mau-recipes`

Naming rule: upstream hyphenated folders and files are converted to snake case
modules because Rust module identifiers cannot start with digits or contain
hyphens.

| Upstream | Rust target |
| --- | --- |
| `01-http/src/main.ts` | `src/recipe_01_http/src/main.rs` |
| `01-http/src/app.controller.ts` | `src/recipe_01_http/src/app_controller.rs` |
| `01-http/src/app.module.ts` | `src/recipe_01_http/src/app_module.rs` |
| `01-http/src/app.service.ts` | `src/recipe_01_http/src/app_service.rs` |
| `02-microservices/apps/http-gateway/src/*` | `src/recipe_02_microservices/apps/http_gateway/src/*` |
| `02-microservices/apps/private-http/src/*` | `src/recipe_02_microservices/apps/private_http/src/*` |
| `02-microservices/apps/tcp-service/src/*` | `src/recipe_02_microservices/apps/tcp_service/src/*` |
| `02-microservices/apps/redis-service/src/*` | `src/recipe_02_microservices/apps/redis_service/src/*` |
| `02-microservices/apps/rmq-service/src/*` | `src/recipe_02_microservices/apps/rmq_service/src/*` |
| `02-microservices/apps/nats-service/src/*` | `src/recipe_02_microservices/apps/nats_service/src/*` |
| `03-kafka/apps/producer/src/*` | `src/recipe_03_kafka/apps/producer/src/*` |
| `03-kafka/apps/consumer/src/*` | `src/recipe_03_kafka/apps/consumer/src/*` |
| `04-grpc/apps/client/src/*` | `src/recipe_04_grpc/apps/client/src/*` |
| `04-grpc/apps/server/src/*` | `src/recipe_04_grpc/apps/server/src/*` |
| `04-grpc/libs/hero/src/hero.proto` | `src/recipe_04_grpc/libs/hero/src/hero.proto` |
| `05-databases/src/*` | `src/recipe_05_databases/src/*` |
| `05-databases/src/redis/*` | `src/recipe_05_databases/src/redis/*` |
| `06-cron-job/src/*` | `src/recipe_06_cron_job/src/*` |
| `07-lambda/src/*` | `src/recipe_07_lambda/src/*` |
