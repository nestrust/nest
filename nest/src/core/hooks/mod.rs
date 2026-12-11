//! Lifecycle hook traits.

pub mod before_app_shutdown_hook;
pub mod on_app_bootstrap_hook;
pub mod on_app_shutdown_hook;
pub mod on_module_destroy_hook;
pub mod on_module_init_hook;

pub use before_app_shutdown_hook::BeforeApplicationShutdown;
pub use on_app_bootstrap_hook::OnApplicationBootstrap;
pub use on_app_shutdown_hook::OnApplicationShutdown;
pub use on_module_destroy_hook::OnModuleDestroy;
pub use on_module_init_hook::OnModuleInit;

pub trait LifecycleHook:
    OnModuleInit
    + OnApplicationBootstrap
    + BeforeApplicationShutdown
    + OnApplicationShutdown
    + OnModuleDestroy
{
}

impl<T> LifecycleHook for T where
    T: OnModuleInit
        + OnApplicationBootstrap
        + BeforeApplicationShutdown
        + OnApplicationShutdown
        + OnModuleDestroy
{
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LifecycleHookRunner {
    calls: Vec<&'static str>,
}

impl LifecycleHookRunner {
    pub fn run_init<T: LifecycleHook>(&mut self, instances: &mut [&mut T]) {
        for instance in instances {
            instance.on_module_init();
        }
        self.calls.push("on_module_init");
    }

    pub fn run_bootstrap<T: LifecycleHook>(&mut self, instances: &mut [&mut T]) {
        for instance in instances {
            instance.on_application_bootstrap();
        }
        self.calls.push("on_application_bootstrap");
    }

    pub fn run_shutdown<T: LifecycleHook>(&mut self, instances: &mut [&mut T]) {
        for instance in instances {
            instance.before_application_shutdown();
            instance.on_application_shutdown();
            instance.on_module_destroy();
        }
        self.calls.push("before_application_shutdown");
        self.calls.push("on_application_shutdown");
        self.calls.push("on_module_destroy");
    }

    pub fn calls(&self) -> &[&'static str] {
        &self.calls
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Hooked {
        calls: Vec<&'static str>,
    }

    impl OnModuleInit for Hooked {
        fn on_module_init(&mut self) {
            self.calls.push("init");
        }
    }

    impl OnModuleDestroy for Hooked {
        fn on_module_destroy(&mut self) {
            self.calls.push("destroy");
        }
    }

    impl OnApplicationBootstrap for Hooked {
        fn on_application_bootstrap(&mut self) {
            self.calls.push("bootstrap");
        }
    }

    impl BeforeApplicationShutdown for Hooked {
        fn before_application_shutdown(&mut self) {
            self.calls.push("before_shutdown");
        }
    }

    impl OnApplicationShutdown for Hooked {
        fn on_application_shutdown(&mut self) {
            self.calls.push("shutdown");
        }
    }

    #[test]
    fn lifecycle_runner_invokes_hooks_in_order() {
        let mut instance = Hooked::default();
        let mut runner = LifecycleHookRunner::default();

        runner.run_init(&mut [&mut instance]);
        runner.run_bootstrap(&mut [&mut instance]);
        runner.run_shutdown(&mut [&mut instance]);

        assert_eq!(
            instance.calls,
            vec![
                "init",
                "bootstrap",
                "before_shutdown",
                "shutdown",
                "destroy"
            ]
        );
    }
}
