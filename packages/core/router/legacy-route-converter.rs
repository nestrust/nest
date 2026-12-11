pub struct LegacyRouteConverter;
impl LegacyRouteConverter {
    pub fn tryConvert(route: &str, logs: bool) -> String {
        Self::tryConvertWithWarning(route, logs, |route, converted| {
            Self::printWarning(route, Some(converted));
        })
    }
    pub(crate) fn tryConvertWithWarning(
        route: &str,
        logs: bool,
        warn: impl FnOnce(&str, &str),
    ) -> String {
        let normal = format!("/{}/", route.trim_matches('/'));
        // Convert only anonymous wildcard segments. Escapes, quoted names,
        // existing named wildcards and optional groups must not be rewritten
        // by a substring replacement intended for a different segment.
        let mut segments = Vec::new();
        let mut start = 0;
        let mut quoted = false;
        let mut escaped = false;
        let mut depth = 0usize;
        for (i, ch) in route.char_indices() {
            if escaped {
                escaped = false;
                continue;
            }
            if ch == '\\' {
                escaped = true;
                continue;
            }
            if ch == '"' {
                quoted = !quoted;
                continue;
            }
            if quoted {
                continue;
            }
            match ch {
                '{' => depth += 1,
                '}' => depth = depth.saturating_sub(1),
                '/' if depth == 0 => {
                    segments.push((start, i));
                    start = i + 1;
                }
                _ => {}
            }
        }
        segments.push((start, route.len()));
        let terminal = segments.iter().rposition(|(a, b)| a != b);
        let mut converted = String::new();
        let mut cursor = 0;
        let mut names = std::collections::HashSet::new();
        for (index, (a, b)) in segments.into_iter().enumerate() {
            let segment = &route[a..b];
            let last = Some(index) == terminal;
            if !(segment == "*" || last && matches!(segment, "(.*)" | "+")) {
                continue;
            }
            let mut name = if last {
                "path".to_owned()
            } else {
                format!(
                    "path{}",
                    route[..a.saturating_sub(1)].encode_utf16().count()
                )
            };
            while names.contains(&name)
                || route.contains(&format!("*{name}"))
                || route.contains(&format!(":{name}"))
            {
                name.push('_');
            }
            names.insert(name.clone());
            converted.push_str(&route[cursor..a]);
            if last && segment != "+" {
                converted.push_str(&format!("{{*{name}}}"));
            } else {
                converted.push_str(&format!("*{name}"));
            }
            cursor = b;
        }
        converted.push_str(&route[cursor..]);
        if logs && converted != route && normal != "/*/" && normal != "/(.*)/" {
            warn(route, &converted);
        }
        converted
    }
    pub fn printError(route: &str) {
        eprintln!("{}", Self::unsupportedPathMessage(route));
    }
    pub fn printWarning(route: &str, converted: Option<&str>) {
        eprintln!("{}", Self::warningMessage(route, converted));
    }
    pub(crate) fn unsupportedPathMessage(route: &str) -> String {
        format!(
            "Unsupported route path: {route:?}. Use named parameters or wildcards. For example, you should use /users/{{*path}} to match /users and its subpaths."
        )
    }
    pub(crate) fn warningMessage(route: &str, converted: Option<&str>) -> String {
        let mut message = Self::unsupportedPathMessage(route);
        message.push_str(" Attempting to auto-convert");
        if let Some(converted) = converted {
            message.push_str(&format!(
                " to {converted:?}. For this route, you should use {converted}"
            ));
        }
        message.push('.');
        message
    }
}
