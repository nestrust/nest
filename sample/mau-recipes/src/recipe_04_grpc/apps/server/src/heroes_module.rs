use super::heroes_controller::HeroesController;

#[derive(Debug, Default, Clone, Copy)]
pub struct HeroesModule {
    pub heroes_controller: HeroesController,
}
