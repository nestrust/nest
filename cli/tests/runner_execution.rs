use std::path::PathBuf;

use cli::runners::{ProcessRunner, Runner, RunnerCommand, RunnerKind};

#[test]
fn executes_collected_command_with_current_test_binary() {
    let runner = current_exe_runner();

    let output = runner.execute("--list", true, None).unwrap();

    assert!(output.success());
    assert!(output.stderr.is_empty());
    assert!(
        output
            .stdout
            .as_deref()
            .unwrap()
            .contains("executes_collected_command_with_current_test_binary")
    );
}

#[test]
fn run_returns_collected_stdout_when_requested() {
    let runner = current_exe_runner();

    let stdout = runner.run("--list", true, None).unwrap().unwrap();

    assert!(stdout.contains("run_returns_collected_stdout_when_requested"));
}

#[test]
fn run_returns_none_when_output_is_not_collected() {
    let runner = current_exe_runner();

    let stdout = runner.run("--list", false, None).unwrap();

    assert_eq!(stdout, None);
}

#[test]
fn execution_reports_non_zero_exit_status() {
    let runner = current_exe_runner();

    let error = runner
        .run("--definitely-not-a-rust-test-harness-flag", true, None)
        .unwrap_err();

    let message = error.to_string();
    assert!(message.contains("Failed to execute command"));
    assert!(message.contains("--definitely-not-a-rust-test-harness-flag"));
}

#[test]
fn execution_honors_working_directory() {
    let runner = current_exe_runner();

    let output = runner
        .execute(
            "--list",
            true,
            Some(PathBuf::from(env!("CARGO_MANIFEST_DIR"))),
        )
        .unwrap();

    assert!(output.success());
}

#[test]
fn command_run_preserves_description_for_dry_use() {
    let command = RunnerCommand {
        binary: "npm".to_owned(),
        prefix_args: Vec::new(),
        command: "install --silent".to_owned(),
        collect: true,
        cwd: Some(PathBuf::from("api")),
        shell: true,
        env: Vec::new(),
    };

    assert_eq!(command.raw_full_command(), "npm install --silent");
}

fn current_exe_runner() -> ProcessRunner {
    ProcessRunner::with_binary(
        RunnerKind::Npm,
        std::env::current_exe().unwrap().display().to_string(),
    )
}
