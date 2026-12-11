//! Source: nestjs-upstream/packages/core/pipes/pipes-context-creator.ts.

use std::collections::HashMap;

use crate::core::injector::{ContextId, STATIC_CONTEXT};
use crate::core::metadata::{ControllerMetadata, InjectionToken, ModuleId, RouteMetadata};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PipesContextCreator {
    module_context: Option<ModuleId>,
    injectables: HashMap<ModuleId, HashMap<InjectionToken, PipeInstanceWrapper>>,
    global_pipes: Vec<PipeInstanceMetadata>,
    global_request_pipes: Vec<PipeInstanceWrapper>,
}

impl PipesContextCreator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create(
        &self,
        controller: Option<&ControllerMetadata>,
        _route: Option<&RouteMetadata>,
    ) -> Vec<crate::core::metadata::InjectionToken> {
        controller
            .map(|controller| controller.enhancers.pipes.clone())
            .unwrap_or_default()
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
        instance: PipeInstanceMetadata,
    ) {
        self.injectables
            .entry(module)
            .or_default()
            .insert(token.clone(), PipeInstanceWrapper::new(token, instance));
    }

    pub fn add_global_pipe(&mut self, pipe: PipeInstanceMetadata) {
        self.global_pipes.push(pipe);
    }

    pub fn add_global_request_pipe(&mut self, wrapper: PipeInstanceWrapper) {
        self.global_request_pipes.push(wrapper);
    }

    pub fn create_concrete_context(
        &self,
        metadata: &[PipeProviderMetadata],
        context_id: ContextId,
        inquirer_id: Option<&str>,
    ) -> Vec<PipeInstanceMetadata> {
        if metadata.is_empty() {
            return Vec::new();
        }

        metadata
            .iter()
            .filter(|pipe| pipe.has_name_or_transform())
            .filter_map(|pipe| self.get_pipe_instance(pipe, context_id, inquirer_id))
            .filter(|pipe| pipe.transform)
            .collect()
    }

    pub fn get_pipe_instance(
        &self,
        pipe: &PipeProviderMetadata,
        context_id: ContextId,
        inquirer_id: Option<&str>,
    ) -> Option<PipeInstanceMetadata> {
        match pipe {
            PipeProviderMetadata::Instance(instance) => Some(instance.clone()),
            PipeProviderMetadata::Metatype(token) => {
                let instance_wrapper = self.get_instance_by_metatype(token)?;
                instance_wrapper
                    .get_instance_by_context_id(context_id, inquirer_id)
                    .cloned()
            }
            PipeProviderMetadata::Invalid => None,
        }
    }

    pub fn get_instance_by_metatype(
        &self,
        metatype: &InjectionToken,
    ) -> Option<&PipeInstanceWrapper> {
        let module_context = self.module_context.as_ref()?;
        self.injectables.get(module_context)?.get(metatype)
    }

    pub fn get_global_metadata(
        &self,
        context_id: ContextId,
        inquirer_id: Option<&str>,
    ) -> Vec<PipeInstanceMetadata> {
        if context_id == STATIC_CONTEXT && inquirer_id.is_none() {
            return self.global_pipes.clone();
        }

        let scoped_pipes = self.global_request_pipes.iter().filter_map(|wrapper| {
            wrapper
                .get_instance_by_context_id(context_id, inquirer_id)
                .cloned()
        });

        self.global_pipes
            .iter()
            .cloned()
            .chain(scoped_pipes)
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PipeProviderMetadata {
    Instance(PipeInstanceMetadata),
    Metatype(InjectionToken),
    Invalid,
}

impl PipeProviderMetadata {
    fn has_name_or_transform(&self) -> bool {
        match self {
            Self::Instance(instance) => instance.transform,
            Self::Metatype(token) => !token.label().is_empty(),
            Self::Invalid => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipeInstanceMetadata {
    pub token: InjectionToken,
    pub transform: bool,
}

impl PipeInstanceMetadata {
    pub fn new(token: InjectionToken) -> Self {
        Self {
            token,
            transform: true,
        }
    }

    pub fn without_transform(token: InjectionToken) -> Self {
        Self {
            token,
            transform: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipeInstanceWrapper {
    pub token: InjectionToken,
    instance: PipeInstanceMetadata,
    scoped_instances: HashMap<(u64, Option<String>), PipeInstanceMetadata>,
}

impl PipeInstanceWrapper {
    pub fn new(token: InjectionToken, instance: PipeInstanceMetadata) -> Self {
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
        instance: PipeInstanceMetadata,
    ) {
        self.scoped_instances
            .insert((context_id.id, inquirer_id.map(Into::into)), instance);
    }

    pub fn get_instance_by_context_id(
        &self,
        context_id: ContextId,
        inquirer_id: Option<&str>,
    ) -> Option<&PipeInstanceMetadata> {
        self.scoped_instances
            .get(&(context_id.id, inquirer_id.map(str::to_owned)))
            .or_else(|| {
                (context_id == STATIC_CONTEXT && inquirer_id.is_none()).then_some(&self.instance)
            })
            .or(Some(&self.instance))
    }
}
