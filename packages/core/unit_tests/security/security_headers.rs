use crate::{adapters::HttpValue as V, security::security_headers::*};
use std::collections::BTreeMap;
fn obj(p: impl IntoIterator<Item = (&'static str, V)>) -> V {
    V::Object(p.into_iter().map(|(k, v)| (k.into(), v)).collect())
}
#[test]
fn defaults_match_expected_security_headers() {
    let h = resolveSecurityHeaders(&BTreeMap::new()).unwrap();
    assert_eq!(h.headers.len(), 12);
    assert_eq!(h.removeHeaders, vec!["X-Powered-By"]);
    let m: BTreeMap<_, _> = h.headers.into_iter().collect();
    assert_eq!(m["X-Frame-Options"], "SAMEORIGIN");
    assert_eq!(
        m["Strict-Transport-Security"],
        "max-age=31536000; includeSubDomains"
    );
    assert!(m["Content-Security-Policy"].contains("script-src 'self'"));
    assert!(!m.contains_key("Cross-Origin-Embedder-Policy"));
}
#[test]
fn reject_invalid_csp_injection_and_unquoted_keywords() {
    for value in [
        "'self'; script-src *",
        "self",
        "https://ok\nfoo",
        "https://ok, evil",
    ] {
        let opts = [("directives".into(), obj([("scriptSrc", V::from(value))]))]
            .into_iter()
            .collect();
        assert!(serializeContentSecurityPolicy(&opts).is_err(), "{value}");
    }
}
#[test]
fn csp_overrides_and_duplicate_normalization() {
    let opts = [(
        "directives".into(),
        obj([("scriptSrc", V::from("'none'")), ("styleSrc", V::Null)]),
    )]
    .into_iter()
    .collect();
    let csp = serializeContentSecurityPolicy(&opts).unwrap();
    assert!(csp.contains("script-src 'none'"));
    assert!(!csp.contains("style-src"));
    let bad = [(
        "directives".into(),
        obj([
            ("scriptSrc", V::from("'none'")),
            ("script-src", V::from("'self'")),
        ]),
    )]
    .into_iter()
    .collect();
    assert!(serializeContentSecurityPolicy(&bad).is_err());
}
#[test]
fn policy_options_validate_at_configuration() {
    let opts = [
        ("xFrameOptions".into(), obj([("action", V::from("DENY"))])),
        (
            "strictTransportSecurity".into(),
            obj([("maxAge", V::Number(123.9)), ("preload", V::Bool(true))]),
        ),
        ("contentSecurityPolicy".into(), V::Bool(false)),
    ]
    .into_iter()
    .collect();
    let h = resolveSecurityHeaders(&opts).unwrap();
    let m: BTreeMap<_, _> = h.headers.into_iter().collect();
    assert_eq!(m["X-Frame-Options"], "DENY");
    assert_eq!(
        m["Strict-Transport-Security"],
        "max-age=123; includeSubDomains; preload"
    );
    assert!(!m.contains_key("Content-Security-Policy"));
    assert!(
        resolveSecurityHeaders(&[("unknown".into(), V::Bool(true))].into_iter().collect()).is_err()
    );
}
