use super::heroes_module::HeroesModule;

pub const DEFAULT_HOST: &str = "0.0.0.0";
pub const DEFAULT_PORT: u16 = 3002;
pub const PACKAGE: &str = "hero";

pub fn bootstrap() -> HeroesModule {
    HeroesModule::default()
}
