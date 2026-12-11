//! Port of upstream `lib/omit-type.helper.ts`.

use std::collections::HashSet;

use crate::mapped_type_interface::MappedType;
use crate::type_helpers_utils::{
    inherit_fields, inheritTransformationMetadata, inheritValidationMetadata,
};

pub fn OmitType<K>(class_ref: &MappedType, keys: &[K]) -> MappedType
where
    K: AsRef<str>,
{
    let key_set = keys
        .iter()
        .map(|key| key.as_ref().to_owned())
        .collect::<HashSet<_>>();
    let is_inherited = |property_key: &str| !key_set.contains(property_key);

    let mut omit_class_type = MappedType::new("OmitClassType");
    inherit_fields(class_ref, &mut omit_class_type, Some(&is_inherited));
    inheritValidationMetadata(class_ref, &mut omit_class_type, Some(&is_inherited));
    inheritTransformationMetadata(class_ref, &mut omit_class_type, Some(&is_inherited), true);

    omit_class_type
}
