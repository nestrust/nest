#![allow(
    dead_code,
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals
)]
pub mod cannot_determine_arg_type_error;
pub mod cannot_determine_host_type_error;
pub mod cannot_determine_input_type_error;
pub mod cannot_determine_output_type_error;
pub mod default_nullable_conflict_error;
pub mod default_values_conflict_error;
pub mod directive_parsing_error;
pub mod interface_not_registered_error;
pub mod invalid_nullable_option_error;
pub mod multiple_fields_with_same_name_error;
pub mod return_type_cannot_be_resolved_error;
pub mod schema_generation_error;
pub mod unable_to_find_fields_error;
pub mod undefined_resolver_type_error;
pub mod undefined_return_type_error;
pub mod undefined_type_error;
pub mod union_member_not_object_type_error;
