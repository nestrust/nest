# Nestrs

Rust workspace for the NestJS port and its ecosystem crates. The root workspace
contains the compatibility crates and CRUD backends. The NestJS 12.6.3 workspace
is pinned at `nest-rust-core/` as a Git submodule.

```sh
git clone --recurse-submodules git@github.com:nestrust/nest.git
cd nest
cargo check --locked --workspace
cargo check --locked --workspace --manifest-path nest-rust-core/Cargo.toml
```

Run `git submodule update --init --recursive` in an existing checkout. The
12.6.3 workspace uses sibling path dependencies from the root workspace.

- [Core and examples](nest-rust-core/README.md)
- [CRUD and the SeaORM and MongoDB backends](crud/README.md)
- [Cargo release guide](docs/RELEASE.md)
