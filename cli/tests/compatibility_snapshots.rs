use std::collections::BTreeMap;
use std::path::PathBuf;

use cli::add_action::{
    AddActionRequest, create_add_action_plan, get_collection_name, get_package_name, get_tag_name,
};
use cli::commands::{CommandParseError, Input, InputOptions, InputValue, load_command_invocation};
use cli::configuration::{Configuration, GenerateOptions, GenerateSpec, ProjectConfiguration};
use cli::generate_action::{
    GenerateActionPlanOptions, build_generate_action_plan, should_ask_for_project,
};
use cli::info_action::{
    NestDependency, PackageJsonDependency, PackageManagerInformation, SystemInformation,
    build_nest_versions_warning_message, create_info_action_plan,
};
use cli::new_action::build_new_action_plan;
use cli::package_managers::{PackageManager, PackageManagerFactory};
use cli::schematics::{
    CollectionFactory, CollectionInstance, CustomCollection, NestCollection, SchematicOption,
};
use cli::start_action::{StartActionPlanRequest, create_start_action_plan};

fn assert_snapshot(name: &str, actual: impl AsRef<str>, expected: &str) {
    assert_eq!(actual.as_ref().trim(), expected.trim(), "{name}");
}

fn string_input(name: &str, value: &str) -> Input {
    Input::new(name, Some(InputValue::String(value.to_string())))
}

fn bool_input(name: &str, value: bool) -> Input {
    Input::new(name, Some(InputValue::Bool(value)))
}

fn input_snapshot(input: &Input) -> String {
    let value = match &input.value {
        Some(InputValue::Bool(value)) => value.to_string(),
        Some(InputValue::String(value)) => format!("{value:?}"),
        Some(InputValue::StringList(values)) => format!("{values:?}"),
        None => "None".to_string(),
    };
    let marker = input
        .options
        .as_ref()
        .map(|options| format!(", passed_as_input={}", options.passed_as_input))
        .unwrap_or_default();

    format!("{}={value}{marker}", input.name)
}

#[test]
fn command_parsing_compatibility_snapshot() {
    let generate = load_command_invocation([
        "g",
        "resource",
        "Cats",
        "apps/api/src",
        "--no-spec",
        "--no-flat",
        "--type",
        "graphql",
        "--crud=true",
    ])
    .expect("generate invocation");
    let start = load_command_invocation([
        "start",
        "api",
        "--watch",
        "--debug=0.0.0.0:9229",
        "--env-file",
        ".env",
        "--env-file=.env.local",
        "--no-shell",
        "--",
        "--trace-warnings",
    ])
    .expect("start invocation");
    let add = load_command_invocation([
        "add",
        "@nestrs/swagger",
        "--dry-run",
        "--swagger-option",
        "value",
    ])
    .expect("add invocation");
    let too_many = load_command_invocation(["info", "extra"]).unwrap_err();
    let invalid_language = load_command_invocation(["new", "demo", "--language", "coffee"])
        .unwrap_err()
        .to_string();

    let actual = format!(
        "generate kind={}\ninputs={}\noptions={}\nextra={:?}\n\nstart kind={}\ninputs={}\noptions={}\nextra={:?}\n\nadd kind={}\ninputs={}\noptions={}\nextra={:?}\n\nerrors\n{}\n{}",
        generate.kind.as_str(),
        generate
            .inputs
            .iter()
            .map(input_snapshot)
            .collect::<Vec<_>>()
            .join(" | "),
        generate
            .options
            .iter()
            .map(input_snapshot)
            .collect::<Vec<_>>()
            .join(" | "),
        generate.extra_flags,
        start.kind.as_str(),
        start
            .inputs
            .iter()
            .map(input_snapshot)
            .collect::<Vec<_>>()
            .join(" | "),
        start
            .options
            .iter()
            .map(input_snapshot)
            .collect::<Vec<_>>()
            .join(" | "),
        start.extra_flags,
        add.kind.as_str(),
        add.inputs
            .iter()
            .map(input_snapshot)
            .collect::<Vec<_>>()
            .join(" | "),
        add.options
            .iter()
            .map(input_snapshot)
            .collect::<Vec<_>>()
            .join(" | "),
        add.extra_flags,
        too_many,
        invalid_language
    );

    assert_eq!(
        too_many,
        CommandParseError::TooManyArguments {
            command: cli::commands::CommandName::Info,
            extra: vec!["extra".to_string()]
        }
    );
    assert_snapshot(
        "command parsing",
        actual,
        r#"
generate kind=generate
inputs=schematic="resource" | name="Cats" | path="apps/api/src"
options=dry-run=false | flat=false | spec=false, passed_as_input=true | specFileSuffix=None | collection=None | project=None | skipImport=false | type="graphql" | crud=true
extra=[]

start kind=start
inputs=app="api"
options=config=None | webpack=false | debug="0.0.0.0:9229" | watch=true | watchAssets=false | path=None | webpackPath=None | exec=None | sourceRoot=None | entryFile=None | preserveWatchOutput=false | shell=false | envFile=[".env", ".env.local"] | builder=None | typeCheck=None
extra=["--trace-warnings"]

add kind=add
inputs=library="@nestrs/swagger"
options=dry-run=true | skip-install=false | project=None
extra=["--swagger-option", "value"]

errors
too many arguments for info: extra
Invalid language "coffee" selected. Available language is "rust"
"#,
    );
}

