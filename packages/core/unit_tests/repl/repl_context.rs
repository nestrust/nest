use crate::{
    repl::repl_context::ScopeEntry, unit_tests::support::executor::block_on,
    unit_tests::support::repl::server,
};
#[test]
fn context_exposes_registered_modules_tokens_commands() {
    let mut s = server();
    let ctx = &s.context;
    assert_eq!(ctx.debugRegistry.len(), 3);
    assert!(ctx.nativeFunctions.contains_key("$"));
    assert!(ctx.nativeFunctions.contains_key("methods"));
    assert!(
        ctx.globalScope
            .values()
            .any(|x| matches!(x, ScopeEntry::Module(_)))
    );
    assert!(ctx.token("Service").is_ok());
    assert!(ctx.token("missing").is_err());
    assert!(ctx.moduleKey("ModuleA").is_ok());
    s.reset();
    assert!(s.scope.contains_key("help"));
    block_on(s.close()).unwrap();
}

#[test]
fn removed_module_is_not_selectable_from_old_completion_registry() {
    let s = server();
    let key = s.context.moduleKey("ModuleA").unwrap();
    let module = s.context.app.container().getModuleByKey(&key).unwrap();
    assert_eq!(s.context.moduleKey(module.name()).unwrap(), key);
    s.context.app.container().removeModules(&[module]);
    assert!(s.context.moduleKey("ModuleA").is_err());
    assert!(s.context.moduleKey(&key).is_err());
    block_on(s.close()).unwrap();
}

#[test]
fn command_names_and_writer_contract() {
    let s = server();
    for name in ["debug", "get", "help", "methods", "resolve", "select"] {
        assert_eq!(s.context.nativeFunctions[name].fnDefinition().name, name);
    }
    assert_eq!(s.context.nativeFunctions["$"].fnDefinition().name, "get");
    let mut output = Vec::new();
    crate::repl::repl_context::ReplContext::writeTo(&mut output, "native output").unwrap();
    assert_eq!(output, b"native output");
    block_on(s.close()).unwrap();
}
