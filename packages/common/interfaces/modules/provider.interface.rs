use crate::{InjectionToken, Instance, Scope, contracts::instance::ProviderFactory};
use std::sync::Arc;

#[derive(Clone)]
pub struct DependencySpec {
    pub token: InjectionToken,
    pub optional: bool,
}
impl DependencySpec {
    pub fn required(token: InjectionToken) -> Self {
        Self {
            token,
            optional: false,
        }
    }
    pub fn optional(token: InjectionToken) -> Self {
        Self {
            token,
            optional: true,
        }
    }
}

#[derive(Clone)]
pub enum ProviderKind {
    Value(Instance),
    Factory {
        inject: Vec<DependencySpec>,
        factory: ProviderFactory,
    },
    Existing(InjectionToken),
}

#[derive(Clone)]
pub struct Provider {
    pub token: InjectionToken,
    pub name: String,
    pub scope: Scope,
    pub durable: Option<bool>,
    pub kind: ProviderKind,
}
impl Provider {
    pub fn value(token: InjectionToken, name: &str, value: Instance) -> Self {
        Self {
            token,
            name: name.into(),
            scope: Scope::DEFAULT,
            durable: None,
            kind: ProviderKind::Value(value),
        }
    }
    pub fn class<T: Default + Send + Sync + 'static>(name: &str) -> Self {
        FactoryProvider {
            provide: InjectionToken::of::<T>(),
            inject: Vec::new(),
            useFactory: Arc::new(|_| Box::pin(async { Ok(Arc::new(T::default()) as Instance) })),
            scope: Scope::DEFAULT,
            durable: None,
        }
        .intoProvider(name)
    }
}

pub trait NativeInjectable: Send + Sync + 'static {
    fn provider() -> Provider;
}

pub struct ClassProvider {
    pub provide: InjectionToken,
    pub useClass: Provider,
}
impl ClassProvider {
    pub fn new<T: NativeInjectable>(provide: InjectionToken) -> Self {
        Self {
            provide,
            useClass: T::provider(),
        }
    }
}
impl From<ClassProvider> for Provider {
    fn from(provider: ClassProvider) -> Self {
        let mut class = provider.useClass;
        class.token = provider.provide;
        class
    }
}

pub struct ValueProvider {
    pub provide: InjectionToken,
    pub useValue: Instance,
}
impl From<ValueProvider> for Provider {
    fn from(provider: ValueProvider) -> Self {
        Self::value(provider.provide, "ValueProvider", provider.useValue)
    }
}

pub struct FactoryProvider {
    pub provide: InjectionToken,
    pub inject: Vec<DependencySpec>,
    pub useFactory: ProviderFactory,
    pub scope: Scope,
    pub durable: Option<bool>,
}
impl FactoryProvider {
    pub fn intoProvider(self, name: &str) -> Provider {
        Provider {
            token: self.provide,
            name: name.into(),
            scope: self.scope,
            durable: self.durable,
            kind: ProviderKind::Factory {
                inject: self.inject,
                factory: self.useFactory,
            },
        }
    }
}
impl From<FactoryProvider> for Provider {
    fn from(provider: FactoryProvider) -> Self {
        provider.intoProvider("FactoryProvider")
    }
}

pub struct ExistingProvider {
    pub provide: InjectionToken,
    pub useExisting: InjectionToken,
}
impl From<ExistingProvider> for Provider {
    fn from(provider: ExistingProvider) -> Self {
        Self {
            token: provider.provide,
            name: "ExistingProvider".into(),
            scope: Scope::DEFAULT,
            durable: None,
            kind: ProviderKind::Existing(provider.useExisting),
        }
    }
}
