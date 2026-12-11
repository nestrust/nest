use nest::core::metadata::{InjectionToken, ModuleId, ProviderScope, RequestMethod};

struct AuthGuard;
struct MethodGuard;
struct CatsController;

#[nest::Controller("cats", guards = [AuthGuard], version = "1")]
#[UseGuards(AuthGuard)]
impl CatsController {
    #[Get("")]
    #[UseGuards(MethodGuard)]
    #[HttpCode(200)]
    pub async fn find_all() {}

    #[Post(":id")]
    #[Header("cache-control", "no-store")]
    pub async fn create() {}
}

#[nest::Injectable(scope = Request, dependencies = [ConfigService])]
struct CatsService;
struct ConfigService;

#[nest::Module(
    imports = [OtherModule],
    providers = [CatsService],
    controllers = [CatsController],
    exports = [CatsService],
    global
)]
struct CatsModule;

struct OtherModule;

#[test]
fn controller_macro_generates_controller_and_routes_metadata() {
    let controller = CatsController::controller();
    assert_eq!(controller.base_path, "cats");
    assert_eq!(controller.version.as_deref(), Some("1"));
    assert_eq!(
        controller.enhancers.guards,
        vec![
            InjectionToken::of::<AuthGuard>(),
            InjectionToken::of::<AuthGuard>()
        ]
    );

    let routes = CatsController::routes_metadata();
    assert_eq!(routes.len(), 2);
    assert_eq!(routes[0].method, RequestMethod::Get);
    assert_eq!(routes[0].status, Some(200));
    assert_eq!(
        routes[0].enhancers.guards,
        vec![InjectionToken::of::<MethodGuard>()]
    );
    assert_eq!(routes[1].method, RequestMethod::Post);
    assert_eq!(routes[1].headers[0].name, "cache-control");
}

#[test]
fn injectable_and_module_macros_generate_nest_metadata() {
    let provider = CatsService::provider();
    assert_eq!(provider.scope, ProviderScope::Request);
    assert_eq!(
        provider.dependencies[0].token,
        InjectionToken::of::<ConfigService>()
    );

    let module = CatsModule::metadata();
    assert!(module.global);
    assert_eq!(module.id, ModuleId::of::<CatsModule>());
    assert_eq!(module.imports, vec![ModuleId::of::<OtherModule>()]);
    assert_eq!(
        module.providers[0].token,
        InjectionToken::of::<CatsService>()
    );
    assert_eq!(
        module.controllers[0].token,
        InjectionToken::of::<CatsController>()
    );
    assert_eq!(module.exports, vec![InjectionToken::of::<CatsService>()]);
}
