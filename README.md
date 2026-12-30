# rust-json-validator

A small command-line JSON syntax validator with line and column diagnostics.

## Run

```sh
cargo run -- config.json
cargo test
```

Pass one file path. The program prints the JSON root type when valid and exits non-zero with the parser location when invalid. It does not modify input files.

## License

MIT.
