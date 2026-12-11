use crate::{
    unit_tests::support::executor::block_on,
    unit_tests::support::repl::{server, text},
};
#[test]
fn help_lists_functions_and_signature() {
    let mut s = server();
    let help = text(block_on(s.execute("help()")).unwrap());
    for name in ["debug", "get", "resolve", "select", "methods", "help", "$"] {
        assert!(help.contains(&format!("{name} -")));
    }
    let get = text(block_on(s.execute("get.help")).unwrap());
    assert!(get.contains("get(token: InjectionToken)"));
    let alias = text(block_on(s.execute("$.help")).unwrap());
    assert!(alias.contains("$(token: InjectionToken)"));
    assert!(block_on(s.execute("missing.help")).is_err());
    block_on(s.close()).unwrap();
}
