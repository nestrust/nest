//! Upstream source: `../nest-cli/lib/schematics/abstract.collection.ts`.

pub fn create(collection: impl Into<String>) -> super::AbstractCollection {
    super::AbstractCollection::new(collection)
}

pub fn build_command_line(
    collection: &super::AbstractCollection,
    name: &str,
    options: &[super::SchematicOption],
) -> String {
    collection.build_command_line(name, options)
}
