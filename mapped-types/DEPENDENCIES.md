# Dependencies

| Upstream dependency | Rust replacement | Notes |
| --- | --- | --- |
| `@nestjs/common` `Type<T>` | `MappedType` explicit metadata struct | Rust has no runtime class constructor reflection matching NestJS. |
| `class-validator` | Built-in `ValidationMetadata` and `ValidationRule` | Mirrors the metadata inheritance and optional/null semantics used by upstream mapped-types. |
| `class-transformer` | Built-in `TransformationMetadata` and `TransformationKind` | Mirrors transform/expose/type metadata at the explicit metadata layer. |
| `reflect-metadata` | `MappedField.design_type` | Design types are carried explicitly instead of read from decorator metadata. |
| TypeScript utility types | Rust marker `RemoveFieldsWithType<T, Type>` | Upstream type-only helpers have no runtime behavior. |

The Rust crate `utility-types` was checked as a possible substitute. It covers compile-time `Partial`, `Pick`, and `Omit` style struct generation, but it does not clone Nest validation/transformer metadata or property initializers, so it is not a drop-in replacement for `@nestjs/mapped-types`.
