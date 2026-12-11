use crate::{
    adapters::HttpValue,
    helpers::{context_utils::ContextUtils, execution_context_host::ContextArgument},
    injector::instance_wrapper::Instance,
    pipes::params_token_factory::RouteParamtypes,
    router::router_execution_context::{HandlerMetadata, ParamProperties, RouterExecutionContext},
    unit_tests::support::executor::block_on,
};
use std::{any::TypeId, sync::Arc};
fn param(index: usize, kind: RouteParamtypes) -> ParamProperties {
    ParamProperties {
        index,
        kind,
        data: None,
        metatype: None,
        pipes: vec![],
    }
}
fn handler() -> HandlerMetadata {
    HandlerMetadata::new(
        "callback",
        Arc::new(|_, _, _, _| Box::pin(async { Ok(Arc::new(HttpValue::Null) as Instance) })),
    )
}
#[test]
fn get_arguments_length_uses_max_index_and_rejects_duplicate() {
    let params = vec![
        param(0, RouteParamtypes::Request),
        param(4, RouteParamtypes::Body),
    ];
    assert_eq!(ContextUtils::getArgumentsLength(&params).unwrap(), 5);
    assert_eq!(ContextUtils::getArgumentsLength(&[]).unwrap(), 0);
    assert!(ContextUtils::getArgumentsLength(&[params[0].clone(), params[0].clone()]).is_err());
    assert!(ContextUtils::getArgumentsLength(&[param(1024, RouteParamtypes::Body)]).is_err());
}
#[test]
fn create_null_array_and_merge_metatypes() {
    let utils = ContextUtils;
    let values = ContextUtils::createNullArray(3);
    assert!(
        values
            .iter()
            .all(|v| matches!(v.downcast_ref::<HttpValue>(), Some(HttpValue::Null)))
    );
    let params = vec![
        param(0, RouteParamtypes::Request),
        param(2, RouteParamtypes::Body),
    ];
    let types = vec![
        Some(TypeId::of::<String>()),
        None,
        Some(TypeId::of::<u32>()),
    ];
    let merged = utils.mergeParamsMetatypes(&params, Some(&types));
    assert_eq!(merged[1].metatype, types[2]);
    assert_eq!(utils.mergeParamsMetatypes(&params, None)[0].metatype, None);
    let mut metadata = handler();
    metadata.params = merged;
    assert_eq!(utils.reflectCallbackParamtypes(&metadata).unwrap(), types);
    assert_eq!(utils.mapParamType("3:1"), "3");
}
#[test]
fn custom_factory_and_context_factory_preserve_data_and_callback_identity() {
    let utils = ContextUtils;
    let context =
        utils.getContextFactory("rpc", Some(TypeId::of::<u32>()), Some("callback".into()));
    let extractor = utils.getCustomFactory(
        Arc::new(|data, ctx| {
            Box::pin(async move {
                assert_eq!(data.as_deref(), Some("key"));
                assert_eq!(ctx.getType(), "rpc");
                assert_eq!(ctx.getClass(), Some(TypeId::of::<u32>()));
                assert_eq!(ctx.getHandler(), Some("callback"));
                Ok(ctx.getArgByIndex(0).unwrap().clone())
            })
        }),
        Some("key".into()),
        context,
    );
    let value: ContextArgument = Arc::new(77u32);
    assert_eq!(
        *block_on(extractor(vec![value]))
            .unwrap()
            .downcast::<u32>()
            .unwrap(),
        77
    );
}
#[test]
fn validates_custom_factory_and_passthrough_metadata() {
    let utils = ContextUtils;
    let mut metadata = handler();
    metadata.params = vec![
        param(0, RouteParamtypes::Response),
        param(1, RouteParamtypes::Custom),
    ];
    assert!(utils.reflectPassthrough(&metadata));
    metadata.responseHandled = true;
    assert!(!utils.reflectPassthrough(&metadata));
    assert!(RouterExecutionContext::validateMetadata(&metadata).is_err());
    metadata.customParams.insert(
        1,
        Arc::new(|_, _| Box::pin(async { Ok(Arc::new(HttpValue::Null) as Instance) })),
    );
    assert!(RouterExecutionContext::validateMetadata(&metadata).is_ok());
}
