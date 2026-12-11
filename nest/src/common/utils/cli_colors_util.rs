//! Source: nestjs-upstream/packages/common/utils/cli-colors.util.ts.

use std::env;

pub type ColorTextFn = fn(&str) -> String;

pub fn is_color_allowed() -> bool {
    env::var_os("NO_COLOR").is_none()
}

pub fn is_color_allowed_with_no_color(no_color: Option<&str>) -> bool {
    no_color.is_none()
}

fn color_if_allowed_with(allowed: bool, color_fn: ColorTextFn, text: &str) -> String {
    if allowed {
        color_fn(text)
    } else {
        text.to_owned()
    }
}

fn color_if_allowed(color_fn: ColorTextFn, text: &str) -> String {
    color_if_allowed_with(is_color_allowed(), color_fn, text)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CliColors;

impl CliColors {
    pub fn bold(self, text: &str) -> String {
        color_if_allowed(|text| format!("\x1B[1m{text}\x1B[0m"), text)
    }

    pub fn green(self, text: &str) -> String {
        color_if_allowed(|text| format!("\x1B[32m{text}\x1B[39m"), text)
    }

    pub fn yellow(self, text: &str) -> String {
        color_if_allowed(|text| format!("\x1B[33m{text}\x1B[39m"), text)
    }

    pub fn red(self, text: &str) -> String {
        color_if_allowed(|text| format!("\x1B[31m{text}\x1B[39m"), text)
    }

    pub fn magenta_bright(self, text: &str) -> String {
        color_if_allowed(|text| format!("\x1B[95m{text}\x1B[39m"), text)
    }

    pub fn cyan_bright(self, text: &str) -> String {
        color_if_allowed(|text| format!("\x1B[96m{text}\x1B[39m"), text)
    }
}

pub const CLC: CliColors = CliColors;

pub fn clc() -> CliColors {
    CliColors
}

pub fn yellow(text: &str) -> String {
    color_if_allowed(|text| format!("\x1B[38;5;3m{text}\x1B[39m"), text)
}
