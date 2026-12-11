//! Port of upstream `lib/partial-type.helper.ts`.

use crate::mapped_type_interface::MappedType;
use crate::type_helpers_utils::{
    applyIsOptionalDecorator, applyValidateIfDefinedDecorator, inherit_fields,
    inheritTransformationMetadata, inheritValidationMetadata,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PartialTypeOptions {
    pub skip_null_properties: Option<bool>,
}

pub fn PartialType(class_ref: &MappedType, options: PartialTypeOptions) -> MappedType {
    let mut partial_class_type = MappedType::new(format!("Partial{}", class_ref.name));
    inherit_fields(class_ref, &mut partial_class_type, None);

    let property_keys = inheritValidationMetadata(class_ref, &mut partial_class_type, None);
    inheritTransformationMetadata(class_ref, &mut partial_class_type, None, true);

    if let Some(property_keys) = property_keys {
        for key in property_keys {
            if options.skip_null_properties == Some(false) {
                applyValidateIfDefinedDecorator(&mut partial_class_type, &key);
            } else {
                applyIsOptionalDecorator(&mut partial_class_type, &key);
            }
        }
    }

    partial_class_type
}
