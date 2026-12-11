/// ECMAScript whitespace set used by the upstream stringCleaner regular expression.
pub fn stringCleaner(value: &str) -> String {
    value.chars().filter(|c| !matches!(c,'\u{0009}'..='\u{000D}'|'\u{0020}'|'\u{00A0}'|'\u{1680}'|'\u{2000}'..='\u{200A}'|'\u{2028}'|'\u{2029}'|'\u{202F}'|'\u{205F}'|'\u{3000}'|'\u{FEFF}')).collect()
}
#[test]
fn string_cleaner_matches_js_whitespace() {
    assert_eq!(
        stringCleaner(" a\n\tb\u{FEFF}\u{00A0}c\u{0085}"),
        "abc\u{0085}"
    );
    assert_eq!(stringCleaner(""), "");
}
