use serde::{Deserialize, Serialize};

pub const HERO_PROTO: &str = include_str!("hero.proto");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeroById {
    pub id: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hero {
    pub id: i32,
    pub name: String,
}
