use crate::terminus_options_interface::{TerminusAsyncOptions, TerminusModuleOptions};
use crate::terminus_providers::{
    Provider, createAsyncOptionsProvider, createOptionsProvider, createTerminusProviders,
};

#[derive(Clone, Debug)]
pub struct DynamicModule {
    pub module: &'static str,
    pub imports: Vec<String>,
    pub providers: Vec<Provider>,
    pub exports: Vec<&'static str>,
}

pub struct TerminusModule;

impl TerminusModule {
    pub fn forRoot(options: TerminusModuleOptions) -> DynamicModule {
        let mut providers = baseProviders();
        providers.push(createOptionsProvider(options.clone()));
        providers.extend(createTerminusProviders(Some(options)));

        DynamicModule {
            module: "TerminusModule",
            imports: vec![],
            providers,
            exports: exports_(),
        }
    }

    pub fn forRootAsync(options: TerminusAsyncOptions) -> DynamicModule {
        let mut providers = baseProviders();
        providers.extend(Self::createAsyncProviders(&options));
        providers.extend(createTerminusProviders(None));

        DynamicModule {
            module: "TerminusModule",
            imports: options.imports,
            providers,
            exports: exports_(),
        }
    }

    fn createAsyncProviders(_options: &TerminusAsyncOptions) -> Vec<Provider> {
        vec![createAsyncOptionsProvider()]
    }
}

pub fn baseProviders() -> Vec<Provider> {
    vec![]
}

pub fn exports_() -> Vec<&'static str> {
    vec![
        "HealthIndicatorService",
        "HealthCheckService",
        "HttpHealthIndicator",
        "TypeOrmHealthIndicator",
        "MongooseHealthIndicator",
        "MikroOrmHealthIndicator",
        "SequelizeHealthIndicator",
        "PrismaHealthIndicator",
        "MicroserviceHealthIndicator",
        "GRPCHealthIndicator",
        "DiskHealthIndicator",
        "MemoryHealthIndicator",
    ]
}
