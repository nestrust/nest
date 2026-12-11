use super::*;

#[test]
fn <%= snake(name) %>_is_defined() {
    let _name = stringify!(<%= classify(name) %>);
    assert!(!_name.is_empty());
}
