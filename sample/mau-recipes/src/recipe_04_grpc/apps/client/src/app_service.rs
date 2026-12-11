use crate::recipe_04_grpc::libs::hero::src::{Hero, HeroById};

pub trait HeroesServiceClient {
    fn find_one(&self, data: HeroById) -> Option<Hero>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct StaticHeroesServiceClient;

impl HeroesServiceClient for StaticHeroesServiceClient {
    fn find_one(&self, data: HeroById) -> Option<Hero> {
        crate::recipe_04_grpc::apps::server::src::HeroesController.find_one(data)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AppService<C: HeroesServiceClient = StaticHeroesServiceClient> {
    heroes_service: C,
}

impl<C: HeroesServiceClient> AppService<C> {
    pub fn new(heroes_service: C) -> Self {
        Self { heroes_service }
    }

    pub fn on_module_init(&mut self) {}

    pub fn get_hello(&self) -> &'static str {
        "Hello World!"
    }

    pub fn find_one_hero(&self, id: i32) -> Option<Hero> {
        self.heroes_service.find_one(HeroById { id })
    }
}

impl Default for AppService {
    fn default() -> Self {
        Self::new(StaticHeroesServiceClient)
    }
}
