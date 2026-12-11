# nestrs-passport

Rust port of `@nestjs/passport` 11.0.5.

The upstream package wraps the npm `passport` package. Rust has similarly named
crates such as `actix-passport` and `passport-strategies`, but they are not
framework-neutral Passport.js replacements for Nest-style guards, strategy
registration, and serializers. This port therefore keeps a small internal
`passport` shim and preserves the upstream module layout in Rust.
