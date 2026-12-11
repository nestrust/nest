//! Port of upstream `lib/intersection-type.helper.ts`.

use crate::mapped_type_interface::MappedType;
use crate::type_helpers_utils::{
    inherit_fields, inheritTransformationMetadata, inheritValidationMetadata,
};

pub fn IntersectionType(class_refs: &[MappedType]) -> MappedType {
    let intersected_names = class_refs
        .iter()
        .map(|class_ref| class_ref.name.as_str())
        .collect::<String>();
    let mut intersection_class_type = MappedType::new(format!("Intersection{}", intersected_names));

    for class_ref in class_refs {
        inherit_fields(class_ref, &mut intersection_class_type, None);
    }
    for class_ref in class_refs {
        inheritValidationMetadata(class_ref, &mut intersection_class_type, None);
        inheritTransformationMetadata(class_ref, &mut intersection_class_type, None, false);
    }

    intersection_class_type
}
