use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cli::schematics::{
    CollectionDiscovery, CollectionFactory, CollectionInstance, CustomCollection, NestCollection,
    Schematic, SchematicOption,
};

#[test]
fn formats_schematic_options_like_upstream() {
    let cases = [
        ("name", "my-app", "--name=my-app"),
        ("name", "my app", "--name=my-app"),
        ("name", "myApp", "--name=my-app"),
        ("name", "my_app", "--name=my_app"),
        ("name", "MyApp", "--name=my-app"),
        ("name", "my-(app)", "--name=my-\\(app\\)"),
        ("name", "my-[app]", "--name=my-\\[app\\]"),
        (
            "description",
            "My super app",
            "--description=\"My super app\"",
        ),
        (
            "author",
            "name <name@example.com>",
            "--author=\"name <name@example.com>\"",
        ),
        ("version", "1.0.0", "--version=1.0.0"),
        ("path", "path/to/generate", "--path=path/to/generate"),
    ];

    for (name, value, expected) in cases {
        assert_eq!(
            SchematicOption::new(name, value).to_command_string(),
            expected
        );
    }

    assert_eq!(
        SchematicOption::new("strict", true).to_command_string(),
        "--strict"
    );
    assert_eq!(
        SchematicOption::new("strict", false).to_command_string(),
        "--no-strict"
    );
    assert_eq!(
        SchematicOption::new("dry-run", false).to_command_string(),
        "--no-dry-run"
    );
    assert_eq!(
        SchematicOption::new("sourceRoot", "src").to_command_string(),
        "--source-root=\"src\""
    );
}

#[test]
fn collection_factory_selects_nest_or_custom_collection() {
    assert!(matches!(
        CollectionFactory::create("@nestrs/schematics"),
        CollectionInstance::Nest(_)
    ));
    assert!(matches!(
        CollectionFactory::create("@acme/schematics"),
        CollectionInstance::Custom(_)
    ));
}

#[test]
fn nest_collection_validates_aliases_and_hides_angular_app() {
    let collection = NestCollection::new();
    let names: Vec<_> = collection
        .get_schematics()
        .into_iter()
        .map(|schematic| schematic.name)
        .collect();

    assert!(names.contains(&"application".to_string()));
    assert!(names.contains(&"resource".to_string()));
    assert!(!names.contains(&"angular-app".to_string()));
    assert_eq!(collection.validate("co"), Ok("controller".to_string()));
    assert_eq!(
        collection.validate("name"),
        Err(
            "Invalid schematic \"name\". Please, ensure that \"name\" exists in this collection."
                .to_string()
        )
    );
}

#[test]
fn custom_collection_discovers_extended_schematics_with_alias_deduplication() {
    let root = fixture_root("extended");
    let simple = root.join("simple").join("collection.json");
    let extended = root.join("extended").join("collection.json");
    write_file(
        &simple,
        r#"{
  "schematics": {
    "simple1": {
      "factory": "factory",
      "description": "Simple schematic 1",
      "aliases": ["s1", "simp1"]
    },
    "simple2": {
      "factory": "factory",
      "description": "Simple schematic 2",
      "aliases": ["s2", "simp2"]
    },
    "simple3": {
      "factory": "factory",
      "description": "Simple schematic 3",
      "aliases": ["s3", "simp3"]
    }
  }
}"#,
    );
    write_file(
        &extended,
        r#"{
  "extends": ["../simple/collection.json"],
  "schematics": {
    "simple1": {
      "factory": "factory",
      "description": "Override schematic 1",
      "aliases": ["s1", "simp1"]
    },
    "simple2": {
      "factory": "factory",
      "description": "Override schematic 2",
      "aliases": ["os2", "s2", "simp2"]
    },
    "extend1": {
      "factory": "factory",
      "description": "Extended schematic 1",
      "aliases": ["x1", "ext1"]
    },
    "extend2": {
      "factory": "factory",
      "description": "Extended schematic 2",
      "aliases": ["x2", "ext2", "s3", "simp3"]
    }
  }
}"#,
    );

    let collection = CustomCollection::from_path(&extended).expect("custom collection");

    assert_eq!(
        collection.get_schematics(),
        vec![
            Schematic::new("extend1", "x1", "Extended schematic 1"),
            Schematic::new("extend2", "x2", "Extended schematic 2"),
            Schematic::new("simple1", "s1", "Override schematic 1"),
            Schematic::new("simple2", "os2", "Override schematic 2"),
            Schematic::new("simple3", "simple3", "Simple schematic 3"),
        ]
    );
}

#[test]
fn resolves_package_schematics_path_from_module_paths() {
    let root = fixture_root("package");
    let package = root.join("node_modules").join("package");
    write_file(
        &package.join("package.json"),
        r#"{
  "name": "package",
  "version": "0.0.0",
  "schematics": "./a/b/c/collection.json"
}"#,
    );
    write_file(
        &package
            .join("a")
            .join("b")
            .join("c")
            .join("collection.json"),
        r#"{
  "schematics": {
    "package1": {
      "factory": "factory",
      "description": "Package schematic 1",
      "aliases": ["pkg1"]
    }
  }
}"#,
    );

    let collection_path = CollectionDiscovery::resolve_package_collection_path(
        "package",
        [root.join("node_modules")],
    )
    .expect("collection path");
    assert!(collection_path.ends_with(PathBuf::from("package/a/b/c/collection.json")));

    let collection =
        CustomCollection::from_package("package", [root.join("node_modules")]).expect("package");
    assert_eq!(
        collection.get_schematics(),
        vec![Schematic::new("package1", "pkg1", "Package schematic 1")]
    );
}

#[test]
fn constructs_collection_command_arguments() {
    let nest = NestCollection::new();
    let options = [
        SchematicOption::new("name", "CatsController"),
        SchematicOption::new("spec", false),
        SchematicOption::new("sourceRoot", "apps/api/src"),
    ];

    assert_eq!(
        nest.execute_command("co", &options),
        Ok(
            "@nestrs/schematics:controller --name=cats-controller --no-spec --source-root=\"apps/api/src\""
                .to_string()
        )
    );

    let custom = CustomCollection::new("@acme/schematics", Vec::new());
    assert_eq!(
        custom.execute_command_with_extra_flags("widget", &options, Some("--debug=true")),
        "@acme/schematics:widget --name=cats-controller --no-spec --source-root=\"apps/api/src\" --debug=true"
    );
}

fn fixture_root(name: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time")
        .as_nanos();
    std::env::temp_dir().join(format!("nestrs-schematics-{name}-{stamp}"))
}

fn write_file(path: &PathBuf, content: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("create fixture directory");
    fs::write(path, content).expect("write fixture");
}
