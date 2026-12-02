# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

forgetag is a local-first Tauri v2 desktop library (React + TypeScript frontend, Rust backend). It copies files, folders, and archives into a managed library with readable metadata. See `AGENTS.md` for repository conventions.

## Commands

```bash
npm install                  # install workspace dependencies
npm run desktop              # run the full Tauri app
npm run dev                  # Vite frontend only; Tauri calls are unavailable
npm run build                # tsc + vite build; this is the only frontend check
cargo check --workspace

# Same checks as the CI quality job
cargo fmt --all -- --check && npm run build && cargo test --locked

# Single Rust test
cargo test -p forgetag --lib <test_name>
cargo test -p forgetag-db <test_name>

# Ignored tests that need a controlled environment
cargo test -p forgetag --lib export_handles_file_over_4gb -- --ignored
FORGETAG_TEST_PRIVATE_BUS=1 dbus-run-session -- \
  cargo test -p forgetag --lib shows_item_through_file_manager_service -- --ignored
XDG_DATA_HOME="$(mktemp -d)" \
  cargo test -p forgetag --lib trash_moves_item_to_system_trash -- --ignored

# Packaging, only when explicitly needed
npx tauri build --config src-tauri/tauri.conf.json
npm run ci:linux             # AppImage, DEB, RPM, Arch inside Debian 12 Docker
npm run build:arch           # Arch package from an existing release binary
npm run build:windows:msi
```

There is no frontend test runner or JS linter. Library tests construct `Library::new(tempdir)`, so they never touch the developer's real `~/forgetag-library`. Keep it that way.

## Architecture

### Layers

- `apps/desktop/src/`: `app.tsx` owns the shell, `use-library.ts` and `use-import.ts` own state and flows, `api.ts` wraps every `invoke`, `types.ts` hand-mirrors the Rust DTOs, and `i18n.tsx` holds all Turkish and English copy.
- `src-tauri/src/commands.rs`: the IPC surface, and the only place that returns `Result<T, String>`.
- `src-tauri/src/library.rs`: all item-folder operations (import, scan, update, trash, ZIP export and restore).
- `src-tauri/src/worker.rs`: one background thread that indexes pending items.
- `src-tauri/src/reveal.rs`: opens the system file manager.
- `crates/forgetag-db`: the SQLite catalog (`Catalog`).
- `crates/forgetag-indexer`: `extract.rs` handles hashing, text extraction, previews, and OCR.
- `crates/forgetag-search`: Turkish-aware folding, FTS query building, and snippets.

`forgetag-ai`, `forgetag-code`, `forgetag-plugin`, and `forgetag-ipc` are unused contracts for planned work. The DTOs in `forgetag-ipc` are **not** the wire format. `forgetag-core` must stay free of Tauri, SQLx, Tantivy, Tree-sitter, and provider SDK dependencies.

### Interface

The UI is built with `@noirlang/components`; read `node_modules/@noirlang/components/SKILL.md` before changing it. Glass is only for floating layers, and app CSS uses its `--nc-*` tokens. Add every new string to both languages in `i18n.tsx`.

The real renderer is WebKitGTK on Linux and WebView2 on Windows, so a layout that passes in Chromium still needs checking in `npm run desktop`. Glass refraction is Chromium-only, so Linux shows the blurred fallback. Tiled windows can be narrower than the configured minimum, so keep the layout usable down to about 720px.

### Storage: disk is the source of truth

```text
~/forgetag-library/<sanitized-title>/
  metadata.json      # portable item record
  <copied source>    # file, folder, or unextracted archive
<app local data>/catalog.db  # derived SQLite + FTS5 index
```

- `Library::scan` runs on every `list_items`, then `Catalog::sync` makes the database match. Never treat the catalog as authoritative for metadata. Write `metadata.json`, then refresh.
- The catalog can be deleted and rebuilt. An unreadable one is set aside at startup.
- `scan` isolates corrupt items as `issues`, and repairs duplicate IDs and invalid `managedPath` values. It also reads the legacy root `~/Forge/Tag Library`. New writes go only to the primary root, and exports include both.
- Keep `metadata.json` changes additive with `#[serde(default)]`, because older exports must still restore.
- Imports and restores write to a hidden `.staging-*` folder and publish by rename. Dot-prefixed entries in the library root are never listed or exported.
- A source named `metadata.json` is stored as `metadata-source.json` so it cannot collide with the item record.

### Indexing and OCR

The worker wakes on startup and whenever a refresh finds `pending` items. `store_index` is rejected if `content_stamp` changed during extraction, which requeues the item. The worker emits `library-changed` only after processing something, because that event triggers a refresh and a refresh can wake the worker.

OCR and PDF support shell out to optional system tools (`tesseract`, `pdftotext`, `pdftoppm`) through `run_tool`, which enforces timeouts and output limits. The app must remain fully usable without them. Items are requeued when the selected OCR languages change.

All indexed text goes through `forgetag_search::fold`, which maps Turkish letters one-to-one so offsets in folded text apply to the original. Apply it to both stored text and queries.

### IPC

Adding a command takes four manual steps, with no type generation:

1. Add the `#[tauri::command(async)]` function in `commands.rs`. Plain `fn` commands run on the main thread and freeze the window during disk work.
2. Register it in `generate_handler!` in `src-tauri/src/lib.rs`.
3. Mirror its types in `types.ts`.
4. Add the wrapper in `api.ts`.

Custom commands are not restricted by `capabilities/default.json`, so each must validate its input. Commands take item IDs and resolve paths from the catalog rather than accepting paths from the frontend. The CSP in `tauri.conf.json` only allows network access to `api.github.com`.

### File manager on Linux

Do not use `xdg-open` on a folder directly. It follows the `inode/directory` default, which is often a code editor. `reveal.rs` tries the `org.freedesktop.FileManager1` D-Bus service, then known file managers, and uses `xdg-open` only when the default handler's desktop entry has the `FileManager` category.

### Release and versioning

The version lives only in `[workspace.package]` in the root `Cargo.toml`. Tauri and the frontend read it from there through `getVersion()`.

Every push to `main` publishes an unsigned `commit-<sha>` prerelease with commit-derived asset names. When the workspace version has no release yet and `docs/releases/v<version>.md` exists, the same run also publishes the stable `v<version>` release with the fixed asset names (`forgetag.AppImage`, `forgetag.deb`, ...). To release, bump the version and add the notes file. The updater in `apps/desktop/src/update.ts` uses the latest stable release and has its own expected asset names, so keep both sides in step.

Linux packages are built in Debian 12 for glibc compatibility. `src-tauri/src/main.rs` sets WebKit and GDK environment variables at startup to work around Linux rendering issues.

## Constraints

- Sources are copied into the library and never moved or deleted.
- No telemetry by default.
- Validate archive paths during import.
- Keep UI copy short and free of internal architecture terms.
- `website/` is a separately deployed Nuxt site and is ignored by this repository.