#[test]
fn generated_action_command_strings_snapshot() {
    let new_plan = build_new_action_plan(
        &[string_input("name", "Cats API")],
        &[
            string_input("packageManager", "pnpm"),
            string_input("language", "Rust"),
            string_input("collection", "@nestrs/schematics"),
            bool_input("strict", true),
            bool_input("dry-run", false),
            bool_input("skip-git", false),
            bool_input("skip-install", false),
        ],
        "D:/workspace",
    )
    .expect("new plan");

    let generate_plan = build_generate_action_plan(
        &[
            string_input("schematic", "service"),
            string_input("name", "Cats"),
            string_input("path", "domain/cats"),
            Input::with_options(
                "spec",
                Some(InputValue::Bool(true)),
                InputOptions {
                    passed_as_input: true,
                },
            ),
            bool_input("flat", false),
            string_input("specFileSuffix", "test"),
        ],
        &Configuration {
            language: "rs".to_string(),
            generate_options: GenerateOptions {
                spec: Some(GenerateSpec::Bool(false)),
                flat: Some(true),
                base_dir: Some("features".to_string()),
                ..GenerateOptions::default()
            },
            ..Configuration::default()
        },
        GenerateActionPlanOptions::default(),
    )
    .expect("generate plan");

    let add_plan = create_add_action_plan(AddActionRequest {
        library: "@nestrs/swagger@next".to_string(),
        skip_install: false,
        dry_run: false,
        project: None,
        source_root: Some("apps/api/src".to_string()),
        extra_flags: vec!["--debug=true".to_string()],
        package_manager: PackageManager::Npm,
        configuration: Configuration::default(),
    });

    let start_invocation = load_command_invocation([
        "start",
        "api",
        "--watch",
        "--debug=9229",
        "--env-file=.env",
        "--",
        "--trace-warnings",
    ])
    .expect("start invocation");
    let mut configuration = Configuration {
        source_root: "apps/api/src".to_string(),
        entry_file: "main".to_string(),
        ..Configuration::default()
    };
    configuration.projects = BTreeMap::from([(
        "api".to_string(),
        ProjectConfiguration {
            source_root: Some("apps/api/src".to_string()),
            entry_file: Some("server".to_string()),
            ..ProjectConfiguration::default()
        },
    )]);
    let start_plan = create_start_action_plan(StartActionPlanRequest {
        cwd: PathBuf::from("D:/workspace"),
        configuration,
        command_inputs: start_invocation.inputs,
        command_options: start_invocation.options,
        extra_flags: start_invocation.extra_flags,
        ts_build_info_file: None,
    })
    .expect("start plan");

    let actual = format!(
        "new schematic={}\nnew install={}\nnew git={}\n\ngenerate schematic={}\n\nadd install={}\nadd schematic={}\nadd package={} collection={} tag={}\n\nstart source={}\nstart fallback={}",
        new_plan.schematic_command,
        new_plan
            .install_command
            .as_ref()
            .map(|command| command.raw_full_command())
            .unwrap_or_default(),
        new_plan
            .initialize_git_command
            .as_ref()
            .map(|command| command.raw_full_command())
            .unwrap_or_default(),
        generate_plan.schematic_command,
        add_plan
            .install_command
            .as_ref()
            .map(|command| command.raw_full_command())
            .unwrap_or_default(),
        add_plan.schematic_command,
        get_package_name("@nestrs/swagger@next"),
        get_collection_name("@nestrs/swagger/plugin", "@nestrs/swagger"),
        get_tag_name("@nestrs/swagger@next").unwrap_or_default(),
        start_plan
            .process_plan
            .source_root_command
            .raw_full_command(),
        start_plan.process_plan.fallback_command.raw_full_command(),
    );

    assert_snapshot(
        "generated action command strings",
        actual,
        r#"
new schematic=@nestrs/schematics:application --name=cats-api --package-manager="pnpm" --language="Rust" --collection="@nestrs/schematics" --strict --no-dry-run --no-skip-git
new install=pnpm install --strict-peer-dependencies=false --reporter=silent
new git=git init

generate schematic=@nestrs/schematics:service --name=cats --path=domain/cats --language="rs" --source-root="src\features" --spec --flat --spec-file-suffix="test"

add install=
add schematic=@nestrs/swagger:nest-add --source-root="apps/api/src" --debug=true
add package=@nestrs/swagger collection=@nestrs/swagger/plugin tag=next

start source=cargo run --manifest-path apps\api\Cargo.toml -- --trace-warnings
start fallback=cargo run --manifest-path apps\api\Cargo.toml -- --trace-warnings
"#,
    );
}

