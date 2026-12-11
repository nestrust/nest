# nestrs-class-transformer

Rust port of `@nestjs/class-transformer` 0.5.1.

Rust does not have TypeScript decorators or `reflect-metadata`, so decorator APIs are
represented as explicit metadata registration helpers. Value transformation is based
on `serde` and `serde_json`.
