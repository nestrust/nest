# Nestrust framework

Rust port of the NestJS v12.6.3 framework. Framework crates live under packages/.

The sibling nestrs-* directories contain independently versioned ecosystem and macro repositories.
Local Cargo path dependencies refer to those sibling repositories and retain registry versions.

integration/ contains the existing CRUD, DTO and Core integration crates.
sample/ contains runnable example sources. tools/ and reports/ contain the upstream audit sources and records.
The procedural macro crate is in the sibling nestrs-nest-macros repository.
