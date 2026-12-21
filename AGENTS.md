---
description: Dale project conventions, spec-driven workflow, and Topcoat/Toasty engineering guardrails.
---

# Dale Agent Guidelines

## 1. Spec-Driven Development (`SPEC.md`)
- `SPEC.md` is the living, whole-project specification for Dale (`[Implemented]`, `[Planned]`, `[Backlog]`), including architectural invariants (single TOML `--config`, dedicated creation pages vs. dialogs, vendored Topcoat UI policy, routes, and data model).
- Before implementing a new feature or changing architecture, routes, schema, or configuration, update `SPEC.md` and align on open design decisions first.
- After implementation and verification, update the corresponding statuses in `SPEC.md`.

## 2. Dependencies & Implementation Style
- **Prefer ecosystem crates**: Use well-maintained Rust crates—especially those with native `toasty`/`topcoat` integration (e.g., `jiff`, `toml`)—instead of hand-rolling standard utilities.
- **Follow `SPEC.md` invariants**: Keep runtime settings in `src/config.rs` (`--config <PATH>`, `#[serde(deny_unknown_fields)]`, no ad-hoc runtime env vars) and manage `src/components/` via `topcoat ui add` / `topcoat ui remove` without manually editing vendored components unless requested.

## 3. Verification & Topcoat / Rust Gotchas
- Before finishing any code change, run:
  1. `topcoat fmt --rustfmt src/`
  2. `cargo fmt --all -- --check`
  3. `cargo clippy --all-targets -- -D warnings`
  4. `cargo test`
  5. `cargo build`
- Add unit tests for pure logic and SQLite in-memory (`sqlite::memory:`) integration tests for new DB queries and CRUD paths.
- **Topcoat unit-struct shadowing**: `#[component]` and `#[page]` define unit structs with the function's name. Avoid binding local variables or extractor patterns with the same name as imported components or pages (e.g. `input`, `label`, `friend`).
- **Tailwind CSS rescans**: Keep `build.rs` watching `styles.css` and `src/` recursively so newly added components and utility classes are always compiled into `tailwind.css`.
