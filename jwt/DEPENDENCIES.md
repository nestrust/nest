# JWT Dependency Map

| Upstream dependency | Rust replacement | Notes |
| --- | --- | --- |
| `jsonwebtoken` | `jsonwebtoken` crate | Used for signing, verification, decoding, algorithm handling, keys, and JWT error kinds. |
| `@types/jsonwebtoken` | Rust structs and enums in `src/interfaces` | Type-only package, no runtime replacement needed. |
| `@nestjs/common` | Local descriptor structs in `src/jwt_module.rs` | Nest decorators and runtime DI are represented as explicit Rust module/provider descriptors. |
| `@nestjs/testing` and `vitest` | Rust `#[test]` integration tests | Upstream mocks are replaced with real JWT signing and verification. |
| Node `crypto` test helpers | PEM/byte key support through `jsonwebtoken` crate | Runtime API accepts secret bytes and RSA PEM bytes through `GetSecretKeyResult`. |

No bespoke JWT implementation is kept in this crate. The cryptographic JWT
behavior is delegated to the Rust `jsonwebtoken` crate.
