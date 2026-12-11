use std::path::PathBuf;

use cli::runners::{Runner, RunnerFactory, RunnerKind};

#[test]
fn describes_npm_commands_without_spawning() {
    let runner = RunnerFactory::create(RunnerKind::Npm);

    let command = runner.describe("install --silent", true, Some(PathBuf::from("api")));

    assert_eq!(command.binary, "npm");
    assert!(command.prefix_args.is_empty());
    assert_eq!(command.command, "install --silent");
    assert!(command.collect);
    assert_eq!(command.cwd, Some(PathBuf::from("api")));
    assert!(command.shell);
    assert_eq!(command.raw_full_command(), "npm install --silent");
}

#[test]
fn describes_schematic_commands_with_quoted_binary_prefix() {
    let runner = RunnerFactory::create_schematic(
        "node_modules/@angular-devkit/schematics-cli/bin/schematics.js",
    );

    let command = runner.describe(".:application --name api", false, None);

    assert_eq!(command.binary, "node");
    assert_eq!(
        command.raw_full_command(),
        "node \"node_modules/@angular-devkit/schematics-cli/bin/schematics.js\" .:application --name api"
    );
}

#[test]
fn runner_kind_maps_to_upstream_binaries() {
    assert_eq!(RunnerKind::Npm.binary(), "npm");
    assert_eq!(RunnerKind::Yarn.binary(), "yarn");
    assert_eq!(RunnerKind::Pnpm.binary(), "pnpm");
    assert_eq!(RunnerKind::Git.binary(), "git");
    assert_eq!(RunnerKind::Cargo.binary(), "cargo");
    assert_eq!(RunnerKind::Schematic.binary(), "node");
}
