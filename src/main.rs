use std::{env, fs, process};
fn main() {
    let path = match env::args().nth(1) { Some(p) => p, None => { eprintln!("usage: json-validator <file.json>"); process::exit(2); } };
    let text = match fs::read_to_string(&path) { Ok(s) => s, Err(e) => { eprintln!("{path}: {e}"); process::exit(1); } };
    match serde_json::from_str::<serde_json::Value>(&text) {
        Ok(value) => { println!("valid JSON"); println!("root type: {}", match value { serde_json::Value::Null => "null", serde_json::Value::Bool(_) => "boolean", serde_json::Value::Number(_) => "number", serde_json::Value::String(_) => "string", serde_json::Value::Array(_) => "array", serde_json::Value::Object(_) => "object" }); }
        Err(e) => { eprintln!("{path}:{}:{}: {}", e.line(), e.column(), e); process::exit(1); }
    }
}
