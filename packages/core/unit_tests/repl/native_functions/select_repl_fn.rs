use crate::{
    unit_tests::support::executor::block_on,
    unit_tests::support::repl::{instance, server},
};
#[test]
fn select_disambiguates_same_token_in_two_modules() {
    let mut s = server();
    block_on(s.execute("select(ModuleA)")).unwrap();
    let a = instance(block_on(s.execute("get(\"SHARED\")")).unwrap());
    assert_eq!(*a.downcast::<i64>().unwrap(), 1);
    block_on(s.execute("select(ModuleB)")).unwrap();
    let b = instance(block_on(s.execute("get(\"SHARED\")")).unwrap());
    assert_eq!(*b.downcast::<i64>().unwrap(), 2);
    assert!(block_on(s.execute("select(Missing)")).is_err());
    block_on(s.close()).unwrap();
}
