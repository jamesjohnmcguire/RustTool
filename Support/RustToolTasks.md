# RustTool Tasks

Work is done in small, focused iterations. Each iteration covers one aspect
and becomes one commit. Fixes that touch several layers are split into
separate iterations.

Status: `[ ]` to do, `[x]` done, `[-]` dropped.

## Phase 1 - Infrastructure

- [x] **1.1 Fix build.cmd**
  - Change to `SourceCode` (where `Cargo.toml` lives), not the repo root.
  - Remove the stale `msbuild.exe` message.
  - Only run `cargo clean` when `clean` is passed. Stop running it on
    every build.
- [x] **1.2 Add build.sh**
  - Mirror build.cmd for Git Bash and Unix.
  - Note: in Git Bash, `/usr/bin/link` shadows the MSVC `link.exe`, so
    `cargo test` fails to link there. Builds that link must be run from
    PowerShell, cmd or a VS Developer prompt on Windows.
- [x] **1.3 Clean up Cargo manifests**
  - Remove unused `rand` from `inboxes` and `rusttool`.
  - Remove the commented-out `hello-rust` block in the workspace
    `Cargo.toml`.
- [x] **1.4 Rewrite README.md**
  - Replace the ApiTest / PHPUnit text with a description of RustTool,
    build steps and usage.
- [x] **1.5 Add rustfmt.toml**
  - Keep the Allman brace style (`brace_style`, `control_brace_style` =
    `AlwaysNextLine`). These settings need nightly rustfmt.
  - Match `max_width` to `.editorconfig` (80).
- [x] **1.6 Apply formatting**
  - Bring the code in line with `cargo +nightly fmt`, one type of change
    per commit, so later diffs only show real changes.
  - [x] 1.6a Write empty match arms as `=> ()`. Avoids rustfmt putting
    `{}` on its own line.
  - [x] 1.6b Put struct literal braces on the same line (`Self {`).
    rustfmt has no setting for this. Accepted for now, may revisit later
    (alternative: `#[rustfmt::skip]` on constructors).
  - [x] 1.6c Sort `use` statements.
  - [x] 1.6d Brace and block layout in `inboxes`. Opening braces on their
    own line, one-line `if`/`else` blocks expanded. Run rustfmt with a very
    wide `max_width`, so no lines are wrapped yet.
  - [x] 1.6e Join short multi-line expressions that fit on one line.
  - [x] 1.6f Wrap lines at 80 columns, with a full `cargo +nightly fmt`.
    After this, `cargo +nightly fmt --check` passes.
  - [x] 1.6g Wrap comments and string literals over 80 columns, which
    rustfmt leaves alone.
- [ ] **1.7 Fix default clippy warnings**
  - Fix warnings from plain `cargo clippy --all-targets`, one lint per
    commit.
  - [x] 1.7a `collapsible_if` in `command_line.rs`. Move calls into named
    variables between the nested `if`s, instead of merging the conditions.
  - [x] 1.7b `needless_borrow` in `inboxes/src/lib.rs`.
  - [x] 1.7c `bool_assert_comparison` in an `inboxes` test.
  - [ ] 1.7d `unnecessary_map_or` in `main.rs`.
  - Deferred: putting all assignments ahead of one combined `if` (needs
    `Option` combinators where values depend on each other).
- [ ] **1.8 Decide on stricter clippy lints**
  - Choose which `clippy::pedantic` lints to adopt, and set them in
    `[workspace.lints]` so every crate shares them.
- [ ] **1.9 Remove placeholder and duplicate code**
  - Remove the `it_works` test, the `inbox()` stub and its test, and the
    test-only `is_skip_error`.
  - Remove the unit tests in `inboxes/src/lib.rs` that duplicate
    `tests/integration.rs`.
- [ ] **1.10 Use tempfile in tests**
  - Unique temp folders that are deleted afterwards. Fixes folder-name
    collisions when tests run in parallel, and the leftover
    `rusttool_*` folders in `%TEMP%`.
- [ ] **1.11 Optional: GitHub Actions CI**
  - Build, test, clippy and format check on Windows and Linux.

- [x] **1.12 Normalize line endings**
  - `.gitattributes` forces LF for all text files, overriding each
    machine's `core.autocrlf`. Batch files use CRLF.
- [ ] **1.13 Separate test sections with blank lines**
  - One blank line between the arrange, act and assert sections of each
    test. Best done after 1.9 and 1.10, which remove or rewrite several
    tests.
- [x] **1.14 Move unit tests into their own files**
  - `#[cfg(test)] mod tests;` in `lib.rs`, with the tests in `src/tests.rs`.
    Keeps access to private functions, unlike `tests/`. One commit per
    crate, as a pure move.
  - [x] 1.14a `inboxes`
  - [x] 1.14b `commands`

## Phase 2 - Safety

- [ ] **2.1 Require an explicit command**
  - Running `rusttool` with no arguments currently processes the inboxes.
    With no command, print usage and exit.
