use crate::helpers::cookies::parse_cookie_header::parseCookieHeader;
#[test]
fn missing_and_empty() {
    assert!(parseCookieHeader(None).is_empty());
    assert!(parseCookieHeader(Some(&[""])).is_empty());
}
#[test]
fn separators_tabs_and_first_equals() {
    let c = parseCookieHeader(Some(&[" a = 1 ;\tb\t= 2; q=a=b; t=abc=="]));
    assert_eq!(c["a"], "1");
    assert_eq!(c["b"], "2");
    assert_eq!(c["q"], "a=b");
    assert_eq!(c["t"], "abc==");
    assert_eq!(c.len(), 4);
}
#[test]
fn first_cookie_wins() {
    assert_eq!(
        parseCookieHeader(Some(&["id=first;id=second", "id=third"]))["id"],
        "first"
    );
}
#[test]
fn only_ascii_whitespace() {
    for ch in ['\u{a0}', '\u{b}', '\u{c}', '\u{feff}', '\u{2028}'] {
        let h = format!("{ch}__Host-id=forged; __Host-id=genuine; v={ch}1{ch}");
        let c = parseCookieHeader(Some(&[&h]));
        assert_eq!(c["__Host-id"], "genuine");
        assert_eq!(c[&format!("{ch}__Host-id")], "forged");
        assert_eq!(c["v"], format!("{ch}1{ch}"));
    }
}
#[test]
fn percent_decode_and_fallback() {
    let c = parseCookieHeader(Some(&[
        "v=hello%20world%3B%C3%A9; bad=100%; utf=%E0%A4%A; invalid=%FF; plus=a+b",
    ]));
    assert_eq!(c["v"], "hello world;é");
    assert_eq!(c["bad"], "100%");
    assert_eq!(c["utf"], "%E0%A4%A");
    assert_eq!(c["invalid"], "%FF");
    assert_eq!(c["plus"], "a+b");
}
#[test]
fn quotes_and_empty() {
    let c = parseCookieHeader(Some(&["v=\"quoted\"; single=\";empty=;flag;=ignore"]));
    assert_eq!(c["v"], "quoted");
    assert_eq!(c["single"], "\"");
    assert_eq!(c["empty"], "");
    assert_eq!(c.len(), 3);
}
#[test]
fn dictionary_names_are_plain_keys() {
    let c = parseCookieHeader(Some(&["__proto__=polluted;constructor=ctor;toString=str"]));
    assert_eq!(c["__proto__"], "polluted");
    assert_eq!(c["constructor"], "ctor");
    assert_eq!(c["toString"], "str");
    assert_eq!(c.len(), 3);
    let only = parseCookieHeader(Some(&["a=1"]));
    for key in ["constructor", "__proto__", "toString"] {
        assert!(!only.contains_key(key));
    }
}
#[test]
fn multiple_headers() {
    let c = parseCookieHeader(Some(&["a=1", "b=2"]));
    assert_eq!(c.len(), 2);
    assert_eq!(c["a"], "1");
    assert_eq!(c["b"], "2");
}

#[test]
fn ignores_invalid_pairs_without_affecting_valid_cookie() {
    let c = parseCookieHeader(Some(&["flag; =orphan; a=1;;"]));
    assert_eq!(c.len(), 1);
    assert_eq!(c["a"], "1");
}
