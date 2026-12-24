Follow the branching model and workflow in [CONTRIBUTING.md](CONTRIBUTING.md).

## Rules
- Never commit, push, tag or open pull requests unless explicitly asked. A human must review all changes first.
- Write new code, comments and documentation in British English. Keep existing identifiers, CLI options, API fields and file names as they are.

## Checks
Run these before finishing, and report any that fail or can't be run:

- `cargo fmt --check`
- `cargo clippy --all-targets`
- `cargo test`