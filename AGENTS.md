AGENTS
======

This file gives agentic coding agents (and humans) the minimal, opinionated
operating rules for building, linting, testing, and making code changes in this
repository. Follow repository conventions where they exist; prefer the project's
`./script/presubmit` for full checks.

Quick commands
--------------
- Bootstrap / platform setup

```bash
./script/bootstrap      # platform-specific setup (macOS/Linux/Windows helpers)
```

- Build

```bash
cargo build --workspace                # build everything (default debug profile)
cargo build -p <crate>                 # build a single crate (e.g. -p warp_core)
cargo build --workspace --release     # production build
```

- Run

```bash
./script/run                           # cross-platform run wrapper (preferred)
# On macOS you can call the platform script directly:
./script/macos/run
# Run a binary directly
cargo run --bin warp                    # run specified binary (example)
```

- Formatting & Linting (pre-commit / CI)

```bash
cargo fmt -- --check                    # verify rustfmt
cargo fmt                               # fix formatting

# Clippy (CI strict): keep -D warnings in presubmit
cargo clippy --workspace --exclude warp_completer --all-targets --tests -- -D warnings
cargo clippy -p warp_completer --all-targets --tests -- -D warnings

# C/C++/ObjC formatting used by the repo
./script/run-clang-format.py -r --extensions 'c,h,cpp,m' ./crates/warpui/src/ ./app/src/

# WGSL shader formatting
find . -name "*.wgsl" -exec wgslfmt --check {} +

# PowerShell lint (CI will fail if pwsh is not present)
./script/lint_powershell -ci
```

- Full local presubmit (what CI runs)

```bash
./script/presubmit
# This runs fmt (check), clippy, clang-format, wgslfmt, powershell lint (if available),
# cargo nextest run (workspace) and doc tests.
```

Tests
-----

This repository favors `cargo nextest` for running tests in CI and locally
because it provides faster, deterministic parallel runs. `cargo test` and
`cargo nextest` are both supported — `./script/presubmit` uses `cargo nextest`.

- Run all tests (workspace)

```bash
cargo nextest run --no-fail-fast --workspace --exclude command-signatures-v2
```

- Run doc tests

```bash
cargo test --doc
```

- Run a single test (unit test inside a crate)

Preferred (fast, deterministic):

```bash
# nextest: filter by test name or regex
cargo nextest run -p <crate> '<test-name-or-regex>'

# standard cargo: run a single test in a package
cargo test -p <crate> <test-name> -- --nocapture
# Examples:
# cargo nextest run -p warp_core interval_timer_tests
# cargo test -p warp_core interval_timer_tests::it_counts
```

- Run a single integration test (tests/<name>.rs)

```bash
cargo test -p <crate> --test <integration-test-name> -- --nocapture
```

Notes:
- Use `-- --nocapture` when you need to see stdout from the test.
- `cargo nextest run` accepts regex-style filters and is the CI-preferred runner.
- If `cargo nextest` is not installed: `cargo install cargo-nextest`.

Repository conventions & style
------------------------------

Follow the repository patterns in existing files. Agents should prefer the
project's idiomatic choices rather than introducing different conventions.

Formatting
- Rust: run `cargo fmt` (repository uses rustfmt defaults). CI enforces
  `cargo fmt -- --check`.
- C/C++/ObjC: use the `./script/run-clang-format.py` helper.
- WGSL: run `wgslfmt` (see presubmit).

Imports ordering and layout
- Group and order `use` statements consistently. Follow the existing project
  pattern (used across the codebase):
  1) `crate::` (local module) imports
  2) workspace/local crates (e.g. `ai::`, `lsp::`, `warp_*`)
  3) external crates (e.g. `tokio`, `serde`, `anyhow`)
  4) `std::` imports
- Separate groups with a single blank line. When importing multiple items from
  the same path prefer a braced list:

```rust
use crate::{foo::Bar, util};
use ai::index::full_source_code_embedding::manager::CodebaseIndexManager;
use serde::Deserialize;
use std::path::{Path, PathBuf};
```

Module & file layout
- Keep related code in the crate's `src/` tree. Public API belongs in `lib.rs`.
- Tests: prefer `*_tests.rs` filename suffix for internal test modules and
  `tests/` for integration tests. Unit tests inside the same module should be
  behind `#[cfg(test)]`.

