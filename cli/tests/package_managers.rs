use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use cli::package_managers::{PackageManager, PackageManagerFactory, detect_package_manager};

#[test]
fn detects_npm_when_no_supported_lock_file_exists() {
    let directory = temp_directory("no-lock");

    assert_eq!(
        detect_package_manager(&directory).unwrap(),
        PackageManager::Npm
    );

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn detects_yarn_lock_file() {
    let directory = temp_directory("yarn-lock");
    touch(directory.join("yarn.lock"));

    assert_eq!(
        detect_package_manager(&directory).unwrap(),
        PackageManager::Yarn
    );

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn detects_pnpm_lock_file() {
    let directory = temp_directory("pnpm-lock");
    touch(directory.join("pnpm-lock.yaml"));

    assert_eq!(
        detect_package_manager(&directory).unwrap(),
        PackageManager::Pnpm
    );

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn prioritizes_yarn_over_pnpm_when_both_lock_files_exist() {
    let directory = temp_directory("all-locks");
    touch(directory.join("pnpm-lock.yaml"));
    touch(directory.join("package-lock.json"));
    touch(directory.join("yarn.lock"));

    assert_eq!(
        detect_package_manager(&directory).unwrap(),
        PackageManager::Yarn
    );

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn factory_falls_back_to_npm_when_directory_cannot_be_read() {
    let directory = temp_directory("missing");
    fs::remove_dir_all(&directory).unwrap();

    let client = PackageManagerFactory::find_in_dir(directory);

    assert_eq!(client.manager(), PackageManager::Npm);
}

#[test]
fn creates_compatible_command_strings_for_package_managers() {
    let npm = PackageManagerFactory::create_manager(PackageManager::Npm);
    let yarn = PackageManagerFactory::create_manager(PackageManager::Yarn);
    let pnpm = PackageManagerFactory::create_manager(PackageManager::Pnpm);

    assert_eq!(
        npm.add_production_command(&["@nestrs/core"], "latest")
            .command,
        "install --save @nestrs/core@latest"
    );
    assert_eq!(
        yarn.add_production_command(&["@nestrs/core"], "latest")
            .command,
        "add @nestrs/core@latest"
    );
    assert_eq!(
        pnpm.install_command("api").command,
        "install --strict-peer-dependencies=false --reporter=silent"
    );
    assert_eq!(
        yarn.delete_development_command(&["jest"]).command,
        "remove -D jest"
    );
}

fn temp_directory(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let directory = std::env::temp_dir().join(format!("cli-{label}-{nanos}"));
    fs::create_dir(&directory).unwrap();
    directory
}

fn touch(path: impl AsRef<Path>) {
    File::create(path).unwrap();
}
