//! End-to-end tests that run the real `skyd` binary and assert on its JSON envelopes.

use std::{
    fs,
    path::PathBuf,
    process::Command,
};

use serde_json::Value;

struct Env {
    root: PathBuf,
    data: PathBuf,
    sysroot: PathBuf,
}

fn env(name: &str) -> Env {
    let base = std::env::temp_dir().join(format!(
        "zram-skyd-cli-{name}-{}-{}",
        std::process::id(),
        nanos()
    ));
    let root = base.join("module");
    fs::create_dir_all(root.join("bin")).unwrap();
    fs::write(
        root.join("module.prop"),
        "id=zram-module\nname=ZRAM Module\n",
    )
    .unwrap();
    let env = Env {
        data: base.join("data"),
        sysroot: base.join("sys"),
        root,
    };
    fs::create_dir_all(&env.sysroot).unwrap();
    env
}

fn nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos()
}

fn command(env: &Env) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_skyd"));
    command
        .env("SKY_INTEGRITY_SUITE_ROOT", &env.root)
        .env("SKY_INTEGRITY_SUITE_DATA_ROOT", &env.data)
        .env("SKY_INTEGRITY_SUITE_SYSROOT", &env.sysroot);
    command
}

fn run(env: &Env, args: &[&str]) -> Value {
    let output = command(env).args(args).output().unwrap();
    assert!(
        output.status.success(),
        "command {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn every_envelope_reports_api_version() {
    let env = env("api");
    let payload = run(&env, &["zram", "status", "--json"]);
    assert_eq!(payload["ok"], true);
    assert_eq!(payload["api"], 1);
    assert_eq!(payload["command"], "zram.status");
}

#[test]
fn features_manifest_lists_every_registered_tool() {
    let env = env("features");
    let payload = run(&env, &["features"]);
    assert_eq!(payload["command"], "features");
    let ids: Vec<&str> = payload["data"]["features"]
        .as_array()
        .unwrap()
        .iter()
        .map(|feature| feature["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["system", "zram"]);
    assert_eq!(payload["data"]["api"], 1);
}

#[test]
fn usage_errors_are_json_envelopes() {
    let env = env("usage");
    let output = command(&env)
        .args(["zram", "no-such-command"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let payload: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(payload["ok"], false);
    assert_eq!(payload["error"]["code"], "usage_error");
}

#[test]
fn system_artifacts_reports_runtime_paths() {
    let env = env("artifacts");
    let payload = run(&env, &["system", "artifacts"]);
    assert_eq!(payload["command"], "system.artifacts");
    assert!(
        payload["data"]["log_path"]
            .as_str()
            .unwrap()
            .ends_with("skyd.log")
    );
}