Types and naming
- Types, structs, enums, and traits: CamelCase (e.g. `InitProjectModel`).
- Functions, methods, local variables: snake_case (e.g. `create_lsp_server`).
- Constants and statics: SCREAMING_SNAKE_CASE (e.g. `ONBOARDING_TEXT`).
- Files and modules: snake_case (matching Rust defaults).
- Tests: use descriptive snake_case names; prefer intent-revealing names
  (`it_parses_urls`, `handles_missing_config`).

Public API & types
- Be explicit in public interfaces: document public structs, enums, and
  functions using doc comments (`///`). Keep public surface area small.
- Prefer newtype wrappers for strongly-typed identifiers instead of raw
  aliases when the meaning matters across modules.

Error handling
- Crate-level typed errors: prefer `thiserror` to define precise error enums
  for domain-specific failure modes.
- Application-level propagation: use `anyhow::Error` (or `anyhow::Context`) to
  attach human-friendly context when returning errors from higher-level code.
- Avoid `unwrap` / `expect` in production code — only use them in tests,
  prototypes, or when a panic is truly unrecoverable and documented.
- When returning `Result<T, E>` from an API prefer explicit error types for
  library crates; for app-level logic, returning `anyhow::Result<T>` is
  acceptable.
- Add context to errors to make telemetry and logs actionable:

```rust
do_something().context("writing user settings file")?;
```

Logging, telemetry, and diagnostics
- Use the repository's telemetry/logging primitives when present (e.g.
  `send_telemetry_from_ctx!`, `log::error!`, or `tracing` macros) for cross-cut
  visibility.
- Log unexpected recoverable errors at `error`/`warn`; log expected flows at
  `info`/`debug`. Keep telemetry for user-visible or operationally useful
  events rather than low-level noise.

Async / concurrency
- Use async/await (tokio) for async code. Keep blocking work out of async
  tasks — use `tokio::task::spawn_blocking` for heavy CPU or blocking IO.
- Enforce Send + 'static bounds when spawning tasks across threads.

Unsafe, FFI, and platform code
- Isolate unsafe code behind a small, well-documented module. Document the
  safety invariants required and why `unsafe` is necessary.

Feature flags and platform specifics
- Prefer Cargo features backed by `cfg` attributes where cross-platform code
  diverges. The repository uses environment-variable fallbacks for some
  legacy features; prefer the cross-platform `./script/run` wrapper when
  launching locally.

Tests & CI expectations
- Tests should be deterministic and fast. Use `cargo nextest` for local & CI
  runs where possible (faster parallel execution and reproducible output).
- Flaky tests: mark with `#[ignore]` and open a ticket referencing the cause.
- Integration tests: place them under the `tests/` directory.

On adding new crates or dependencies
- Pin dependency versions by adding them at workspace level in `Cargo.toml`
  where appropriate (this codebase places many shared versions in the
  workspace table).
- Keep new dependencies minimal and justify cross-crate coupling. Add
  workspace-level dependencies for versions shared by many crates.

Cursor / Copilot rules
----------------------
- Project contains a small list of linkable files used by the in-repo init
  flow (see `app/src/terminal/view/init_project/mod.rs`), but there are no
  repository-level Cursor rules or Copilot instruction files checked in at the
  repo root at the time this AGENTS.md was generated:

- .cursor/rules/ or .cursorrules: NOT FOUND
- .github/copilot-instructions.md: NOT FOUND

If you want project-scoped rules for agents, add one of the linkable files
listed in the init UI (`.cursorrules`, `.github/copilot-instructions.md`, etc.)
and link it from `AGENTS.md`.

Agent behavior guidelines (short)
---------------------------------
- Make small, reviewable changes; run `./script/presubmit` before creating PRs.
- If you must modify many files, break the work into logical commits and
  explain the rationale in the PR description.
- Avoid committing secrets. If you find credentials, stop and ask a human.

Where to look next
------------------
- `README.md` – high level onboarding and run scripts.
- `./script/presubmit` – canonical presubmit pipeline (fmt, clippy, native
  formatters, nextest, doc tests).
- `Cargo.toml` (workspace) – where shared dependency versions and members are
  declared.

If anything in this AGENTS.md looks wrong for the current repository state,
regenerate it from the project (the app has an init flow that can scaffold
project-scoped AGENTS.md content).
