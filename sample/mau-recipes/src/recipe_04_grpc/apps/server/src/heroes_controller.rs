use crate::recipe_04_grpc::libs::hero::src::{Hero, HeroById};

#[derive(Debug, Default, Clone, Copy)]
pub struct HeroesController;

impl HeroesController {
    pub fn find_one(&self, data: HeroById) -> Option<Hero> {
        [
            Hero {
                id: 1,
                name: "John".to_string(),
            },
            Hero {
                id: 2,
                name: "Doe".to_string(),
            },
        ]
        .into_iter()
        .find(|hero| hero.id == data.id)
    }
}
