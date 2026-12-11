use crate::{
    adapters::HttpRequest,
    application_config::{VersioningOptions, VersioningType},
    middleware::{RouteInfo, utils::*},
};
fn v(strategy: VersioningType) -> VersioningOptions {
    VersioningOptions {
        strategy,
        defaultVersion: vec![],
    }
}
#[test]
fn quoted_media_type_first_version_across_ranges_and_headers() {
    for (value, expected) in [
        (
            r#"text/html, application/json; charset=utf-8;v="2""#,
            Some("2"),
        ),
        (
            r#"application/json; note="a;v=bad, b";v="3\"beta""#,
            Some("3\"beta"),
        ),
        (r#"text/html;v=1, application/json;v=2"#, Some("1")),
        (r#"text/html; note="a;v=bad"#, None),
    ] {
        assert_eq!(
            getMediaTypeVersion([value], "v=").as_deref(),
            expected,
            "{value}"
        );
    }
    assert_eq!(
        getMediaTypeVersion(["text/html", "application/json;v=4"], "v=").as_deref(),
        Some("4")
    );
}
#[test]
fn mixed_neutral_version_does_not_match_unrelated_version() {
    let options = v(VersioningType::Header("X-Version".into()));
    let mixed = Some(vec![None, Some("2".into())]);
    let neutral = Some(vec![None]);
    let mut req = HttpRequest::new("GET", "/x");
    assert!(matchesRequestedVersion(&req, Some(&options), &mixed, false));
    req.setHeader("x-version", "3");
    assert!(!matchesRequestedVersion(
        &req,
        Some(&options),
        &mixed,
        false
    ));
    assert!(matchesRequestedVersion(
        &req,
        Some(&options),
        &neutral,
        false
    ));
    assert!(!createRequestedVersionMatcher(&req, Some(&options))(&mixed));
    req.setHeader("x-version", "2");
    assert!(matchesRequestedVersion(&req, Some(&options), &mixed, false));
    assert!(createRequestedVersionMatcher(&req, Some(&options))(&mixed));
}
#[test]
fn exclusion_checks_all_requested_versions_and_ambiguous_paths() {
    let options = v(VersioningType::Header("X-Version".into()));
    let excluded = mapToExcludeRoute(vec![
        RouteInfo::new("/hook/:id", Some("POST")).withVersion(vec![Some("2".into())]),
    ])
    .unwrap();
    let mut req = HttpRequest::new("POST", "/hook/123?x=1");
    req.setHeader("x-version", "2");
    assert!(isMiddlewareRouteExcludedWithVersion(
        &excluded,
        &req,
        Some(&options)
    ));
    for path in [
        "/hook/%2e",
        "/hook/%252f",
        "/hook/%",
        "/hook/%0",
        "/hook/%GG",
        "/hook/%3b",
        "/hook/%00",
        "/hook/%2F",
        "/hook/%5c",
        "/hook/%0D",
        "/hook/%E2%80%A8",
        "/hook/..",
        "/hook/1;extra",
        "/hook/a#b",
        "/hook/a\\b",
        "http://host/hook/a",
        "/hook//a",
    ] {
        req.path = path.into();
        assert!(
            !isMiddlewareRouteExcludedWithVersion(&excluded, &req, Some(&options)),
            "{path}"
        );
    }
    req.path = "/hook/123".into();
    req.headers.get_mut("x-version").unwrap().push("3".into());
    assert!(!isMiddlewareRouteExcludedWithVersion(
        &excluded,
        &req,
        Some(&options)
    ));
    assert!(!isMiddlewareRouteExcludedWithVersion(
        &excluded,
        &req,
        Some(&v(VersioningType::Custom))
    ));
    assert!(mapToExcludeRoute(vec![RouteInfo::new("/bad/(regex)", None)]).is_err());
}

#[test]
fn custom_version_extraction_is_frozen_per_request_and_exclusions_are_conservative() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let options = v(VersioningType::custom(move |_| {
        count.fetch_add(1, Ordering::SeqCst);
        vec!["3".into(), "2".into(), "3".into()]
    }));
    let exclusions = mapToExcludeRoute(vec![
        RouteInfo::new("/hook", Some("POST")).withVersion(vec![Some("3".into())]),
    ])
    .unwrap();
    std::thread::scope(|scope| {
        for _ in 0..8 {
            let options = &options;
            let exclusions = &exclusions;
            scope.spawn(move || {
                let mut request = HttpRequest::new("POST", "/hook");
                prepareRequestedVersions(&mut request, Some(options)).unwrap();
                for _ in 0..20 {
                    assert_eq!(getRequestedVersions(&request, options).unwrap(), ["3", "2"]);
                    assert!(!isMiddlewareRouteExcludedWithVersion(
                        exclusions,
                        &request,
                        Some(options)
                    ));
                    assert!(matchesRequestedVersion(
                        &request,
                        Some(options),
                        &Some(vec![Some("2".into())]),
                        false
                    ));
                }
            });
        }
    });
    assert_eq!(calls.load(Ordering::SeqCst), 8);
}
