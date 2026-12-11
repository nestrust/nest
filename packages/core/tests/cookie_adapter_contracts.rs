//! Exact header and validation contracts from the upstream cookie adapter specs.
use nest_core::adapters::{
    AbstractHttpAdapter, HttpRequest, HttpResponse, HttpValue, MemoryHttpAdapter, ResponseRef,
};
use nest_core::helpers::cookies::{
    cookie_signer::CookieSigner,
    parse_cookie_header::parseCookieHeader,
    request_cookies::*,
    serialize_cookie::{CookieSerializeOptions as Options, serializeCookie},
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};
fn response() -> ResponseRef {
    Arc::new(Mutex::new(HttpResponse::default()))
}

#[test]
fn set_cookie_appends_separate_headers_and_uses_rotation_signer() {
    let a = MemoryHttpAdapter;
    let r = response();
    a.setCookie(&r, "a", "1", &Options::default(), None)
        .unwrap();
    a.setCookie(
        &r,
        "b",
        "2",
        &Options {
            httpOnly: true,
            ..Default::default()
        },
        None,
    )
    .unwrap();
    assert_eq!(
        a.getHeader(&r, "Set-Cookie").unwrap(),
        ["a=1; Path=/", "b=2; Path=/; HttpOnly"]
    );
    let signer = CookieSigner::new(vec!["new".into(), "old".into()]).unwrap();
    a.setCookie(
        &r,
        "uid",
        "42",
        &Options {
            signed: true,
            ..Default::default()
        },
        Some(&signer),
    )
    .unwrap();
    let headers = a.getHeader(&r, "Set-Cookie").unwrap();
    let pair = headers[2].split(';').next().unwrap();
    let cookies = parseCookieHeader(Some(&[pair]));
    let value = &cookies["uid"];
    assert!(value.starts_with("s:42."));
    assert_eq!(signer.unsign(value).unwrap().as_deref(), Some("42"));
    assert_eq!(
        CookieSigner::new("new")
            .unwrap()
            .unsign(value)
            .unwrap()
            .as_deref(),
        Some("42")
    );
    assert!(
        a.setCookie(
            &r,
            "uid",
            "42",
            &Options {
                signed: true,
                ..Default::default()
            },
            None
        )
        .unwrap_err()
        .contains("no cookie secret is configured")
    );
    assert_eq!(a.getHeader(&r, "Set-Cookie").unwrap(), headers);
}

#[test]
fn set_cookie_rejects_invalid_headers_without_partial_write_and_encodes_value() {
    let a = MemoryHttpAdapter;
    let r = response();
    for (name, options) in [
        ("a\r\nX-Injected", Options::default()),
        (
            "a",
            Options {
                path: Some("/; Domain=evil.com".into()),
                ..Default::default()
            },
        ),
        (
            "a",
            Options {
                domain: Some("x.com\r\nX: y".into()),
                ..Default::default()
            },
        ),
        (
            "a",
            Options {
                sameSite: Some("none".into()),
                ..Default::default()
            },
        ),
        (
            "a",
            Options {
                partitioned: true,
                ..Default::default()
            },
        ),
    ] {
        assert!(a.setCookie(&r, name, "v", &options, None).is_err());
    }
    assert!(a.getHeader(&r, "Set-Cookie").is_none());
    a.setCookie(
        &r,
        "a",
        "v",
        &Options {
            sameSite: Some("none".into()),
            partitioned: true,
            secure: true,
            ..Default::default()
        },
        None,
    )
    .unwrap();
    a.setCookie(
        &r,
        "a",
        "v\r\nX-Injected: 1; Domain=evil",
        &Options::default(),
        None,
    )
    .unwrap();
    assert_eq!(
        a.getHeader(&r, "Set-Cookie").unwrap(),
        [
            "a=v; Path=/; Secure; Partitioned; SameSite=None",
            "a=v%0D%0AX-Injected%3A%201%3B%20Domain%3Devil; Path=/"
        ]
    );
}

