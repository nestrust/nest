//! Port of upstream `lib/pick-type.helper.ts`.

use std::collections::HashSet;

use crate::mapped_type_interface::MappedType;
use crate::type_helpers_utils::{
    inherit_fields, inheritTransformationMetadata, inheritValidationMetadata,
};

pub fn PickType<K>(class_ref: &MappedType, keys: &[K]) -> MappedType
where
    K: AsRef<str>,
{
    let key_set = keys
        .iter()
        .map(|key| key.as_ref().to_owned())
        .collect::<HashSet<_>>();
    let is_inherited = |property_key: &str| key_set.contains(property_key);

    let mut pick_class_type = MappedType::new("PickClassType");
    inherit_fields(class_ref, &mut pick_class_type, Some(&is_inherited));
    inheritValidationMetadata(class_ref, &mut pick_class_type, Some(&is_inherited));
    inheritTransformationMetadata(class_ref, &mut pick_class_type, Some(&is_inherited), true);

    pick_class_type
}
