use crate::{adapters::HttpRequest, security::cross_origin_protection::*};
#[test]
fn cross_origin_decision_cases() {
    let p = CrossOriginProtection::new(Default::default()).unwrap();
    for (method, site, allowed) in [
        ("GET", "cross-site", true),
        ("POST", "same-origin", true),
        ("POST", "none", true),
        ("POST", "same-site", false),
        ("POST", "cross-site", false),
        ("POST", "other", false),
    ] {
        let mut req = HttpRequest::new(method, "/x");
        req.setHeader("Sec-Fetch-Site", site);
        assert_eq!(p.check(&req).is_none(), allowed);
    }
}
#[test]
fn normalize_origin_and_default_port() {
    assert_eq!(
        normalizeTrustedOrigin("HTTPS://EXAMPLE.COM:443").unwrap(),
        "https://example.com"
    );
    for bad in [
        "https://a/",
        "https://a?x",
        "https://a#x",
        "https://user@a",
        "https://*.a",
        "null",
        "https://a:99999",
        "https://a\\b",
    ] {
        assert!(normalizeTrustedOrigin(bad).is_err(), "{bad}");
    }
    let p = CrossOriginProtection::new(Default::default()).unwrap();
    let mut req = HttpRequest::new("POST", "/x");
    req.setHeader("Origin", "https://EXAMPLE.com");
    req.setHeader("Host", "example.com:443");
    assert!(p.check(&req).is_none());
    req.setHeader(":authority", "other.com");
    assert!(p.check(&req).is_some());
}
#[test]
fn repeated_headers_fail_closed_and_trusted_origin_is_exact() {
    let p = CrossOriginProtection::new(CsrfProtectionOptions {
        trustedOrigins: vec!["https://trusted.test".into()],
        exclude: None,
    })
    .unwrap();
    let mut req = HttpRequest::new("POST", "/x");
    req.setHeader("Origin", "https://trusted.test");
    req.setHeader("Sec-Fetch-Site", "cross-site");
    assert!(p.check(&req).is_none());
    req.headers
        .get_mut("origin")
        .unwrap()
        .push("https://other.test".into());
    assert!(p.check(&req).is_some());
    req.headers.remove("origin");
    req.headers.insert(
        "sec-fetch-site".into(),
        vec!["same-origin".into(), "cross-site".into()],
    );
    assert!(p.check(&req).is_some());
}
#[test]
fn excluded_predicate_evaluated_only_on_rejection() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    let n = Arc::new(AtomicUsize::new(0));
    let count = n.clone();
    let p = CrossOriginProtection::new(CsrfProtectionOptions {
        trustedOrigins: vec![],
        exclude: Some(Arc::new(move |r| {
            count.fetch_add(1, Ordering::SeqCst);
            r.path == "/webhook"
        })),
    })
    .unwrap();
    let mut req = HttpRequest::new("GET", "/webhook");
    req.setHeader("Sec-Fetch-Site", "cross-site");
    assert!(p.check(&req).is_none());
    assert_eq!(n.load(Ordering::SeqCst), 0);
    req.method = "POST".into();
    assert!(p.check(&req).is_none());
    assert_eq!(n.load(Ordering::SeqCst), 1);
}
#[test]
fn versioned_route_exclusion_fails_closed_for_unrelated_and_ambiguous_paths() {
    use crate::{
        application_config::{VersioningOptions, VersioningType},
        middleware::RouteInfo,
    };
    let protection = CrossOriginProtection::new(Default::default())
        .unwrap()
        .resolveExclusions(vec![
            RouteInfo::new("/hook/:id", Some("POST")).withVersion(vec![Some("2".into())]),
        ])
        .unwrap();
    let version = VersioningOptions {
        strategy: VersioningType::MediaType("v=".into()),
        defaultVersion: vec![],
    };
    let mut req = HttpRequest::new("POST", "/hook/abc");
    req.setHeader("Sec-Fetch-Site", "cross-site");
    req.setHeader("Accept", r#"text/html, application/json;v="2""#);
    assert!(protection.check(&req).is_some());
    assert!(
        protection
            .checkWithVersioning(&req, Some(&version))
            .is_none()
    );
    req.path = "/hook/%2f".into();
    assert!(
        protection
            .checkWithVersioning(&req, Some(&version))
            .is_some()
    );
    req.path = "/hook/abc".into();
    req.setHeader("Accept", "application/json;v=3");
    assert!(
        protection
            .checkWithVersioning(&req, Some(&version))
            .is_some()
    );
    req.setHeader("Accept", "application/json;v=2");
    req.method = "PUT".into();
    assert!(
        protection
            .checkWithVersioning(&req, Some(&version))
            .is_some()
    );
}

#[test]
fn origin_cannot_have_multiple_terminal_dns_dots() {
    assert!(normalizeTrustedOrigin("https://example.com..").is_err());
}

#[test]
fn mixed_case_native_request_headers_cannot_bypass_csrf() {
    let protection = CrossOriginProtection::new(Default::default()).unwrap();
    let mut request = HttpRequest::new("POST", "/submit");
    request
        .headers
        .insert("Sec-Fetch-Site".into(), vec!["cross-site".into()]);
    assert!(protection.check(&request).is_some());
    request
        .headers
        .insert("sec-fetch-site".into(), vec!["same-origin".into()]);
    assert!(protection.check(&request).is_some());
}

#[test]
fn trusted_origin_canonicalization_and_empty_browser_headers_fail_closed() {
    let p = CrossOriginProtection::new(CsrfProtectionOptions {
        trustedOrigins: vec!["HTTPS://TRUSTED.TEST:443".into()],
        exclude: None,
    })
    .unwrap();
    let mut req = HttpRequest::new("POST", "/");
    req.setHeader("Sec-Fetch-Site", "cross-site");
    req.setHeader("Origin", "https://Trusted.test:443");
    assert!(p.check(&req).is_none());
    req.setHeader("Origin", "https://trusted.test:444");
    assert!(p.check(&req).is_some());
    req.headers.remove("sec-fetch-site");
    req.setHeader("Origin", "");
    assert!(p.check(&req).is_some());
    req.headers.remove("origin");
    req.setHeader("Sec-Fetch-Site", "");
    assert!(p.check(&req).is_some());
    req.headers.remove("sec-fetch-site");
    assert!(p.check(&req).is_none());
}
