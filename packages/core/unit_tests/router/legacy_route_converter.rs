use crate::router::legacy_route_converter::LegacyRouteConverter as C;
#[test]
fn convert_legacy_wildcards() {
    for (input, output) in [
        ("/*", "/{*path}"),
        ("/cats/(.*)", "/cats/{*path}"),
        ("/cats/+", "/cats/*path"),
        ("/cats/*/dogs", "/cats/*path5/dogs"),
        ("/cats/*/*/dogs", "/cats/*path5/*path7/dogs"),
        ("/cats/:id", "/cats/:id"),
        ("users/(.*)", "users/{*path}"),
        ("/users/*", "/users/{*path}"),
        ("/users/{*path}", "/users/{*path}"),
        ("/", "/"),
    ] {
        assert_eq!(C::tryConvert(input, false), output);
    }
}

#[test]
fn legacy_conversion_warns_for_non_root_paths_and_recommends_the_result() {
    for route in ["/(.*)", "/*", "/users/{*path}"] {
        C::tryConvertWithWarning(route, true, |_, _| panic!("unexpected warning for {route}"));
    }
    C::tryConvertWithWarning("/users/*", false, |_, _| panic!("logging was disabled"));
    for route in ["/users/(.*)", "/users/*", "/users/+", "/a/*/b"] {
        let mut warning = None;
        let converted = C::tryConvertWithWarning(route, true, |route, converted| {
            warning = Some(C::warningMessage(route, Some(converted)));
        });
        let warning = warning.unwrap();
        assert!(warning.contains("Attempting to auto-convert"));
        assert!(warning.contains(&format!("you should use {converted}")));
        assert!(warning.contains(route));
    }
    assert!(C::warningMessage("/users/*", None).contains("Attempting to auto-convert."));
    let error = C::unsupportedPathMessage("/users/*");
    assert!(error.contains("Unsupported route path"));
    assert!(error.contains("/users/*"));
}