#[test]
fn package_manager_commands_snapshot() {
    let dependencies = ["@nestrs/common", "@nestrs/core"];
    let actual = [PackageManager::Npm, PackageManager::Yarn, PackageManager::Pnpm]
        .into_iter()
        .map(|manager| {
            let client = PackageManagerFactory::create_manager(manager);
            let commands = client.commands();
            format!(
                "{manager}\ncli install={install} add={add} update={update} remove={remove} save={save} save-dev={save_dev} silent={silent}\ninstall={install_cmd}\nversion={version}\nadd-prod={add_prod}\nadd-dev={add_dev}\nupdate-prod={update_prod}\nupdate-dev={update_dev}\nremove-prod={remove_prod}\nremove-dev={remove_dev}",
                manager = manager.as_str(),
                install = commands.install,
                add = commands.add,
                update = commands.update,
                remove = commands.remove,
                save = commands.save_flag,
                save_dev = commands.save_dev_flag,
                silent = commands.silent_flag,
                install_cmd = client.install_command("project").raw_full_command(),
                version = client.version_command().raw_full_command(),
                add_prod = client
                    .add_production_command(&dependencies, "5.0.0")
                    .raw_full_command(),
                add_dev = client
                    .add_development_command(&dependencies, "5.0.0")
                    .raw_full_command(),
                update_prod = client
                    .update_production_command(&dependencies)
                    .raw_full_command(),
                update_dev = client
                    .update_development_command(&dependencies)
                    .raw_full_command(),
                remove_prod = client
                    .delete_production_command(&dependencies)
                    .raw_full_command(),
                remove_dev = client
                    .delete_development_command(&dependencies)
                    .raw_full_command(),
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n");

    assert_snapshot(
        "package manager commands",
        actual,
        r#"
npm
cli install=install add=install update=update remove=uninstall save=--save save-dev=--save-dev silent=--silent
install=npm install --silent
version=npm --version
add-prod=npm install --save @nestrs/common@5.0.0 @nestrs/core@5.0.0
add-dev=npm install --save-dev @nestrs/common@5.0.0 @nestrs/core@5.0.0
update-prod=npm update @nestrs/common @nestrs/core
update-dev=npm update @nestrs/common @nestrs/core
remove-prod=npm uninstall --save @nestrs/common @nestrs/core
remove-dev=npm uninstall --save-dev @nestrs/common @nestrs/core

yarn
cli install=install add=add update=upgrade remove=remove save= save-dev=-D silent=--silent
install=yarn install --silent
version=yarn --version
add-prod=yarn add @nestrs/common@5.0.0 @nestrs/core@5.0.0
add-dev=yarn add -D @nestrs/common@5.0.0 @nestrs/core@5.0.0
update-prod=yarn upgrade @nestrs/common @nestrs/core
update-dev=yarn upgrade @nestrs/common @nestrs/core
remove-prod=yarn remove @nestrs/common @nestrs/core
remove-dev=yarn remove -D @nestrs/common @nestrs/core

pnpm
cli install=install --strict-peer-dependencies=false add=install --strict-peer-dependencies=false update=update remove=uninstall save=--save save-dev=--save-dev silent=--reporter=silent
install=pnpm install --strict-peer-dependencies=false --reporter=silent
version=pnpm --version
add-prod=pnpm install --strict-peer-dependencies=false --save @nestrs/common@5.0.0 @nestrs/core@5.0.0
add-dev=pnpm install --strict-peer-dependencies=false --save-dev @nestrs/common@5.0.0 @nestrs/core@5.0.0
update-prod=pnpm update @nestrs/common @nestrs/core
update-dev=pnpm update @nestrs/common @nestrs/core
remove-prod=pnpm uninstall --save @nestrs/common @nestrs/core
remove-dev=pnpm uninstall --save-dev @nestrs/common @nestrs/core
"#,
    );
}

#[test]
fn schematic_command_snapshot() {
    let options = [
        SchematicOption::new("name", "CatsController"),
        SchematicOption::new("description", "My super app"),
        SchematicOption::new("author", "name <name@example.com>"),
        SchematicOption::new("strict", true),
        SchematicOption::new("dry-run", false),
        SchematicOption::new("sourceRoot", "apps/api/src"),
    ];
    let nest = NestCollection::new();
    let custom = CustomCollection::new("@acme/schematics", Vec::new());
    let factory = CollectionFactory::create("@nestrs/schematics");
    let factory_kind = match factory {
        CollectionInstance::Nest(_) => "nest",
        CollectionInstance::Custom(_) => "custom",
    };

    let actual = format!(
        "options={}\nnest={}\ncustom={}\nfactory={}\ninvalid={}",
        options
            .iter()
            .map(SchematicOption::to_command_string)
            .collect::<Vec<_>>()
            .join(" "),
        nest.execute_command("co", &options).expect("nest command"),
        custom.execute_command_with_extra_flags("widget", &options, Some("--debug=true")),
        factory_kind,
        nest.validate("name").unwrap_err(),
    );

    assert_snapshot(
        "schematic commands",
        actual,
        r#"
options=--name=cats-controller --description="My super app" --author="name <name@example.com>" --strict --no-dry-run --source-root="apps/api/src"
nest=@nestrs/schematics:controller --name=cats-controller --description="My super app" --author="name <name@example.com>" --strict --no-dry-run --source-root="apps/api/src"
custom=@acme/schematics:widget --name=cats-controller --description="My super app" --author="name <name@example.com>" --strict --no-dry-run --source-root="apps/api/src" --debug=true
factory=nest
invalid=Invalid schematic "name". Please, ensure that "name" exists in this collection.
"#,
    );
}

#[test]
fn warning_snapshots_for_info_and_build_compatibility() {
    let warning_dependencies = vec![
        NestDependency {
            package_name: "@nestrs/core".to_string(),
            name: "core".to_string(),
            value: "1.2.3".to_string(),
        },
        NestDependency {
            package_name: "@nestrs/common".to_string(),
            name: "common".to_string(),
            value: "1.2.4".to_string(),
        },
        NestDependency {
            package_name: "@nestrs/schematics".to_string(),
            name: "schematics".to_string(),
            value: "1.2.4".to_string(),
        },
        NestDependency {
            package_name: "@nestrs/platform-ws".to_string(),
            name: "platform-ws".to_string(),
            value: "2.1.0".to_string(),
        },
        NestDependency {
            package_name: "@nestrs/websockets".to_string(),
            name: "websockets".to_string(),
            value: "^2.*&1.0".to_string(),
        },
        NestDependency {
            package_name: "@nestjs/test1".to_string(),
            name: "test1".to_string(),
            value: "3.0.0".to_string(),
        },
    ];
    let info_plan = create_info_action_plan(
        SystemInformation {
            os_version: "Windows 10.0".to_string(),
            node_version: "v20.11.0".to_string(),
        },
        PackageManagerInformation {
            name: "NPM".to_string(),
            version: Some("10.0.0".to_string()),
        },
        "11.0.21",
        &[
            PackageJsonDependency {
                package_name: "@nestrs/core".to_string(),
                declared_version: "^11.0.0".to_string(),
                resolved_version: Some("11.0.1".to_string()),
            },
            PackageJsonDependency {
                package_name: "@nestrs/common".to_string(),
                declared_version: "~10.0.0".to_string(),
                resolved_version: None,
            },
            PackageJsonDependency {
                package_name: "serde".to_string(),
                declared_version: "5.9.3".to_string(),
                resolved_version: None,
            },
        ],
    );
    let build_invocation = load_command_invocation(["build", "--builder=cargo", "--type-check"])
        .expect("build invocation");
    let build_plan =
        cli::build_action::create_build_action_plan(cli::build_action::BuildActionPlanRequest {
            cwd: PathBuf::from("D:/workspace"),
            configuration: Configuration::default(),
            command_inputs: build_invocation.inputs,
            command_options: build_invocation.options,
            ts_build_info_file: None,
        })
        .expect("build plan");

    let warnings = build_nest_versions_warning_message(&warning_dependencies);
    let warnings_snapshot = warnings
        .iter()
        .map(|(major, dependencies)| {
            format!(
                "{major}:{}",
                dependencies
                    .iter()
                    .map(|dependency| format!("{}={}", dependency.package_name, dependency.value))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let plan_warning_keys = info_plan
        .warnings
        .keys()
        .cloned()
        .collect::<Vec<_>>()
        .join(",");
    let build_warnings = build_plan
        .type_check_warnings
        .iter()
        .map(|warning| warning.message.clone())
        .collect::<Vec<_>>()
        .join("\n");

    let actual = format!(
        "info warnings\n{}\n\ninfo plan warning keys={}\ninfo deps={}\n\nbuild warnings\n{}",
        warnings_snapshot,
        plan_warning_keys,
        info_plan
            .nest_dependencies
            .iter()
            .map(|dependency| format!("{}{}", dependency.name, dependency.value))
            .collect::<Vec<_>>()
            .join("\n"),
        build_warnings,
    );

    assert!(should_ask_for_project(
        "controller",
        &Configuration {
            projects: BTreeMap::from([("api".to_string(), ProjectConfiguration::default())]),
            ..Configuration::default()
        },
        ""
    ));
    assert_snapshot(
        "warnings",
        actual,
        r#"
info warnings
2:@nestrs/platform-ws=2.1.0,@nestrs/websockets=^2.*&1.0
1:@nestrs/core=1.2.3,@nestrs/common=1.2.4,@nestrs/schematics=1.2.4

info plan warning keys=11,10
info deps=common version :10.0.0
core version   :11.0.1

build warnings
"typeCheck" will not have any effect when "builder" is not "swc".
"#,
    );
}
