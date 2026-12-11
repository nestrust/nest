use crate::health_check::error_logger::ErrorLogger;
use crate::health_indicator::HealthIndicatorResult;

const GREEN: &str = "\x1b[0m\x1b[32m";
const RED: &str = "\x1b[0m\x1b[31m";
const STOP_COLOR: &str = "\x1b[0m";

#[derive(Default)]
pub struct PrettyErrorLogger;

impl ErrorLogger for PrettyErrorLogger {
    fn getErrorMessage(&self, message: &str, causes: &HealthIndicatorResult) -> String {
        let mut lines = vec![message.to_string()];
        for (key, value) in causes {
            let status = value
                .get("status")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown");
            let color = if status == "up" { GREEN } else { RED };
            lines.push(format!("{color}{key}: {status}{STOP_COLOR}"));
        }
        boxen(&lines.join("\n"))
    }
}

fn boxen(text: &str) -> String {
    let width = text.lines().map(str::len).max().unwrap_or(0);
    let border = format!("+{}+", "-".repeat(width + 2));
    let body = text
        .lines()
        .map(|line| format!("| {line:<width$} |"))
        .collect::<Vec<_>>()
        .join("\n");
    format!("{border}\n{body}\n{border}")
}
