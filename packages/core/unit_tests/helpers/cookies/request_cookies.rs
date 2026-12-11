use crate::{adapters::HttpRequest, helpers::cookies::request_cookies::*};
#[test]
fn parsed_cookie_cache_shared_and_setter_invalidates() {
    let mut req = HttpRequest::new("GET", "/");
    req.setHeader("Cookie", "a=1; a=2; constructor=ok");
    assert_eq!(getRequestCookie(&req, "a"), Some("1"));
    assert_eq!(getRequestCookie(&req, "constructor"), Some("ok"));
    assert!(std::ptr::eq(
        getRequestCookies(&req),
        getRequestCookies(&req)
    ));
    req.setHeader("cookie", "a=3");
    assert_eq!(getRequestCookie(&req, "a"), Some("3"));
    assert_eq!(getRequestCookie(&req, "constructor"), None);
}
#[test]
fn parallel_cookie_read_uses_one_cache() {
    let mut req = HttpRequest::new("GET", "/");
    req.setHeader("cookie", "a=hello%20world");
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| assert_eq!(getRequestCookie(&req, "a"), Some("hello world")));
        }
    });
}
#[test]
fn middleware_precedence_and_signed_fallback_preserves_json() {
    use crate::adapters::HttpValue;
    use std::collections::BTreeMap;
    let mut req = HttpRequest::new("GET", "/");
    req.setHeader("cookie", "a=header");
    req.cookies = Some(BTreeMap::from([("a".into(), "middleware".into())]));
    assert_eq!(getRequestCookie(&req, "a"), Some("middleware"));
    assert_eq!(getRequestCookie(&req, "constructor"), None);
    assert!(
        getRequestSignedCookies(&req, None)
            .unwrap_err()
            .contains("no cookie secret")
    );
    assert!(getRequestSignedCookie(&req, "uid", None).is_err());
    let prefs = HttpValue::Object(BTreeMap::from([("theme".into(), HttpValue::from("dark"))]));
    req.signedCookies = Some(BTreeMap::from([
        ("uid".into(), HttpValue::from("42")),
        ("forged".into(), HttpValue::Bool(false)),
        ("prefs".into(), prefs.clone()),
    ]));
    assert_eq!(
        getRequestSignedCookies(&req, None).unwrap(),
        BTreeMap::from([
            ("uid".into(), HttpValue::from("42")),
            ("prefs".into(), prefs)
        ])
    );
    assert_eq!(getRequestSignedCookie(&req, "forged", None).unwrap(), None);
}
#[test]
fn verifies_only_raw_header_first_occurrence_even_with_middleware() {
    use crate::adapters::HttpValue;
    use crate::helpers::cookies::{cookie_signer::CookieSigner, serialize_cookie::serializeCookie};
    use std::collections::BTreeMap;
    let signer = CookieSigner::new("secret").unwrap();
    let header = serializeCookie("uid", &signer.sign("42").unwrap(), &Default::default()).unwrap();
    let pair = header.split(';').next().unwrap();
    let mut req = HttpRequest::new("GET", "/");
    req.setHeader(
        "cookie",
        format!("{pair}; forged=s%3A42.bogus; plain=hello"),
    );
    req.cookies = Some(BTreeMap::from([("uid".into(), "not-authoritative".into())]));
    req.signedCookies = Some(BTreeMap::from([(
        "forged".into(),
        HttpValue::from("not-trusted"),
    )]));
    assert_eq!(
        getRequestSignedCookies(&req, Some(&signer)).unwrap(),
        BTreeMap::from([("uid".into(), HttpValue::from("42"))])
    );
    for name in ["forged", "plain", "missing"] {
        assert_eq!(
            getRequestSignedCookie(&req, name, Some(&signer)).unwrap(),
            None
        );
    }
    req.setHeader("cookie", format!("uid=s%3A1.forged; {pair}"));
    assert_eq!(
        getRequestSignedCookie(&req, "uid", Some(&signer)).unwrap(),
        None
    );
    req.setHeader("cookie", format!("{pair}; uid=s%3A1.forged"));
    assert_eq!(
        getRequestSignedCookie(&req, "uid", Some(&signer)).unwrap(),
        Some(HttpValue::from("42"))
    );
}
