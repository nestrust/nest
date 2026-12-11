use crate::{
    unit_tests::support::executor::block_on,
    unit_tests::support::repl::{server, text},
};
#[test]
fn debug_lists_only_selected_module_when_requested() {
    let mut s = server();
    let output = text(block_on(s.execute("debug(ModuleA)")).unwrap());
    assert!(output.contains("ModuleA"));
    assert!(output.contains("DemoController"));
    assert!(output.contains("Service"));
    assert!(!output.contains("ModuleB:"));
    let all = text(block_on(s.execute("debug()")).unwrap());
    assert!(all.contains("ModuleB"));
    assert!(block_on(s.execute("debug(Unknown)")).is_err());
    block_on(s.close()).unwrap();
}

#[test]
fn debug_uses_live_registry_and_accepts_module_key() {
    let mut s = server();
    let key = s.context.moduleKey("ModuleA").unwrap();
    let a = text(block_on(s.execute("debug(ModuleA)")).unwrap());
    let b = text(block_on(s.execute(&format!("debug('{key}')"))).unwrap());
    assert_eq!(a, b);
    let module = s.context.app.container().getModuleByKey(&key).unwrap();
    s.context.app.container().removeModules(&[module]);
    assert!(block_on(s.execute("debug(ModuleA)")).is_err());
    assert!(!text(block_on(s.execute("debug()")).unwrap()).contains("ModuleA"));
    block_on(s.close()).unwrap();
}
