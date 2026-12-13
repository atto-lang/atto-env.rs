use std::process::{Command, Output};

fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_atto-env"))
        .env_clear()
        .env("ATTO_COMPILER", "test compiler path")
        .env("ATTO_CONTROL_TOKEN", "test-secret-sentinel")
        .args(args)
        .output()
        .expect("execute atto-env")
}

#[test]
fn list_reports_presence_without_values() {
    let out = invoke(&["list", "--json"]);
    assert!(out.status.success(), "{:?}", out);
    assert!(out.stderr.is_empty());
    let text = String::from_utf8(out.stdout).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(parsed["schema_version"], 1);
    assert_eq!(parsed["settings"].as_array().unwrap().len(), 5);
    assert_eq!(parsed["settings"][0]["name"], "ATTO_COMPILER");
    assert_eq!(parsed["settings"][0]["present"], true);
    assert!(!text.contains("test compiler path"));
    assert!(!text.contains("test-secret-sentinel"));
}

#[test]
fn explicit_get_and_missing_are_distinct() {
    let out = invoke(&["get", "ATTO_COMPILER"]);
    assert!(out.status.success(), "{:?}", out);
    assert_eq!(out.stdout, b"test compiler path\n");
    let out = invoke(&["get", "ATTO_INDEX_CLI", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let result: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(result["present"], false);
}

#[test]
fn rejects_unknown_settings_flags_and_legacy_lifecycle() {
    for args in [
        &["get", "ATTO_CONTROL_TOKEN"][..],
        &["list", "--unknown=secret"][..],
        &["list", "--allow-unknown"][..],
        &["list", "--json", "--json"][..],
        &["create"][..],
        &["get"][..],
    ] {
        let out = invoke(args);
        assert_eq!(out.status.code(), Some(2), "{:?}", args);
        assert!(out.stdout.is_empty());
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(!err.contains("secret"));
    }
}

#[test]
fn ambient_output_override_does_not_select_json() {
    let out = Command::new(env!("CARGO_BIN_EXE_atto-env"))
        .env_clear()
        .env("ATTO_ENV_JSON", "true")
        .args(["list"])
        .output().unwrap();
    assert!(out.status.success(), "{:?}", out);
    assert!(String::from_utf8(out.stdout).unwrap().starts_with("ATTO_COMPILER\t"));
}

#[test]
fn help_and_version() {
    assert!(invoke(&["--help"]).status.success());
    assert_eq!(invoke(&["--version"]).stdout, b"atto-env 0.1.0\n");
}

#[test]
fn explicit_value_output_and_absence_have_consistent_json_shape() {
    let out = invoke(&["get", "ATTO_COMPILER", "--json"]);
    assert!(out.status.success());
    let result: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(result["present"], true);
    assert_eq!(result["value"], "test compiler path");
}

#[test]
fn human_output_refuses_control_values_and_json_round_trips() {
    let value = "path\nsecond line";
    for json_mode in [false, true] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_atto-env"));
        command.env_clear().env("ATTO_COMPILER", value).args(["get", "ATTO_COMPILER"]);
        if json_mode {
            command.arg("--json");
        }
        let out = command.output().unwrap();
        if json_mode {
            assert!(out.status.success());
            let result: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(result["value"], value);
        } else {
            assert_eq!(out.status.code(), Some(2));
            assert!(out.stdout.is_empty());
            assert!(!String::from_utf8(out.stderr).unwrap().contains(value));
        }
    }
}

#[test]
fn empty_is_present_not_missing() {
    let out = Command::new(env!("CARGO_BIN_EXE_atto-env"))
        .env_clear().env("ATTO_COMPILER", "")
        .args(["get", "ATTO_COMPILER", "--json"]).output().unwrap();
    assert!(out.status.success());
    let result: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(result["present"], true);
    assert_eq!(result["value"], "");
}
