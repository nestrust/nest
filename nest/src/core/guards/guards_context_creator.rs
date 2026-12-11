//! Source: nestjs-upstream/packages/core/guards/guards-context-creator.ts.

use std::collections::HashMap;

use crate::core::injector::{ContextId, STATIC_CONTEXT};
use crate::core::metadata::{ControllerMetadata, InjectionToken, ModuleId, RouteMetadata};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GuardsContextCreator {
    module_context: Option<ModuleId>,
    injectables: HashMap<ModuleId, HashMap<InjectionToken, GuardInstanceWrapper>>,
    global_guards: Vec<GuardInstanceMetadata>,
    global_request_guards: Vec<GuardInstanceWrapper>,
}

impl GuardsContextCreator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create(
        &self,
        controller: Option<&ControllerMetadata>,
        route: Option<&RouteMetadata>,
    ) -> Vec<crate::core::metadata::InjectionToken> {
        let mut guards = controller
            .map(|controller| controller.enhancers.guards.clone())
            .unwrap_or_default();
        if let Some(route) = route {
            guards.extend(route.enhancers.guards.clone());
        }
        guards
    }

    pub fn create_for_module(
        &mut self,
        controller: Option<&ControllerMetadata>,
        route: Option<&RouteMetadata>,
        module: ModuleId,
        _context_id: ContextId,
        _inquirer_id: Option<&str>,
    ) -> Vec<InjectionToken> {
        self.module_context = Some(module);
        self.create(controller, route)
    }

    pub fn set_module_context(&mut self, module: ModuleId) {
        self.module_context = Some(module);
    }

    pub fn add_injectable(
        &mut self,
        module: ModuleId,
        token: InjectionToken,
        instance: GuardInstanceMetadata,
    ) {
        self.injectables
            .entry(module)
            .or_default()
            .insert(token.clone(), GuardInstanceWrapper::new(token, instance));
    }

    pub fn add_scoped_injectable(
        &mut self,
        module: ModuleId,
        token: InjectionToken,
        context_id: ContextId,
        inquirer_id: Option<impl Into<String>>,
        instance: GuardInstanceMetadata,
    ) {
        let wrapper = self
            .injectables
            .entry(module)
            .or_default()
            .entry(token.clone())
            .or_insert_with(|| GuardInstanceWrapper::new(token.clone(), instance.clone()));
        wrapper.add_scoped_instance(context_id, inquirer_id, instance);
    }

    pub fn add_global_guard(&mut self, guard: GuardInstanceMetadata) {
        self.global_guards.push(guard);
    }

    pub fn add_global_request_guard(&mut self, wrapper: GuardInstanceWrapper) {
        self.global_request_guards.push(wrapper);
    }

    pub fn create_concrete_context(
        &self,
        metadata: &[GuardProviderMetadata],
        context_id: ContextId,
        inquirer_id: Option<&str>,
    ) -> Vec<GuardInstanceMetadata> {
        if metadata.is_empty() {
            return Vec::new();
        }

        metadata
            .iter()
            .filter(|guard| guard.has_name_or_can_activate())
            .filter_map(|guard| self.get_guard_instance(guard, context_id, inquirer_id))
            .filter(|guard| guard.can_activate)
            .collect()
    }

    pub fn get_guard_instance(
        &self,
        metatype: &GuardProviderMetadata,
        context_id: ContextId,
        inquirer_id: Option<&str>,
    ) -> Option<GuardInstanceMetadata> {
        match metatype {
            GuardProviderMetadata::Instance(instance) => Some(instance.clone()),
            GuardProviderMetadata::Metatype(token) => {
                let instance_wrapper = self.get_instance_by_metatype(token)?;
                instance_wrapper
                    .get_instance_by_context_id(context_id, inquirer_id)
                    .cloned()
            }
            GuardProviderMetadata::Invalid => None,
        }
    }

    pub fn get_instance_by_metatype(
        &self,
        metatype: &InjectionToken,
    ) -> Option<&GuardInstanceWrapper> {
        let module_context = self.module_context.as_ref()?;
        self.injectables.get(module_context)?.get(metatype)
    }

    pub fn get_global_metadata(
        &self,
        context_id: ContextId,
        inquirer_id: Option<&str>,
    ) -> Vec<GuardInstanceMetadata> {
        if context_id == STATIC_CONTEXT && inquirer_id.is_none() {
            return self.global_guards.clone();
        }

        let scoped_guards = self.global_request_guards.iter().filter_map(|wrapper| {
            wrapper
                .get_instance_by_context_id(context_id, inquirer_id)
                .cloned()
        });

        self.global_guards
            .iter()
            .cloned()
            .chain(scoped_guards)
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuardProviderMetadata {
    Instance(GuardInstanceMetadata),
    Metatype(InjectionToken),
    Invalid,
}

impl GuardProviderMetadata {
    fn has_name_or_can_activate(&self) -> bool {
        match self {
            Self::Instance(instance) => instance.can_activate,
            Self::Metatype(token) => !token.label().is_empty(),
            Self::Invalid => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardInstanceMetadata {
    pub token: InjectionToken,
    pub can_activate: bool,
}

impl GuardInstanceMetadata {
    pub fn new(token: InjectionToken) -> Self {
        Self {
            token,
            can_activate: true,
        }
    }

    pub fn without_can_activate(token: InjectionToken) -> Self {
        Self {
            token,
            can_activate: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardInstanceWrapper {
    pub token: InjectionToken,
    instance: GuardInstanceMetadata,
    scoped_instances: HashMap<(u64, Option<String>), GuardInstanceMetadata>,
}

impl GuardInstanceWrapper {
    pub fn new(token: InjectionToken, instance: GuardInstanceMetadata) -> Self {
        Self {
            token,
            instance,
            scoped_instances: HashMap::new(),
        }
    }

    pub fn add_scoped_instance(
        &mut self,
        context_id: ContextId,
        inquirer_id: Option<impl Into<String>>,
        instance: GuardInstanceMetadata,
    ) {
        self.scoped_instances
            .insert((context_id.id, inquirer_id.map(Into::into)), instance);
    }

    pub fn get_instance_by_context_id(
        &self,
        context_id: ContextId,
        inquirer_id: Option<&str>,
    ) -> Option<&GuardInstanceMetadata> {
        self.scoped_instances
            .get(&(context_id.id, inquirer_id.map(str::to_owned)))
            .or_else(|| {
                (context_id == STATIC_CONTEXT && inquirer_id.is_none()).then_some(&self.instance)
            })
            .or(Some(&self.instance))
    }
}
