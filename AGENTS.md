# Repository Guidelines

## Project Structure

`SourceCode/` is the Rust 2024 Cargo workspace. Keep CLI wiring in
`rusttool/src/main.rs`, argument parsing in `commands/src/`, and file
processing in `inboxes/src/`. These paths are relative to `SourceCode/`.
`DevelopmentTools/` contains build scripts, `Support/` holds notes and task
ideas, and `.vscode/` contains editor build and debug settings.

## Build, Test, and Run

Use stable Rust and install the Visual Studio C++ build tools on Windows.
From `SourceCode/`, run:

- `cargo build --workspace` to build the workspace.
- `cargo test --workspace` to run all tests for the current platform.
- `cargo run -p rusttool -- process --dry-run` to preview file moves into
  `Data/Inbox` under your profile. Running `process` without `--dry-run`
  moves real files.

From the repository root, use `DevelopmentTools\build.cmd` on Windows or
`bash DevelopmentTools/build.sh` on Unix. Pass `clean` to remove build output.

## Coding Style

Use four spaces, LF line endings, and an 80-column limit in Rust files. Match
the existing Allman brace style and use `cargo +nightly fmt` from `SourceCode/`
to apply `rustfmt.toml`. Use descriptive `snake_case` names for functions and
variables, spell out words, and keep one operation per line. Use tabs in
`.cmd` and `.sh` files and CRLF line endings in `.cmd` files.

## Testing

Use Rust's built-in `#[test]` framework. Place unit tests in the relevant
crate's `src/tests.rs` and inbox filesystem scenarios in
`SourceCode/inboxes/tests/integration.rs`. Name tests for the behavior they
verify, such as `dry_run_moves_nothing`. Use temporary directories for file
operations and gate platform-specific cases with `#[cfg(windows)]` or
`#[cfg(unix)]`. Run `cargo test -p inboxes --test integration` for inbox
integration tests. The repository specifies no numeric coverage target.

## Commits and Pull Requests

Use short, imperative, title-case commit subjects such as `Add Dry Run
Option`. Fork the repository, create a branch such as `feature/inbox-preview`,
and open a pull request that describes the change and reports the tests run.
Link a related issue when one exists.
