//! Port of upstream `lib/type-helpers.utils.ts`.

use serde_json::{Map, Value};

use crate::mapped_type_interface::{
    MappedType, TransformationMetadata, ValidationMetadata, ValidationRule,
};

pub type PropertyPredicate<'a> = &'a dyn Fn(&str) -> bool;

pub fn applyIsOptionalDecorator(target_class: &mut MappedType, property_key: &str) {
    target_class
        .validation_metadata
        .push(ValidationMetadata::new(
            target_class.name.clone(),
            property_key,
            ValidationRule::IsOptional,
        ));
}

pub fn applyValidateIfDefinedDecorator(target_class: &mut MappedType, property_key: &str) {
    target_class
        .validation_metadata
        .push(ValidationMetadata::new(
            target_class.name.clone(),
            property_key,
            ValidationRule::ValidateIfDefined,
        ));
}

pub fn inheritValidationMetadata(
    parent_class: &MappedType,
    target_class: &mut MappedType,
    is_property_inherited: Option<PropertyPredicate<'_>>,
) -> Option<Vec<String>> {
    let mut property_names = Vec::new();
    for metadata in &parent_class.validation_metadata {
        if is_property_inherited.is_none_or(|predicate| predicate(&metadata.property_name)) {
            target_class.validation_metadata.push(ValidationMetadata {
                target: target_class.name.clone(),
                property_name: metadata.property_name.clone(),
                rule: metadata.rule.clone(),
            });
            property_names.push(metadata.property_name.clone());
        }
    }
    Some(property_names)
}

pub fn inheritTransformationMetadata(
    parent_class: &MappedType,
    target_class: &mut MappedType,
    is_property_inherited: Option<PropertyPredicate<'_>>,
    stack_decorators: bool,
) {
    inheritTransformerMetadata(
        parent_class,
        target_class,
        is_property_inherited,
        stack_decorators,
    );
}

fn inheritTransformerMetadata(
    parent_class: &MappedType,
    target_class: &mut MappedType,
    is_property_inherited: Option<PropertyPredicate<'_>>,
    stack_decorators: bool,
) {
    let target_entries = parent_class
        .transformation_metadata
        .iter()
        .filter(|metadata| {
            is_property_inherited.is_none_or(|predicate| predicate(&metadata.property_name))
        })
        .map(|metadata| TransformationMetadata {
            target: target_class.name.clone(),
            property_name: metadata.property_name.clone(),
            kind: metadata.kind.clone(),
        });

    if stack_decorators {
        target_class.transformation_metadata.extend(target_entries);
        return;
    }

    for metadata in target_entries {
        let has_existing = target_class
            .transformation_metadata
            .iter()
            .any(|existing| existing.property_name == metadata.property_name);
        if !has_existing {
            target_class.transformation_metadata.push(metadata);
        }
    }
}

pub fn inheritPropertyInitializers(
    target: &mut Map<String, Value>,
    source_class: &MappedType,
    is_property_inherited: Option<PropertyPredicate<'_>>,
) {
    for field in source_class.fields.values() {
        if !is_property_inherited.is_none_or(|predicate| predicate(&field.property_name)) {
            continue;
        }
        let Some(initializer) = &field.initializer else {
            continue;
        };
        if !target.contains_key(&field.property_name) {
            target.insert(field.property_name.clone(), initializer.clone());
        }
    }
}

pub(crate) fn inherit_fields(
    parent_class: &MappedType,
    target_class: &mut MappedType,
    is_property_inherited: Option<PropertyPredicate<'_>>,
) {
    for field in parent_class.fields.values() {
        if is_property_inherited.is_none_or(|predicate| predicate(&field.property_name)) {
            target_class
                .fields
                .insert(field.property_name.clone(), field.clone());
        }
    }
}
