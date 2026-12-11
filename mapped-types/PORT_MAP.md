# Port Map

| Upstream | Rust |
| --- | --- |
| `mapped-types-upstream/lib/index.ts` | `mapped-types/src/lib.rs` |
| `mapped-types-upstream/lib/intersection-type.helper.ts` | `mapped-types/src/intersection_type_helper.rs` |
| `mapped-types-upstream/lib/mapped-type.interface.ts` | `mapped-types/src/mapped_type_interface.rs` |
| `mapped-types-upstream/lib/omit-type.helper.ts` | `mapped-types/src/omit_type_helper.rs` |
| `mapped-types-upstream/lib/partial-type.helper.ts` | `mapped-types/src/partial_type_helper.rs` |
| `mapped-types-upstream/lib/pick-type.helper.ts` | `mapped-types/src/pick_type_helper.rs` |
| `mapped-types-upstream/lib/type-helpers.utils.ts` | `mapped-types/src/type_helpers_utils.rs` |
| `mapped-types-upstream/lib/types/remove-fields-with-type.type.ts` | `mapped-types/src/types/remove_fields_with_type_type.rs` |
| `mapped-types-upstream/tests/partial-type.helper.spec.ts` | `mapped-types/tests/mapped_types_parity.rs` |
| `mapped-types-upstream/tests/pick-type.helper.spec.ts` | `mapped-types/tests/mapped_types_parity.rs` |
| `mapped-types-upstream/tests/omit-type.helper.spec.ts` | `mapped-types/tests/mapped_types_parity.rs` |
| `mapped-types-upstream/tests/intersection-type.helper.spec.ts` | `mapped-types/tests/mapped_types_parity.rs` |
| `mapped-types-upstream/tests/intersection-type-multiple.helper.spec.ts` | `mapped-types/tests/mapped_types_parity.rs` |
| `mapped-types-upstream/tests/type-helpers.test-utils.ts` | `MappedType.validation_metadata` assertions in `mapped-types/tests/mapped_types_parity.rs` |

`mapped-types-upstream/index.ts` exports the built `dist` package in npm. In this Rust workspace, `mapped-types/src/lib.rs` is the crate entry point and re-export surface.
