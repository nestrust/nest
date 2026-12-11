use crate::{
    adapters::HttpValue,
    router::route_conflict_detector::{RouteConflictDetector as D, RoutePattern},
};
#[test]
fn patterns_literal_param_optional_wildcard_mixed() {
    let p = RoutePattern::compile("/api/v:version/users{/:id}").unwrap();
    assert_eq!(
        p.matches("/api/v3/users/hello%20world", true)
            .unwrap()
            .unwrap()["id"],
        HttpValue::from("hello world")
    );
    assert_eq!(
        p.matches("/api/v3/users", true).unwrap().unwrap()["version"],
        HttpValue::from("3")
    );
    assert!(p.matches("/api/v/users", true).unwrap().is_none());
    assert!(p.matches("/API/v3/users", true).unwrap().is_none());
    assert!(p.matches("/API/v3/users", false).unwrap().is_some());
    let p = RoutePattern::compile("/files/*path").unwrap();
    assert!(p.matches("/files", true).unwrap().is_none());
    assert_eq!(
        p.matches("/files/one/two", true).unwrap().unwrap()["path"],
        HttpValue::Array(vec![HttpValue::from("one"), HttpValue::from("two")])
    );
    assert!(p.matches("/files/%ZZ", true).is_err());
    assert!(RoutePattern::compile("/bad/:x?").is_err());
}
#[test]
fn shapes_and_overlaps() {
    assert!(D::pathsHaveSameShape("/cats/:id", "/cats/:name"));
    assert!(!D::pathsHaveSameShape("/cats/:id", "/cats/:name.:ext"));
    assert!(D::pathsCanOverlap("/cats/:id", "/cats/me"));
    assert!(!D::pathsCanOverlap("/cats/:id", "/dogs/me"));
    assert!(!D::pathsCanOverlap("/cats/a:id", "/cats/bob"));
    assert!(D::pathsCanOverlap("/cats{/:id}", "/cats"));
}

#[test]
fn per_kind_policy_aggregates_only_error_kind() {
    use crate::application_config::{RouteConflictPolicy as P, RouteConflictPolicyLevel as L};
    use crate::router::interfaces::route_conflict_interface::{
        RouteConflict, RouteConflictKind as K,
    };
    let conflicts = [
        RouteConflict {
            winner: 0,
            shadowed: 1,
            kind: K::Duplicate,
            path: "duplicate-message".into(),
        },
        RouteConflict {
            winner: 0,
            shadowed: 2,
            kind: K::Shadow,
            path: "shadow-message".into(),
        },
    ];
    let error = D::handle(
        &conflicts,
        Some(P::PerKind {
            duplicate: Some(L::Error),
            shadow: Some(L::Warn),
        }),
    )
    .unwrap_err();
    assert!(error.contains("duplicate-message"));
    assert!(!error.contains("shadow-message"));
    let error = D::handle(
        &conflicts,
        Some(P::PerKind {
            duplicate: None,
            shadow: Some(L::Error),
        }),
    )
    .unwrap_err();
    assert!(!error.contains("duplicate-message"));
    assert!(error.contains("shadow-message"));
    assert!(
        D::handle(
            &conflicts,
            Some(P::PerKind {
                duplicate: None,
                shadow: None
            })
        )
        .is_ok()
    );
}

