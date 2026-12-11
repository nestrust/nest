use crate::injector::helpers::silent_logger::SilentLogger;
#[test]
fn every_native_log_level_can_be_discarded() {
    let logger = SilentLogger;
    logger.log("log");
    logger.error("error");
    logger.warn("warning");
    logger.debug("debug");
    logger.verbose("verbose");
    logger.fatal("fatal");
    logger.setLogLevels(&["error"]);
    logger.error("still silent");
}

#[test]
fn silent_logger_has_no_output_on_any_level() {
    let result = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "unit_tests::injector::helpers::silent_logger::every_native_log_level_can_be_discarded",
            "--nocapture",
        ])
        .output()
        .unwrap();
    assert!(result.status.success());
    let stdout = String::from_utf8(result.stdout).unwrap();
    let stderr = String::from_utf8(result.stderr).unwrap();
    assert!(stdout.contains("1 passed"));
    assert!(stderr.is_empty(), "{stderr}");
    // The harness emits the test name and summary, but no logger messages.
    for message in [
        "\nlog\n",
        "\nerror\n",
        "\nwarning\n",
        "\ndebug\n",
        "\nverbose\n",
        "\nfatal\n",
        "still silent",
    ] {
        assert!(!stdout.contains(message), "{stdout}");
    }
}
