# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

The interface runs in a Tauri v2 webview: WebKitGTK on Linux and WebView2 on Windows.

## Users

Developers, designers, and technical users who keep many mixed files, folders, and archives on their own computer. Their most frequent job is finding something they saved earlier and checking that it is the right thing.

## Product Purpose

forgetag copies files, folders, and archives into a managed local library with titles, dates, tags, and notes. It makes that library searchable by metadata, document text, archive contents, and recognized text, and keeps it portable through ZIP backups.

## Positioning

A private, offline library whose contents stay as readable folders on the user's own disk. The original source is never moved or deleted.

## Operating Context

The app is opened repeatedly during other work: search, inspect, reveal the file, go back. Items also arrive by dragging them from a file manager. Keyboard use matters. The minimum window size is 980 by 640.

## Capabilities and Constraints

- Add one or many files, folders, and archives through pickers or drag and drop.
- Detect content that is already in the library before copying.
- Edit metadata, move items to the system trash, and show items in the system file manager.
- Preview images, text, PDFs, folders, and ZIP or TAR contents.
- Full-text search with Turkish-aware matching, tag filtering, ZIP export and restore.
- OCR and PDF support depend on optional system tools, and the app must stay usable without them.
- The interface is available in Turkish and English, following the system language unless the user chooses one.
- The theme follows the system unless the user chooses dark or light.
- No account, cloud sync, or telemetry.

## Brand Commitments

- The product name is written in lowercase: `forgetag`, by noirLang.
- The interface is built with the user's own `@noirlang/components` library and follows its design rules.
- Logo: `apps/desktop/src/assets/logo.png`.
- Interface copy stays short and free of internal architecture terms.

## Evidence on Hand

The public site is `forgetag.noirlang.tr`. There are no testimonials, customer names, or usage figures, and none may be invented.

## Product Principles

1. Finding comes first: search and the current result stay in view.
2. The user's files are never put at risk by an interface action.
3. Everything works offline, and optional tools are explained rather than required.
4. An action always shows its result, including when it fails.
