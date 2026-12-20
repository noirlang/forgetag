# Repository Guidelines

## Project Structure & Module Organization

`forgetag` is a pure Rust + Zed GPUI (`gpui = "0.3.0"`, `gpui_platform = "0.3.0"`) desktop app.
Application code lives in `src/`:
- `src/core/`: pure Rust business logic (library, service, background indexer worker, file manager reveal, GitHub updater, i18n, Turkish highlight, preferences).
- `src/state/`: GPUI `AppStore` entity and `#[gpui::test]` tests.
- `src/ui/`: Night & Paper theme tokens, embedded fonts & Lucide SVG assets (`assets/`), reusable components, and views.
Workspace crates live under `crates/forgetag-*` for core, database, indexing, search, code, AI, IPC, and plugin boundaries.

## Build, Test, and Development Commands

- `cargo run`: run the GPUI desktop app (dev dependencies compiled at `opt-level = 2`).
- `cargo check --workspace --all-targets`: check all workspace crates.
- `cargo fmt --all -- --check`: verify Rust formatting.
- `cargo clippy --workspace --all-targets -- -D warnings`: lint all crates.
- `cargo test --workspace --locked`: run all unit, integration, and GPUI tests.
- `cargo build --release`: build the optimized release binary.

Website (`website/`) is a Nuxt 3 static site deployed separately and not tracked in the root repository (`.gitignore` excludes it). The live site is at `forgetag.noirlang.tr`.

## Coding Style & Naming Conventions

Use Rust 2021 style with `rustfmt`. Keep UI copy short, user-facing, and added to both Turkish and English in `src/core/i18n.rs`. File and directory names stay lowercase.

## Security & Configuration Tips

Do not add telemetry by default. Files are copied into the managed library, not moved from their source path. Validate archive paths during import and keep external URL opening restricted to project URLs.
