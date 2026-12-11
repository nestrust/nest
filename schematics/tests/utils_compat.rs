use schematics::formatting::{format_files, format_text};
use schematics::module_declarator::{
    DeclarationOptions, StaticOptions, declare_import, declare_metadata, declare_module,
    find_module_file,
};
use schematics::object_sorting::sort_object_by_keys;
use schematics::{GeneratedFile, normalize_to_kebab_or_snake_case, parse_name, relative_path};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_root(test_name: &str) -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be after unix epoch")
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "nestrs-schematics-utils-{test_name}-{}-{unique}",
        std::process::id()
    ));
    fs::create_dir_all(&root).expect("temp root should be created");
    root
}

fn write_file(root: &Path, relative: &str, contents: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("test file should have a parent"))
        .expect("test parent directory should be created");
    fs::write(path, contents).expect("test file should be written");
}

fn declaration_options(
    metadata: &str,
    element_type: Option<&str>,
    name: &str,
    path: &str,
    module: &str,
    symbol: Option<&str>,
) -> DeclarationOptions {
    DeclarationOptions {
        metadata: metadata.to_string(),
        element_type: element_type.map(str::to_string),
        name: name.to_string(),
        class_name: None,
        path: PathBuf::from(path),
        module: PathBuf::from(module),
        symbol: symbol.map(str::to_string),
        static_options: None,
    }
}

#[test]
fn name_parser_matches_upstream_location_cases() {
    // Upstream: name.parser.test.ts. Rust stores paths without Angular's leading slash.
    let no_path = parse_name("foo", None);
    assert_eq!(no_path.name, "foo");
    assert_eq!(no_path.path, PathBuf::new());

    let just_name = parse_name("foo", Some(Path::new("baz")));
    assert_eq!(just_name.name, "foo");
    assert_eq!(just_name.path, PathBuf::from("baz"));

    let sub_dir = parse_name("bar/foo", Some(Path::new("baz")));
    assert_eq!(sub_dir.name, "foo");
    assert_eq!(sub_dir.path, PathBuf::from("baz/bar"));

    let parent = parse_name("../foo", Some(Path::new("bar/baz")));
    assert_eq!(parent.name, "foo");
    assert_eq!(parent.path, PathBuf::from("bar"));
}

#[test]
fn path_solver_returns_relative_module_import_path() {
    // Upstream: path.solver.test.ts.
    assert_eq!(
        relative_path(
            Path::new("/src/app.module.ts"),
            Path::new("/src/foo/foo.module")
        ),
        "./foo/foo.module"
    );
}

#[test]
fn object_sorting_returns_keys_in_stable_sorted_order() {
    // Upstream: object-sorting.test.ts. Rust returns a BTreeMap instead of mutating an object.
    let sorted = sort_object_by_keys([
        ("z".to_string(), "z"),
        ("b".to_string(), "b"),
        ("c".to_string(), "c"),
        ("a".to_string(), "a"),
    ]);

    assert_eq!(
        sorted.keys().cloned().collect::<Vec<_>>(),
        vec!["a", "b", "c", "z"]
    );
}

#[test]
fn module_finder_discovers_nearest_ts_or_js_module_file() {
    // Upstream: module.finder.test.ts. Rust finder works against disk paths.
    let root = temp_root("module-finder");
    write_file(&root, "src/app.module.ts", "app module content");
    write_file(&root, "src/foo/foo.module.ts", "foo module content");
    write_file(
        &root,
        "src/foo/foo.module.ts.swp",
        "swap file should be ignored",
    );

    assert_eq!(
        find_module_file(&root, Path::new("src/foo/name")),
        Some(PathBuf::from("src/foo/foo.module.ts"))
    );
    assert_eq!(
        find_module_file(&root, Path::new("src/other/name")),
        Some(PathBuf::from("src/app.module.ts"))
    );

    let js_root = temp_root("module-finder-js");
    write_file(&js_root, "src/app.module.js", "app module content");
    assert_eq!(
        find_module_file(&js_root, Path::new("src/foo")),
        Some(PathBuf::from("src/app.module.js"))
    );

    let empty_root = temp_root("module-finder-empty");
    assert_eq!(find_module_file(&empty_root, Path::new("src/foo")), None);

    let _ = fs::remove_dir_all(root);
    let _ = fs::remove_dir_all(js_root);
    let _ = fs::remove_dir_all(empty_root);
}

#[test]
fn module_import_declarator_adds_relative_imports_after_existing_imports() {
    // Upstream: module-import.declarator.test.ts.
    let content = "import {\n  Module,\n  Helper,\n} from '@nestjs/common';\n\n@Helper()\n@Module({})\nconst x = \" from \";\nexport class FooModule {}\n";
    let options = declaration_options(
        "imports",
        Some("module"),
        "bar",
        "/src/foo/bar",
        "/src/foo/foo.module.ts",
        Some("BarModule"),
    );

    let updated = declare_import(content, &options, "BarModule");

    assert!(updated.contains(
        "} from '@nestjs/common';\nimport { BarModule } from './bar/bar.module';\n\n@Helper()"
    ));
    assert!(updated.contains("const x = \" from \";"));
}

