# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

forgetag is a local-first pure Rust + Zed GPUI (`gpui = "0.3.0"`, `gpui_platform = "0.3.0"`) desktop library. It copies files, folders, and archives into a managed library with readable metadata, full-text search, and optional OCR. See `AGENTS.md` for repository conventions.

## Commands

```bash
cargo run                           # run the GPUI desktop app (dev dependencies opt-level = 2)
cargo check --workspace --all-targets
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked

# Single Rust test
cargo test -p forgetag --lib <test_name>
cargo test -p forgetag-db <test_name>

# Ignored tests that need a controlled environment
cargo test -p forgetag --lib export_handles_file_over_4gb -- --ignored
FORGETAG_TEST_PRIVATE_BUS=1 dbus-run-session -- \
  cargo test -p forgetag --lib shows_item_through_file_manager_service -- --ignored
XDG_DATA_HOME="$(mktemp -d)" \
  cargo test -p forgetag --lib trash_moves_item_to_system_trash -- --ignored
```

Library tests construct `Library::new(tempdir)`, so they never touch the developer's real `~/forgetag-library`. Keep it that way.

## Architecture

### Layers

- `src/main.rs` & `src/lib.rs`: GPUI application bootstrap (`gpui_platform::application()`), embedded fonts (`Geist`, `Cal Sans`, `Geist Mono`), and window setup.
- `src/core/`: Pure Rust business logic:
  - `library.rs`: all item-folder operations (import, scan, update, trash, ZIP export and restore).
  - `service.rs`: `ForgetagService` owning `Library`, `Mutex<Catalog>`, and indexer wake channel.
  - `worker.rs`: one background thread that indexes pending items and emits `WorkerEvent`.
  - `reveal.rs`: opens the system file manager and external URLs.
  - `update.rs`: minimal HTTPS GitHub release checker (`native-tls`).
  - `i18n.rs`: Turkish (`tr`) and English (`en`) copy, date/size formatting, and tag helpers.
  - `highlight.rs`: Turkish-aware match range finder mirroring `forgetag_search::fold`.
  - `prefs.rs`: persisted theme & locale preferences (`~/.config/forgetag/ui-state.json`).
- `src/state/`: GPUI `AppStore` entity, debounced background search, preview & image loader, import workflow, and `#[gpui::test]` tests.
- `src/ui/`: Night & Paper Noir design system (`theme.rs`), embedded assets (`assets.rs`), reusable components (`components/`), and views (`views/`: `toolbar.rs`, `sidebar.rs`, `item_list.rs`, `inspector.rs`, `dialogs.rs`, plus `root.rs`).
- `crates/forgetag-db`: the SQLite catalog (`Catalog`).
- `crates/forgetag-indexer`: `extract.rs` handles hashing, text extraction, previews, and OCR.
- `crates/forgetag-search`: Turkish-aware folding, FTS query building, and snippets.

`forgetag-ai`, `forgetag-code`, `forgetag-plugin`, and `forgetag-ipc` are unused contracts for planned work. `forgetag-core` must stay free of UI, SQLx, Tantivy, Tree-sitter, and provider SDK dependencies.

### Storage: disk is the source of truth

```text
~/forgetag-library/<sanitized-title>/
  metadata.json      # portable item record
  <copied source>    # file, folder, or unextracted archive
<app local data>/com.noirlang.forgetag/catalog.db  # derived SQLite + FTS5 index
```

- `Library::scan` runs on every `list_items`, then `Catalog::sync` makes the database match. Never treat the catalog as authoritative for metadata. Write `metadata.json`, then refresh.
- The catalog can be deleted and rebuilt. An unreadable one is set aside at startup.
- `scan` isolates corrupt items as `issues`, and repairs duplicate IDs and invalid `managedPath` values. It also reads the legacy root `~/Forge/Tag Library`. New writes go only to the primary root, and exports include both.
- Keep `metadata.json` changes additive with `#[serde(default)]`, because older exports must still restore.
- Imports and restores write to a hidden `.staging-*` folder and publish by rename. Dot-prefixed entries in the library root are never listed or exported.
- A source named `metadata.json` is stored as `metadata-source.json` so it cannot collide with the item record.

### Indexing and OCR

The worker wakes on startup and whenever a refresh finds `pending` items. `store_index` is rejected if `content_stamp` changed during extraction, which requeues the item. The worker emits `WorkerEvent::LibraryChanged` only after processing something.

OCR and PDF support shell out to optional system tools (`tesseract`, `pdftotext`, `pdftoppm`) through `run_tool`, which enforces timeouts and output limits. The app must remain fully usable without them.

All indexed text goes through `forgetag_search::fold`, which maps Turkish letters one-to-one so offsets in folded text apply to the original. Apply it to both stored text and queries.

### File manager on Linux

Do not use `xdg-open` on a folder directly. It follows the `inode/directory` default, which is often a code editor. `reveal.rs` tries the `org.freedesktop.FileManager1` D-Bus service, then known file managers, and uses `xdg-open` only when the default handler's desktop entry has the `FileManager` category.

## Constraints

- Sources are copied into the library and never moved or deleted.
- No telemetry by default.
- Validate archive paths during import.
- Keep UI copy short and free of internal architecture terms.
- `website/` is a separately deployed Nuxt site and is ignored by this repository.
