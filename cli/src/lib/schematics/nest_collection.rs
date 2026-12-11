//! Upstream source: `../nest-cli/lib/schematics/nest.collection.ts`.

pub type NestCollection = super::NestCollection;
pub type Schematic = super::Schematic;

pub fn create() -> NestCollection {
    super::NestCollection::new()
}

pub fn schematics() -> Vec<Schematic> {
    super::NestCollection::new().get_schematics()
}