#[test]
fn wildcard_suffix_overlap_is_language_intersection_not_prefix_guess() {
    let cases = [
        ("/files/*path/edit", "/files/read", false),
        ("/files/*path/edit", "/files/read/edit", true),
        ("/files/*path/edit", "/files/*rest/read", false),
        ("/files/*path/edit", "/files/*rest/edit", true),
        ("/files/*path/edit", "/files/edit", false),
        ("/files{/*path}/edit", "/files/edit", true),
        ("/*path/x/*tail/z", "/a/x/b/z", true),
        ("/*path/x/*tail/z", "/a/y/b/z", false),
        ("/a/:left.json", "/a/:right.xml", false),
        ("/a/pre:id", "/a/:id.post", true),
        ("/a/pre:id", "/a/other:id", false),
        ("/a/a:id-b", "/a/a:other-c", false),
        ("/a/:id", "/a/", false),
        ("/a/:id-x", "/a/-x", false),
        ("/a/:id-x", "/a/1-x", true),
    ];
    for (a, b, expected) in cases {
        assert_eq!(D::pathsCanOverlap(a, b), expected, "{a} vs {b}");
        assert_eq!(D::pathsCanOverlap(b, a), expected, "{b} vs {a}");
    }
}
#[test]
fn pattern_intersection_agrees_with_exhaustive_small_language() {
    // Finite witness oracle: these patterns have bounded shortest witnesses over a,b,x.
    let patterns = [
        "/",
        "/a",
        "/b",
        "/:p",
        "/a:p",
        "/:p-a",
        "/a:p-b",
        "/b:p-a",
        "/a/:p",
        "/a/*p",
        "/a/*p/b",
        "/b/*p/a",
        "/a{/:p}",
        "/a{/*p}/b",
    ];
    let segs = [
        "a", "b", "x", "aa", "ab", "ba", "bb", "a-b", "b-a", "aa-a", "aa-b", "bb-a", "ab-a",
    ];
    let mut candidates = vec!["/".to_owned()];
    for a in segs {
        candidates.push(format!("/{a}"));
        for b in segs {
            candidates.push(format!("/{a}/{b}"));
            for c in ["a", "b", "x"] {
                candidates.push(format!("/{a}/{b}/{c}"));
            }
        }
    }
    let compiled = patterns.map(|p| RoutePattern::compile(p).unwrap());
    let accepted = compiled
        .iter()
        .map(|p| {
            candidates
                .iter()
                .map(|c| p.matches(c, true).unwrap().is_some())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    for (i, a) in patterns.iter().enumerate() {
        for (j, b) in patterns.iter().enumerate() {
            let oracle = accepted[i].iter().zip(&accepted[j]).any(|(a, b)| *a && *b);
            assert_eq!(D::pathsCanOverlap(a, b), oracle, "{a} vs {b}");
        }
    }
}
#[test]
fn invalid_encoding_only_errors_for_structurally_matched_route() {
    let p = RoutePattern::compile("/:id/edit").unwrap();
    assert!(p.matches("/%ZZ/view", true).unwrap().is_none());
    assert!(p.matches("/%ZZ/edit", true).is_err());
    let p = RoutePattern::compile("/files/*path/edit").unwrap();
    assert!(p.matches("/files/%ZZ/view", true).unwrap().is_none());
    assert!(p.matches("/files/%ZZ/edit", true).is_err());
    let p = RoutePattern::compile("/prefix/:id.:ext").unwrap();
    assert_eq!(
        p.matches("/prefix/%E1%BA%BF.txt", true).unwrap().unwrap()["id"],
        HttpValue::from("ế")
    );
}
#[test]
fn host_conflict_matches_case_insensitive_and_parameterized_host_language() {
    use crate::{
        injector::instance_wrapper::Instance,
        router::{
            interfaces::{
                resolved_route_interface::ResolvedRoute,
                route_conflict_interface::RouteConflictKind,
            },
            router_execution_context::HandlerMetadata,
        },
    };
    use std::sync::Arc;
    let route = |host: &str| {
        let mut route = ResolvedRoute::new(
            "GET",
            "/same",
            HandlerMetadata::new(
                "host",
                Arc::new(|_, _, _, _| Box::pin(async { Ok(Arc::new(0u8) as Instance) })),
            ),
        )
        .unwrap();
        route.host = Some(host.into());
        route
    };
    for (a, b) in [
        ("Example.TEST", "example.test"),
        (":one.example.test", ":two.example.test"),
        ("[0:0:0:0:0:0:0:1]", "[::1]"),
    ] {
        let conflicts = D::detect(&[route(a), route(b)], None, true);
        assert_eq!(conflicts.len(), 1, "{a} vs {b}");
        assert_eq!(conflicts[0].kind, RouteConflictKind::Duplicate);
    }
    assert!(
        D::detect(
            &[route(":one.example.test"), route(":two.example.org")],
            None,
            true
        )
        .is_empty()
    );
}
