<p align="center">
  <img src="./logo.png" alt="forgetag logo" width="128" />
</p>

# forgetag

Created by **noirLang**.

<p align="center">
  <a href="docs/media/forgetag-tanitim.mp4">
    <img src="docs/media/forgetag-onizleme.webp" alt="forgetag searching a library, adding files, and switching themes" width="100%" />
  </a>
</p>

<p align="center"><a href="docs/media/forgetag-tanitim.mp4">Watch the full promo video</a></p>

`forgetag` is a local-first desktop library for collecting files, folders,
archives, tags, dates, and short notes without moving or deleting the original
source files. Added items are copied into a managed local library and stored
with readable metadata.

The app is built with Tauri v2, React, TypeScript, Rust, and
[@noirlang/components](https://component.noirlang.tr). The interface is
available in Turkish and English.

## Features

- Add one or many files, folders, and archives, or drag them into the app.
- Save title, date, tags, and description, and edit them later.
- Copy added sources into `~/forgetag-library`.
- Detect content that is already in the library before copying it.
- Search titles, tags, notes, document text, archive contents, and OCR text with
  Turkish-aware matching.
- Filter items by tags.
- Preview images, text, PDFs, folders, and ZIP or TAR contents.
- Show an item in the system file manager.
- Move items to the system trash.
- Export and restore the library as a ZIP archive.
- Check releases from `github.com/noirlang/forgetag`.

## Optional OCR and PDF Tools

Text recognition and PDF support run locally through system tools. The app works
without them.

```bash
# Arch Linux
sudo pacman -S tesseract tesseract-data-tur tesseract-data-eng poppler

# Debian / Ubuntu
sudo apt install tesseract-ocr tesseract-ocr-tur poppler-utils

# Fedora
sudo dnf install tesseract tesseract-langpack-tur poppler-utils
```

## Repository Layout

```text
apps/desktop/             React + Vite frontend
src-tauri/                Tauri v2 host, IPC, library files, background indexer
crates/forgetag-db/       SQLite catalog with FTS5
crates/forgetag-indexer/  hashing, content extraction, previews, OCR
crates/forgetag-search/   search folding, queries, snippets
crates/forgetag-core/     shared domain boundary
crates/forgetag-*         planned code, AI, plugin, and IPC modules
```

## Development

Install dependencies:

```bash
npm install
```

Run the frontend:

```bash
npm run dev
```

Run the desktop app:

```bash
npm run desktop
```

Build the frontend:

```bash
npm run build
```

Check Rust:

```bash
cargo check --workspace
```


## License

AGPL-3.0-or-later.
