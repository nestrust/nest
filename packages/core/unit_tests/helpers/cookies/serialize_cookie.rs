use crate::helpers::cookies::serialize_cookie::*;
#[test]
fn serialization_order_and_utf8_encoding() {
    let options = CookieSerializeOptions {
        domain: Some(".example.com".into()),
        maxAge: Some(10),
        expires: Some(0),
        httpOnly: true,
        secure: true,
        partitioned: true,
        priority: Some("high".into()),
        sameSite: Some("none".into()),
        ..Default::default()
    };
    assert_eq!(
        serializeCookie("session", "a b;é", &options).unwrap(),
        "session=a%20b%3B%C3%A9; Path=/; Domain=.example.com; Max-Age=10; Expires=Thu, 01 Jan 1970 00:00:00 GMT; HttpOnly; Secure; Partitioned; Priority=High; SameSite=None"
    );
}
#[test]
fn rejects_invalid_cookie_names_paths_and_security_options() {
    for n in ["", "a b", "a;", "a\n"] {
        assert!(serializeCookie(n, "x", &Default::default()).is_err());
    }
    for opt in [
        CookieSerializeOptions {
            path: Some("/; Secure".into()),
            ..Default::default()
        },
        CookieSerializeOptions {
            domain: Some("evil.com\n".into()),
            ..Default::default()
        },
        CookieSerializeOptions {
            sameSite: Some("none".into()),
            ..Default::default()
        },
        CookieSerializeOptions {
            partitioned: true,
            ..Default::default()
        },
        CookieSerializeOptions {
            expires: Some(i64::MAX),
            ..Default::default()
        },
    ] {
        assert!(serializeCookie("name", "value", &opt).is_err());
    }
}
#[test]
fn expiry_handles_leap_day_and_negative_epoch() {
    let mut opt = CookieSerializeOptions {
        expires: Some(951782400),
        ..Default::default()
    };
    assert!(
        serializeCookie("x", "y", &opt)
            .unwrap()
            .contains("Tue, 29 Feb 2000 00:00:00 GMT")
    );
    opt.expires = Some(-1);
    assert!(
        serializeCookie("x", "y", &opt)
            .unwrap()
            .contains("Wed, 31 Dec 1969 23:59:59 GMT")
    );
}
