# Contributing

Thank you for helping improve rust-json-validator.

## Before you start
- Read the README and existing tests.
- Search open and closed issues to avoid duplicate work.
- For substantial changes, open an issue first so maintainers can agree on the approach.
- Be respectful and follow the Code of Conduct.

## Development
1. Install a current stable Rust toolchain with rustup.
2. Fork the repository and create a focused branch.
3. Make a small, reviewable change.
4. Add or update tests for behavior changes.
5. Run the checks locally:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
```

6. Open a pull request against `main`. Explain the problem, the solution, and how you tested it.

## Good first contributions
Documentation improvements, additional test cases, clearer error messages, edge-case handling, and reproducible bug reports are welcome. Please do not submit generated or unrelated bulk changes.

## Pull request expectations
- Keep each PR focused on one change.
- Include tests when practical.
- Do not introduce breaking changes without discussion.
- Never include secrets, credentials, or personal data.

All contributions are reviewed by maintainers. Submission does not guarantee acceptance or merge.
