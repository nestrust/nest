use super::super::{
    repl_context::ReplContext,
    repl_function::{ReplFunction, one_arg},
    repl_interfaces::*,
};
use crate::{
    injector::instance_wrapper::{InjectionToken, Instance},
    metadata_scanner::{MetadataScanner, PropertyDescriptor, PropertyKind, Prototype},
    services::reflector_service::{MetadataTarget, MetadataValue, Reflector},
};
use std::sync::Arc;
pub const NATIVE_METHODS_METADATA: &str = "nest:native:public-methods";
pub struct MethodsReplFn;
impl MethodsReplFn {
    fn getMethodsHost(
        reflector: &Reflector,
        token: InjectionToken,
    ) -> Result<Arc<Prototype>, String> {
        let target = MetadataTarget {
            token,
            method: None,
        };
        let Some(MetadataValue::Array(methods)) = reflector.get(NATIVE_METHODS_METADATA, &target)
        else {
            return Err("native method metadata unavailable; annotate the impl with Injectable/Controller or register method descriptors".into());
        };
        let properties = methods
            .into_iter()
            .filter_map(|v| match v {
                MetadataValue::String(name) => Some(PropertyDescriptor {
                    name,
                    kind: PropertyKind::Method,
                }),
                _ => None,
            })
            .collect();
        Ok(Arc::new(Prototype {
            properties,
            parent: None,
        }))
    }
    fn getClassTokenMethodsHost(
        ctx: &ReplContext,
        token: &InjectionToken,
        reflector: &Reflector,
    ) -> Result<Arc<Prototype>, String> {
        let instance: Option<Instance> = ctx
            .app
            .get(token, ctx.localOptions(token))
            .ok()
            .and_then(|r| r.one().ok());
        if let Some(value) = instance {
            let runtime = crate::helpers::class_ref_registry::getClassRef(&value);
            return Self::getMethodsHost(reflector, InjectionToken::Type(runtime))
                .or_else(|_| Self::getMethodsHost(reflector, token.clone()));
        }
        Self::getMethodsHost(reflector, token.clone())
    }
}
impl ReplFunction for MethodsReplFn {
    fn fnDefinition(&self) -> ReplFnDefinition {
        ReplFnDefinition::new(
            "methods",
            "Display public methods recorded in native metadata on a provider or controller.",
            "(token: InjectionToken) => void",
            &[],
        )
    }
    fn action<'a>(&'a self, ctx: &'a ReplContext, args: &'a [String]) -> ReplFuture<'a> {
        Box::pin(async move {
            let token = ctx.token(one_arg(args)?)?;
            let reflector = ctx
                .app
                .get(&InjectionToken::of::<Reflector>(), None)?
                .one()?
                .downcast::<Reflector>()
                .map_err(|_| "invalid reflector")?;
            let proto = Self::getClassTokenMethodsHost(ctx, &token, &reflector)?;
            let methods = MetadataScanner::new().getAllMethodNames(Some(&proto));
            Ok(ReplValue::Text(format!(
                "\nMethods:\n{}\n",
                methods
                    .iter()
                    .map(|name| format!(" ◻ {name}\n"))
                    .collect::<String>()
            )))
        })
    }
}