#[test]
fn clear_cookie_overrides_age_expiry_and_signature_but_preserves_scope() {
    let a = MemoryHttpAdapter;
    let r = response();
    a.clearCookie(&r, "sid", &Options::default()).unwrap();
    a.clearCookie(
        &r,
        "sid",
        &Options {
            path: Some("/app".into()),
            domain: Some("example.com".into()),
            maxAge: Some(1000),
            expires: Some(1_893_456_000),
            signed: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        a.getHeader(&r, "Set-Cookie").unwrap(),
        [
            "sid=; Path=/; Max-Age=0; Expires=Thu, 01 Jan 1970 00:00:00 GMT",
            "sid=; Path=/app; Domain=example.com; Max-Age=0; Expires=Thu, 01 Jan 1970 00:00:00 GMT"
        ]
    );
}

#[test]
fn cookie_serializer_matches_upstream_attributes_and_rejects_invalid_options() {
    assert_eq!(
        serializeCookie("a", "b", &Options::default()).unwrap(),
        "a=b; Path=/"
    );
    assert_eq!(
        serializeCookie("a", "x y;z\r\n=é", &Options::default()).unwrap(),
        "a=x%20y%3Bz%0D%0A%3D%C3%A9; Path=/"
    );
    assert_eq!(
        serializeCookie(
            "sid",
            "v",
            &Options {
                path: Some("/app".into()),
                domain: Some(".example.com".into()),
                maxAge: Some(3600),
                expires: Some(1_893_456_000),
                httpOnly: true,
                secure: true,
                partitioned: true,
                priority: Some("high".into()),
                sameSite: Some("lax".into()),
                ..Default::default()
            }
        )
        .unwrap(),
        "sid=v; Path=/app; Domain=.example.com; Max-Age=3600; Expires=Tue, 01 Jan 2030 00:00:00 GMT; HttpOnly; Secure; Partitioned; Priority=High; SameSite=Lax"
    );
    assert_eq!(
        serializeCookie(
            "a",
            "b",
            &Options {
                sameSite: Some("STRICT".into()),
                priority: Some("Low".into()),
                ..Default::default()
            }
        )
        .unwrap(),
        "a=b; Path=/; Priority=Low; SameSite=Strict"
    );
    assert_eq!(
        serializeCookie(
            "a",
            "b",
            &Options {
                sameSite: Some("none".into()),
                secure: true,
                ..Default::default()
            }
        )
        .unwrap(),
        "a=b; Path=/; Secure; SameSite=None"
    );
    for name in [
        "",
        "a b",
        "a;b",
        "a=b",
        "a\r\nSet-Cookie: x",
        "a,b",
        "é",
        "(a)",
    ] {
        assert!(serializeCookie(name, "v", &Options::default()).is_err());
    }
    for path in ["/a;b", "/a\r\nSet-Cookie: x=y", "/a\nb", "/é", "/\0"] {
        assert!(
            serializeCookie(
                "a",
                "b",
                &Options {
                    path: Some(path.into()),
                    ..Default::default()
                }
            )
            .is_err()
        );
    }
    for domain in [
        "example.com; HttpOnly",
        "example.com\r\n",
        "exa mple.com",
        "-example.com",
        "example..com",
        "",
    ] {
        assert!(
            serializeCookie(
                "a",
                "b",
                &Options {
                    domain: Some(domain.into()),
                    ..Default::default()
                }
            )
            .is_err()
        );
    }
    for domain in ["localhost", "sub.example.com", "127.0.0.1"] {
        assert!(
            serializeCookie(
                "a",
                "b",
                &Options {
                    domain: Some(domain.into()),
                    ..Default::default()
                }
            )
            .unwrap()
            .contains(&format!("; Domain={domain}"))
        );
    }
    for age in [i64::MAX, i64::MIN, 9_007_199_254_740_992] {
        assert!(
            serializeCookie(
                "a",
                "b",
                &Options {
                    maxAge: Some(age),
                    ..Default::default()
                }
            )
            .is_err()
        );
    }
    assert!(
        serializeCookie(
            "a",
            "b",
            &Options {
                maxAge: Some(0),
                ..Default::default()
            }
        )
        .unwrap()
        .contains("; Max-Age=0")
    );
    assert!(
        serializeCookie(
            "a",
            "b",
            &Options {
                expires: Some(i64::MAX),
                ..Default::default()
            }
        )
        .is_err()
    );
    for value in [
        "Lax; Domain=evil",
        "urgent",
        "constructor",
        "toString",
        "__proto__",
        "hasOwnProperty",
    ] {
        assert!(
            serializeCookie(
                "a",
                "b",
                &Options {
                    sameSite: Some(value.into()),
                    secure: true,
                    ..Default::default()
                }
            )
            .is_err()
        );
        assert!(
            serializeCookie(
                "a",
                "b",
                &Options {
                    priority: Some(value.into()),
                    ..Default::default()
                }
            )
            .is_err()
        );
    }
    for same_site in ["none", "NONE"] {
        assert!(
            serializeCookie(
                "a",
                "b",
                &Options {
                    sameSite: Some(same_site.into()),
                    ..Default::default()
                }
            )
            .is_err()
        );
    }
    assert_eq!(
        serializeCookie(
            "a",
            "b",
            &Options {
                sameSite: Some("lax".into()),
                ..Default::default()
            }
        )
        .unwrap(),
        "a=b; Path=/; SameSite=Lax"
    );
    assert!(
        serializeCookie(
            "a",
            "b",
            &Options {
                partitioned: true,
                ..Default::default()
            }
        )
        .is_err()
    );
    assert_eq!(
        serializeCookie(
            "a",
            "b",
            &Options {
                partitioned: true,
                secure: true,
                ..Default::default()
            }
        )
        .unwrap(),
        "a=b; Path=/; Secure; Partitioned"
    );
}

#[test]
fn all_unicode_scalars_encode_to_valid_cookie_octets_and_round_trip() {
    let value: String = (0..=0x10ffff).filter_map(char::from_u32).collect();
    let header = serializeCookie("a", &value, &Options::default()).unwrap();
    let pair = header.split(';').next().unwrap();
    let encoded = pair.strip_prefix("a=").unwrap();
    assert!(
        encoded
            .bytes()
            .all(|b| matches!(b, 0x21 | 0x23..=0x2b | 0x2d..=0x3a | 0x3c..=0x5b | 0x5d..=0x7e))
    );
    assert_eq!(parseCookieHeader(Some(&[pair]))["a"], value);
}

#[test]
fn empty_request_and_explicit_cookie_dictionary_do_not_read_inherited_members() {
    let mut req = HttpRequest::new("GET", "/");
    assert!(getRequestCookies(&req).is_empty());
    assert_eq!(getRequestCookie(&req, "missing"), None);
    assert!(CookieSigner::new("").is_err());
    req.cookies = Some(BTreeMap::from([("a".into(), "1".into())]));
    assert_eq!(getRequestCookie(&req, "a"), Some("1"));
    for name in ["constructor", "toString", "__proto__"] {
        assert_eq!(getRequestCookie(&req, name), None);
    }
    req.signedCookies = Some(BTreeMap::from([
        ("uid".into(), HttpValue::from("42")),
        ("invalid".into(), HttpValue::Bool(false)),
    ]));
    assert_eq!(
        getRequestSignedCookie(&req, "uid", None).unwrap(),
        Some(HttpValue::from("42"))
    );
    assert_eq!(getRequestSignedCookie(&req, "invalid", None).unwrap(), None);
}