- [ ] **2.2 Fix the exit code on failure**
  - `error_exit` only exits in strict mode, so failures exit with 0.
- [ ] **2.3 Add --dry-run**
  - Print what would be moved, without moving anything.
- [ ] **2.4 Skip hidden and system files** (priority, in progress)
  - [x] 2.4a Skip items with the Hidden or System attribute (Windows), and
    names starting with `.` (all platforms). Covers `desktop.ini`.
    Exception: thumbnail caches (`Thumbs.db`, `ehthumbs.db`) are moved,
    as Windows rebuilds them.
  - [x] 2.4b Tests.
- [ ] **2.5 Add an exclude list** (priority)
  - [x] 2.5a List in the code, matched ignoring case. Defaults, taken from
    the temporary `Data\Inbox\InboxesExclude` folder:
    `BiglyBT Downloads`, `Custom Office Templates`, `Default Project`,
    `IISExpress`, `My Web Sites`, `Outlook Files`, and any name starting
    with `Visual Studio`.
  - Also `desktop.ini` by name, as a backup to 2.4a for copies that have
    lost their attributes.
  - [ ] 2.5b Tests.
  - Not excluded: `Main` (a one-off, should be moved).
  - Unconfirmed candidates: `WindowsPowerShell`, `PowerShell`,
    `My Games`, `Zoom`.
- [ ] **2.6 Handle OneDrive cloud-only files**
  - Skip them, or make the behaviour a choice.
- [ ] **2.7 Fix mixed path separators**
  - Build the source paths with `.join()` per part. Stops paths like
    `C:\Users\Name\OneDrive/Documents`.

## Phase 3 - Error handling in inboxes

- [ ] **3.1 Split process_entry into smaller functions**
  - Remove the duplicated folder and file branches. No change in
    behaviour.
- [ ] **3.2 Decide ignore_errors in one place**
  - `process_entry` always returns an error with context. The loop decides
    whether to warn and continue, or stop.
- [ ] **3.3 Apply strict mode consistently**
  - Unreadable source folders and folder entries currently continue even
    in strict mode.
- [ ] **3.4 Fix error messages**
  - In strict mode, stop saying "skipping" when the run actually stops.
  - Show the target path in "Destination exists".
  - Keep the original error text.
  - Print paths with `display()` instead of `{:?}`.
- [ ] **3.5 Decide what strict means**
  - Option: always continue, print a summary, exit non-zero if anything
    failed.

## Phase 4 - Safe moves

- [ ] **4.1 Use try_exists**
  - `exists()` hides permission errors.
- [ ] **4.2 Only fall back to copying for different-drive errors**
  - Match `ErrorKind::CrossesDevices` instead of every other error.
- [ ] **4.3 Close the gap between checking and moving**
  - `rename` silently overwrites an existing file. Use a move that refuses
    to overwrite.
- [ ] **4.4 Handle a failed folder copy**
  - A partly copied folder blocks later runs.
- [ ] **4.5 Configurable conflict handling**
  - Skip, rename, merge or overwrite.

## Phase 5 - Argument parser

- [ ] **5.1 Error on a missing option value**
  - For example `--output` at the end of the line.
- [ ] **5.2 Don't take an option as a value**
  - For example `--output --strict`.
- [ ] **5.3 Support `--option=value`**
- [ ] **5.4 Support `--` as end of options**
- [ ] **5.5 Return a Result with error details**
  - Replace the `valid_arguments` true/false.
- [ ] **5.6 Replace does_option_exist(short, long)**
  - Use a single `has_option(long_name)`.
- [ ] **5.7 Add help and usage output**
  - Use `Command.description`.
- [ ] **5.8 Check definitions**
  - Detect duplicate command and option names, and repeated options.
- [ ] **5.9 Optional: combined short options**
  - For example `-sv`.
- [ ] **5.10 Make struct fields private**
  - Add getters where needed.

## Phase 6 - Tests

- [ ] **6.1 Test successful file and folder moves**
- [ ] **6.2 Test strict mode**
- [ ] **6.3 Make the permission tests check outcomes**
  - Check that the protected folder stayed in place, not just that the
    run returned `Ok`.
- [ ] **6.4 Add parser edge-case tests**
  - One test per item in Phase 5.

## Phase 7 - Later

- [ ] **7.1 Switch output to log and env_logger**
- [ ] **7.2 Write a report of skipped items**
  - For example `--report <path>`.
- [ ] **7.3 Move settings into a config file**
  - Source folders, destination and the exclude list (2.5). Then the
    temporary `InboxesExclude` folder can go.
- [ ] **7.4 Optional: replace the parser with clap**
- [ ] **7.5 Revisit Visual Studio exclusions**
  - For now every `Visual Studio*` folder is excluded. Solutions and
    folders are kept in a separate structure, so these may not be needed
    at all.
- [ ] **7.6 Handle BiglyBT Downloads**
  - Excluded for now. Needs its own process.

## Open Questions

- 1.8: How strict should the clippy lints be?
- 1.11: Do you want CI at all?
