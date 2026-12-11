use crate::router::route_specificity_sorter::RouteSpecificitySorter as S;
#[test]
fn specific_paths_before_generic_stable_ties() {
    let routes = vec![
        "/users/*path",
        "/users/:id",
        "/users/:name",
        "/users/v:id",
        "/users",
        "/users/me",
    ];
    assert_eq!(
        S::sort(&routes, |s| s),
        vec![
            "/users/me",
            "/users",
            "/users/v:id",
            "/users/:id",
            "/users/:name",
            "/users/*path"
        ]
    );
}

#[test]
fn upstream_specificity_order_across_segments_and_optional_groups() {
    let pairs = [
        ("/users/me", "/users/:userId"),
        ("/users/:userId", "/users/*rest"),
        ("/users/:userId", "/users/{*rest}"),
        ("/users/me/:resource", "/users/:userId/orders"),
        ("/users/me", "/users"),
        ("/", "/{*path}"),
        ("/api", "/api{/*path}"),
        ("/users", "/users{/:userId}"),
        ("/files", "/files/{*path}"),
        ("/report", "/report{.:format}"),
        ("/v1/items", "/v:version/items"),
        ("/files/:name.:ext", "/files/:fileId"),
        ("/files/*rest/:action", "/files/*rest"),
    ];
    for (specific, generic) in pairs {
        assert_eq!(
            S::sort(&[generic, specific], |path| path),
            [specific, generic]
        );
    }
    let param = "/users/:id";
    let suffix = "/users/:id{.:format}";
    for order in [[param, suffix], [suffix, param]] {
        assert_eq!(S::sort(&order, |path| path), order);
    }
    let input = ["/users/{*path}", "/users/:userId", "/users/me", "/users"];
    assert_eq!(
        S::sort(&input, |path| path),
        ["/users/me", "/users", "/users/:userId", "/users/{*path}"],
    );
}

#[test]
fn specificity_sort_preserves_order_and_shared_route_identity() {
    use std::sync::Arc;
    let first = Arc::new("/users/:userId");
    let second = Arc::new("/users/me");
    let input = [first.clone(), second.clone()];
    let output = S::sort(&input, |path| path);
    assert!(Arc::ptr_eq(&output[0], &second));
    assert!(Arc::ptr_eq(&output[1], &first));
    assert!(Arc::ptr_eq(&input[0], &first));
    assert!(Arc::ptr_eq(&input[1], &second));

    let stable = ["/users/me", "/orders/list", "/items/all"];
    assert_eq!(S::sort(&stable, |path| path), stable);
    assert!(S::sort::<&str>(&[], |path| path).is_empty());
    assert_eq!(S::sort(&["/users/me"], |path| path), ["/users/me"]);
}
