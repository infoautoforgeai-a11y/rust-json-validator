# Ecosystem Integration Guide

How to integrate `rust-json-validator` into your Rust projects — both in CI
pipelines and from local build/test tooling.

> **Scope note:** This repository is currently a **command-line tool only**. The crate
> builds a single binary from `src/main.rs`; there is no `src/lib.rs` and `Cargo.toml`
> defines no library target, so the crate does **not** expose a reusable library API
> today. This guide therefore documents **CLI integration only**. If a library target
> is added later, this document should be updated accordingly.

## What the tool does

`rust-json-validator` validates the JSON *syntax* of a single file and prints
diagnostics. Implementation detail: it reads the file and parses it with
`serde_json::from_str`.

- On success it prints to **stdout**:
  - `valid JSON`
  - `root type: ...` where the value is one of `null`, `boolean`, `number`,
    `string`, `array`, `object`.
- On a syntax error it prints to **stderr** in the format `path:LINE:COLUMN: message`
  (the `path` is the file argument you passed) and exits with code `1`.
- If the file cannot be read, it prints the I/O error to stderr and exits with code `1`.
- If no file argument is given, it prints a usage message to stderr and exits with
  code `2`.

### Exit codes

| Exit code | Meaning |
| --------- | ---------------------------------------------- |
| `0` | JSON is valid |
| `1` | Invalid JSON, or the file could not be read |
| `2` | Missing file argument (usage error) |

The tool never modifies the input file, and it checks syntax only — it does **not**
validate against a JSON Schema.

## Local / CLI usage

Build once:

```sh
cargo build --release
```

Run against any JSON file (the binary name is `rust-json-validator`):

```sh
cargo run -- config.json
./target/release/rust-json-validator config.json
```

Valid input:

```console
$ cargo run -- config.json
valid JSON
root type: object
```

Invalid input (note the `file:line:column:` diagnostic on stderr):

```console
$ cargo run -- broken.json
broken.json:3:5: expected value at line 3 column 5
$ echo $?
1
```

## CI integration (GitHub Actions)

The repository's own CI (`.github/workflows/ci.yml`) simply builds and tests the tool
(`cargo fmt --all`, `cargo test --all-targets`). Below is a **minimal, self-contained
example for a consumer project**: install the tool from this repository with
`cargo install --git` and run it over your JSON fixtures.

```yaml
name: Validate JSON
on: [push, pull_request]

jobs:
  json:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install rust-json-validator
        run: cargo install --git https://github.com/infoautoforgeai-a11y/rust-json-validator

      - name: Validate JSON files
        run: rust-json-validator path/to/config.json
```

That step fails the job (non-zero exit) if the file is invalid, and the
`path:LINE:COLUMN: message` diagnostic appears in the workflow log.

### Validating every JSON file

A slightly larger variant walks the repository and reports every failure instead of
stopping at the first one, using GitHub Actions error annotations:

```yaml
      - name: Validate all JSON files
        run: |
          status=0
          while IFS= read -r -d '' file; do
            if ! rust-json-validator "$file"; then
              echo "::error file=$file::JSON syntax invalid: $file"
              status=1
            fi
          done
          exit $status
```

(Feed it file paths, e.g. `find . -name '*.json' -not -path './target/*' -print0 |`.)

### Validating a file generated earlier in the job

```yaml
      - name: Generate and validate
        run: |
          printf '{ "generated": true }\n' > generated-config.json
          rust-json-validator generated-config.json
```

### Reproducibility tips

- Pin the tool to a commit or tag for reproducible builds:
  `cargo install --git https://github.com/infoautoforgeai-a11y/rust-json-validator --rev 5dfee58`
  (use the full commit hash you want to track).
- If the crate is published to crates.io in the future, prefer
  `cargo install rust-json-validator`.
- The tool is only a syntax checker; pair it with a JSON Schema validator if you also
  need structural/schema validation.

## Using it from Rust code (shelling out)

Because there is no library API yet, a `build.rs` script or integration test that wants
this check must invoke the binary via `std::process::Command`. Exit status `0` means the
JSON parsed; otherwise stderr carries the `path:LINE:COLUMN: message` diagnostic:

```rust
use std::process::Command;

fn validate_json(path: &str) -> Result&lt;(), String&gt; {
    let output = Command::new("rust-json-validator")
        .arg(path)
        .output()
        .map_err(|e| format!("failed to run validator: {e}"))?;

    if output.status.success() {
        // stdout contains "valid JSON" and "root type: ..."
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim_end().to_string())
    }
}
```

Example in an integration test:

```rust
#[test]
fn fixture_is_valid_json() {
    validate_json("tests/fixtures/config.json")
        .unwrap_or_else(|e| panic!("config.json failed validation:\n{e}"));
}
```

## FAQ

**Q: Can I depend on this crate as a library (`use rust_json_validator::...`)?**
Not currently — the package only defines a binary target (`src/main.rs`). Use the CLI as
shown above, and watch the repository for a future library target.

**Q: Does it support schemas, multiple files, or stdin?**
No. It takes exactly one file path argument, checks syntax only, and never writes to the
input file.

**Q: How do I detect failures in scripts?**
Check the exit code: `0` is valid, `1` means invalid JSON or unreadable file, `2` means a
usage error (no file argument).
