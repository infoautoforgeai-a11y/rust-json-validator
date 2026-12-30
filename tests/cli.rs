use std::{fs, process::Command};
#[test] fn validates_json_file() {
 let path = std::env::temp_dir().join(format!("validator-{}.json", std::process::id()));
 fs::write(&path, r#"{"ok":true}"#).unwrap();
 let out = Command::new(env!("CARGO_BIN_EXE_rust-json-validator")).arg(&path).output().unwrap();
 let _ = fs::remove_file(path);
 assert!(out.status.success());
 assert!(String::from_utf8_lossy(&out.stdout).contains("valid JSON"));
}
