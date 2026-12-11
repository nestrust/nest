use std::{
    env, fs,
    hint::black_box,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use config::{ConfigFactoryRegistration, ConfigModule, ConfigModuleOptions, ConfigService};
use serde_json::{Map, Value, json};

static TEMP_ID: AtomicUsize = AtomicUsize::new(0);

const DEFAULT_ITERATIONS: usize = 1_000;

#[test]
#[ignore]
fn parse_dotenv_benchmark() {
    let body = dotenv_body(250);
    run_benchmark("parse dotenv", iterations(), || {
        let parsed = config::utils::parse_dotenv(black_box(body.as_bytes())).unwrap();
        black_box(parsed.len());
    });
}

#[test]
#[ignore]
fn load_config_benchmark() {
    let path = temp_env_path("load");
    fs::write(&path, dotenv_body(100)).unwrap();

    run_benchmark("load config", iterations(), || {
        let options = ConfigModuleOptions {
            ignore_env_vars: true,
            env_file_path: Some(config::EnvFilePath::Single(path.clone())),
            load: vec![
                load_registration("database", 25),
                load_registration("feature.flags", 25),
            ],
            ..Default::default()
        };
        let service = ConfigModule::create_config_service(black_box(&options)).unwrap();
        black_box(service.is_cache_enabled());
    });

    let _ = fs::remove_file(path);
}

#[test]
#[ignore]
fn get_config_benchmark() {
    let mut service = ConfigService::new(json!({
        "database": {
            "host": "localhost",
            "port": 5432,
            "pool": { "min": 2, "max": 20 }
        },
        "feature": {
            "flags": {
                "alpha": true,
                "beta": false
            }
        }
    }));
    service.set_cache_enabled(true);
    service.set_skip_process_env(true);

    run_benchmark("get config", iterations() * 10, || {
        black_box(service.get(black_box("database.pool.max")));
        black_box(service.get(black_box("feature.flags.alpha")));
    });
}

#[test]
#[ignore]
fn set_config_benchmark() {
    let mut service = ConfigService::new(json!({
        "feature": {
            "flags": {
                "alpha": false
            }
        }
    }));
    service.set_cache_enabled(true);

    run_benchmark("set config", iterations(), || {
        service
            .set(black_box("feature.flags.alpha"), black_box(json!(true)))
            .unwrap();
        black_box(service.get("feature.flags.alpha"));
    });

    unsafe {
        env::remove_var("feature.flags.alpha");
    }
}

fn run_benchmark(name: &str, iterations: usize, mut body: impl FnMut()) {
    let started = Instant::now();
    for _ in 0..iterations {
        body();
    }
    report(name, iterations, started.elapsed());
}

fn report(name: &str, iterations: usize, elapsed: Duration) {
    let total_ns = elapsed.as_nanos();
    let ns_per_iter = total_ns / iterations.max(1) as u128;
    println!("{name}: {iterations} iterations in {elapsed:?} ({ns_per_iter} ns/iter)");
}

fn iterations() -> usize {
    env::var("NESTRS_CONFIG_BENCH_ITERS")
        .ok()
        .and_then(|value| value.parse().ok())
        .filter(|value| *value > 0)
        .unwrap_or(DEFAULT_ITERATIONS)
}

fn dotenv_body(entries: usize) -> String {
    let mut body = String::new();
    body.push_str("HOST=localhost\nPORT=3000\nURL=http://${HOST}:${PORT}\n");
    for index in 0..entries {
        body.push_str(&format!("CONFIG_KEY_{index}=value_{index}\n"));
    }
    body
}

fn load_registration(token: &'static str, entries: usize) -> ConfigFactoryRegistration {
    ConfigFactoryRegistration::new(token, move || {
        let mut object = Map::new();
        for index in 0..entries {
            object.insert(
                format!("key_{index}"),
                Value::String(format!("value_{index}")),
            );
        }
        object
    })
}

fn temp_env_path(name: &str) -> PathBuf {
    let unique = TEMP_ID.fetch_add(1, Ordering::SeqCst);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    env::temp_dir().join(format!("nestrs_config_bench_{name}_{nanos}_{unique}.env"))
}