#[test]
fn module_metadata_declarator_inserts_new_and_existing_metadata() {
    // Upstream: module-metadata.declarator.test.ts and metadata.manager.test.ts.
    let empty_module =
        "import { Module } from '@nestjs/common';\n\n@Module({})\nexport class FooModule {}\n";
    assert_eq!(
        declare_metadata(empty_module, "imports", "BarModule"),
        "import { Module } from '@nestjs/common';\n\n@Module({\n  imports: [BarModule]\n})\nexport class FooModule {}\n"
    );

    let with_other_metadata = "import { Module } from '@nestjs/common';\n\n@Module({\n  controllers: [FooController]\n})\nexport class FooModule {}\n";
    assert_eq!(
        declare_metadata(with_other_metadata, "imports", "BarModule"),
        "import { Module } from '@nestjs/common';\n\n@Module({\n  controllers: [FooController],\n  imports: [BarModule]\n})\nexport class FooModule {}\n"
    );

    let with_existing_imports = "import { Module } from '@nestjs/common';\n\n@Module({\n  imports: [BazModule]\n})\nexport class FooModule {}\n";
    assert_eq!(
        declare_metadata(with_existing_imports, "imports", "BarModule"),
        "import { Module } from '@nestjs/common';\n\n@Module({\n  imports: [BazModule, BarModule]\n})\nexport class FooModule {}\n"
    );

    assert_eq!(
        declare_metadata(with_existing_imports, "imports", "BazModule"),
        with_existing_imports
    );
    assert_eq!(
        declare_metadata("export class FooModule {}\n", "imports", "BarModule"),
        "export class FooModule {}\n"
    );
}

#[test]
fn module_declarator_adds_import_and_metadata_together() {
    // Upstream: module.declarator.test.ts.
    let content =
        "import { Module } from '@nestjs/common';\n\n@Module({})\nexport class FooModule {}\n";
    let options = declaration_options(
        "imports",
        Some("module"),
        "bar",
        "/src/foo/bar",
        "/src/foo/foo.module.ts",
        None,
    );

    assert_eq!(
        declare_module(content, &options),
        "import { Module } from '@nestjs/common';\nimport { BarModule } from './bar/bar.module';\n\n@Module({\n  imports: [BarModule]\n})\nexport class FooModule {}\n"
    );

    let no_type = declaration_options("providers", None, "foo", "/src/foo", "/src/foo.ts", None);
    assert_eq!(
        declare_module(content, &no_type),
        "import { Module } from '@nestjs/common';\nimport { Foo } from './foo/foo';\n\n@Module({\n  providers: [Foo]\n})\nexport class FooModule {}\n"
    );
}

#[test]
fn module_metadata_static_options_are_kept_on_options_for_adapter_compatibility() {
    // Upstream dynamic-expression cases use staticOptions; Rust exposes the option shape while
    // the current text fallback inserts the resolved symbol.
    let mut options = declaration_options(
        "imports",
        Some("module"),
        "bar",
        "/src/foo",
        "/src/foo/foo.module.ts",
        Some("BarModule"),
    );
    options.static_options = Some(StaticOptions {
        name: "forRoot".to_string(),
        value: "{ test: true, prop: 1 }".to_string(),
    });

    assert_eq!(options.static_options.as_ref().unwrap().name, "forRoot");
    assert_eq!(
        declare_metadata(
            "import { Module } from '@nestjs/common';\n\n@Module({})\nexport class FooModule {}\n",
            &options.metadata,
            options.symbol.as_deref().unwrap()
        ),
        "import { Module } from '@nestjs/common';\n\n@Module({\n  imports: [BarModule]\n})\nexport class FooModule {}\n"
    );
}

#[test]
fn formatting_normalizes_names_and_file_contents() {
    // Upstream: formatting.test.ts covers normalizeToKebabOrSnakeCase.
    assert_eq!(
        normalize_to_kebab_or_snake_case("camelCaseString"),
        "camel-case-string"
    );
    assert_eq!(
        normalize_to_kebab_or_snake_case("string with spaces"),
        "string-with-spaces"
    );
    assert_eq!(
        normalize_to_kebab_or_snake_case("string_with_underscores"),
        "string_with_underscores"
    );
    assert_eq!(normalize_to_kebab_or_snake_case(""), "");
    assert_eq!(
        normalize_to_kebab_or_snake_case("  leading and trailing spaces  "),
        "leading-and-trailing-spaces"
    );

    let mut files = vec![GeneratedFile {
        path: PathBuf::from("src/main.ts"),
        contents: "const a = 1;  \r\nconst b = 2;\t".to_string(),
    }];
    format_files(&mut files).expect("generated files should format");
    assert_eq!(files[0].contents, "const a = 1;\nconst b = 2;\n");

    assert_eq!(format_text("notes.txt", "keep trailing  "), "keep trailing");
}
