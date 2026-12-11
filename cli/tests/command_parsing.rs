use cli::actions::ActionKind;
use cli::commands::{
    CommandParseError, Input, InputOptions, InputValue, load_command_invocation,
    resolve_command_name,
};

fn input<'a>(inputs: &'a [Input], name: &str) -> &'a Input {
    inputs
        .iter()
        .find(|input| input.name == name)
        .unwrap_or_else(|| panic!("missing input {name}"))
}

#[test]
fn resolves_upstream_command_aliases() {
    assert_eq!(resolve_command_name("g").unwrap().as_str(), "generate");
    assert_eq!(resolve_command_name("i").unwrap().as_str(), "info");
    assert_eq!(resolve_command_name("n").unwrap().as_str(), "new");

    let invocation = load_command_invocation(["g", "controller", "cats"]).unwrap();

    assert_eq!(invocation.kind, ActionKind::Generate);
    assert_eq!(
        input(&invocation.inputs, "schematic").value,
        Some(InputValue::String(String::from("controller")))
    );
}

#[test]
fn maps_generate_negated_options_and_passed_as_input_marker() {
    let invocation =
        load_command_invocation(["generate", "resource", "cats", "--no-spec", "--no-flat"])
            .unwrap();

    assert_eq!(
        input(&invocation.options, "spec"),
        &Input::with_options(
            "spec",
            Some(InputValue::Bool(false)),
            InputOptions {
                passed_as_input: true,
            },
        )
    );
    assert_eq!(
        input(&invocation.options, "flat").value,
        Some(InputValue::Bool(false))
    );
}

#[test]
fn preserves_start_extra_flags_and_collects_env_files() {
    let invocation = load_command_invocation([
        "start",
        "api",
        "--watch",
        "--env-file",
        ".env",
        "--env-file=.env.local",
        "--inspect=9229",
        "--",
        "--trace-warnings",
    ])
    .unwrap();

    assert_eq!(invocation.kind, ActionKind::Start);
    assert_eq!(
        input(&invocation.inputs, "app").value,
        Some(InputValue::String(String::from("api")))
    );
    assert_eq!(
        input(&invocation.options, "envFile").value,
        Some(InputValue::StringList(vec![
            String::from(".env"),
            String::from(".env.local"),
        ]))
    );
    assert_eq!(
        invocation.extra_flags,
        vec![
            String::from("--inspect=9229"),
            String::from("--trace-warnings")
        ]
    );
}

#[test]
fn applies_new_command_defaults_and_language_normalization() {
    let invocation = load_command_invocation(["new", "demo"]).unwrap();

    assert_eq!(invocation.kind, ActionKind::New);
    assert_eq!(
        input(&invocation.options, "dry-run").value,
        Some(InputValue::Bool(false))
    );
    assert_eq!(
        input(&invocation.options, "skip-git").value,
        Some(InputValue::Bool(false))
    );
    assert_eq!(
        input(&invocation.options, "skip-install").value,
        Some(InputValue::Bool(false))
    );
    assert_eq!(
        input(&invocation.options, "strict").value,
        Some(InputValue::Bool(false))
    );
    assert_eq!(
        input(&invocation.options, "collection").value,
        Some(InputValue::String(String::from("@nestrs/schematics")))
    );
    assert_eq!(
        input(&invocation.options, "language").value,
        Some(InputValue::String(String::from("rs")))
    );
}

#[test]
fn preserves_add_unknown_library_flags() {
    let invocation = load_command_invocation([
        "add",
        "@nestrs/swagger",
        "--dry-run",
        "--swagger-option",
        "value",
    ])
    .unwrap();

    assert_eq!(invocation.kind, ActionKind::Add);
    assert_eq!(
        invocation.extra_flags,
        vec![String::from("--swagger-option"), String::from("value")]
    );
}

#[test]
fn rejects_unknown_commands() {
    let error = load_command_invocation(["bogus"]).unwrap_err();

    assert_eq!(
        error,
        CommandParseError::UnknownCommand(String::from("bogus"))
    );
}
