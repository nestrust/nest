//! Upstream source: `../nest-cli/lib/compiler/helpers/get-builder.ts`.

use crate::configuration::CompilerOptions;

use super::super::{BuilderVariant, CompilerCommandOptions};

pub fn get_builder(
    options: &CompilerCommandOptions,
    compiler_options: &CompilerOptions,
) -> BuilderVariant {
    super::super::get_builder(options, compiler_options)
}
