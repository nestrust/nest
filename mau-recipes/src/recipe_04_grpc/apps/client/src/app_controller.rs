use crate::recipe_04_grpc::libs::hero::src::Hero;

use super::app_service::AppService;

#[derive(Debug, Default, Clone, Copy)]
pub struct AppController {
    app_service: AppService,
}

impl AppController {
    pub fn new(app_service: AppService) -> Self {
        Self { app_service }
    }

    pub fn get_hello(&self) -> &'static str {
        self.app_service.get_hello()
    }

    pub fn find_one_hero(&self, hero_id: i32) -> Option<Hero> {
        self.app_service.find_one_hero(hero_id)
    }
}
