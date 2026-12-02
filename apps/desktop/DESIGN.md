---
name: forgetag
description: A finding desk for a private local file library, where the searched word visibly proves why each item matched.
colors:
  night-bg: "#1a1b26"
  night-sunk: "#13141c"
  night-surface: "#1f2130"
  night-raised: "#24283b"
  night-line: "#2c3048"
  night-muted: "#414868"
  night-dim: "#7f88b3"
  night-fg: "#a9b1d6"
  night-bright: "#c0caf5"
  night-accent: "#9ece6a"
  night-on-accent: "#13141c"
  night-selected: "#2b3232"
  night-focus: "#7dcfff"
  night-yellow: "#e0af68"
  night-red: "#f7768e"
  paper-bg: "#fffcf0"
  paper-sunk: "#f2f0e5"
  paper-surface: "#fbf8ec"
  paper-raised: "#e6e4d9"
  paper-line: "#dad8ce"
  paper-muted: "#cecdc3"
  paper-dim: "#6f6e69"
  paper-fg: "#282726"
  paper-bright: "#100f0f"
  paper-accent: "#536607"
  paper-on-accent: "#fffcf0"
  paper-selected: "#e3e4ce"
  paper-focus: "#24837b"
  paper-yellow: "#ad8301"
  paper-red: "#af3029"
typography:
  about-title:
    fontFamily: "Bricolage Grotesque Variable, ui-sans-serif, system-ui, sans-serif"
    fontSize: "20px"
    fontWeight: 700
    letterSpacing: "-0.015em"
    fontVariation: "'opsz' 40, 'wdth' 88"
  inspector-title:
    fontFamily: "Bricolage Grotesque Variable, ui-sans-serif, system-ui, sans-serif"
    fontSize: "18px"
    fontWeight: 680
    lineHeight: 1.2
    letterSpacing: "-0.012em"
    fontVariation: "'opsz' 32, 'wdth' 90"
  brand:
    fontFamily: "Bricolage Grotesque Variable, ui-sans-serif, system-ui, sans-serif"
    fontSize: "16px"
    fontWeight: 680
    letterSpacing: "-0.01em"
    fontVariation: "'opsz' 28, 'wdth' 88"
  results-title:
    fontFamily: "Bricolage Grotesque Variable, ui-sans-serif, system-ui, sans-serif"
    fontSize: "15px"
    fontWeight: 660
    fontVariation: "'opsz' 24, 'wdth' 92"
  body:
    fontFamily: "Bricolage Grotesque Variable, ui-sans-serif, system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.45
    fontVariation: "'opsz' 14"
  item-title:
    fontFamily: "Bricolage Grotesque Variable, ui-sans-serif, system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 600
    lineHeight: 1.45
  section-title:
    fontFamily: "Bricolage Grotesque Variable, ui-sans-serif, system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 620
  reading:
    fontFamily: "Bricolage Grotesque Variable, ui-sans-serif, system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.5
  rail-label:
    fontFamily: "Bricolage Grotesque Variable, ui-sans-serif, system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 600
  caption:
    fontFamily: "Bricolage Grotesque Variable, ui-sans-serif, system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 400
    lineHeight: 1.4
  mono-text:
    fontFamily: "JetBrains Mono Variable, ui-monospace, SFMono-Regular, Menlo, monospace"
    fontSize: "12px"
    fontWeight: 400
    lineHeight: 1.55
  mono-data:
    fontFamily: "JetBrains Mono Variable, ui-monospace, SFMono-Regular, Menlo, monospace"
    fontSize: "11px"
    fontWeight: 400
    lineHeight: 1.5
    fontFeature: "'tnum'"
rounded:
  mark: "3px"
  sm: "8px"
  md: "11px"
  lg: "16px"
  xl: "22px"
  2xl: "28px"
  full: "999px"
spacing:
  list-gap: "2px"
  control-gap: "6px"
  cluster-gap: "8px"
  pane-gutter: "14px"
  rail-group-gap: "20px"
  toolbar-clearance: "78px"
  rail-width: "224px"
  rail-width-compact: "176px"
  inspector-width: "clamp(320px, 31vw, 420px)"
  inspector-width-compact: "300px"
components:
  button-primary:
    backgroundColor: "{colors.night-accent}"
    textColor: "{colors.night-on-accent}"
    rounded: "{rounded.md}"
    padding: "0 16px"
    height: "40px"
  button-primary-small:
    backgroundColor: "{colors.night-accent}"
    textColor: "{colors.night-on-accent}"
    rounded: "{rounded.sm}"
    padding: "0 12px"
    height: "32px"
  button-quiet:
    textColor: "{colors.night-dim}"
    rounded: "{rounded.md}"
    padding: "0 16px"
    height: "40px"
  button-quiet-hover:
    backgroundColor: "{colors.night-raised}"
    textColor: "{colors.night-bright}"
  search-field:
    backgroundColor: "{colors.night-sunk}"
    textColor: "{colors.night-bright}"
    typography: "{typography.body}"
    rounded: "{rounded.md}"
    padding: "0 7px 0 12px"
    height: "40px"
  glass-toolbar:
    textColor: "{colors.night-bright}"
    rounded: "{rounded.xl}"
    padding: "7px 8px 7px 12px"
    height: "56px"
  rail-item:
    textColor: "{colors.night-fg}"
    typography: "{typography.body}"
    rounded: "{rounded.sm}"
    padding: "0 9px"
    height: "34px"
  result-row:
    textColor: "{colors.night-fg}"
    rounded: "{rounded.md}"
    padding: "7px 10px 7px 8px"
    height: "54px"
  result-row-selected:
    backgroundColor: "{colors.night-selected}"
    textColor: "{colors.night-fg}"
  match-mark:
    backgroundColor: "{colors.night-accent}"
    textColor: "{colors.night-on-accent}"
    rounded: "{rounded.mark}"
    padding: "0 1px"
  kind-tile:
    textColor: "{colors.night-fg}"
    rounded: "{rounded.sm}"
    size: "32px"
  tag-pill:
    rounded: "{rounded.full}"
    padding: "2px 9px"
  filter-chip:
    textColor: "{colors.night-bright}"
    rounded: "{rounded.full}"
    height: "26px"
---

# Design System: forgetag

## Overview

**Creative North Star: "The Finding Desk"**

forgetag is a desk for finding one thing and proving it is the right thing. The eye moves across three working surfaces: filters on the left, results in the widest column, and evidence on the right. When a search runs, the matched word lights up in the title, tags, snippet, notes, recognized text, raw file text, and original path, so the reason for each result is visible before the user opens anything.

The visual world is the `@noirlang/components` night and paper palettes, used densely and quietly. That package (0.1.1 at this writing) is the authority for tokens, component anatomy, glass behavior, and motion; its rules live in `node_modules/@noirlang/components/SKILL.md` at the repository root. This document records what forgetag decides on top of it and does not redefine the library. Hex values in the frontmatter are resolved snapshots of its `--nc-*` tokens. When they disagree with the installed package, the package wins.

The structure refuses the file-manager icon grid and the dashboard of cards. Panes are opaque and continuous, separated by tone and a hairline. A single glass toolbar floats above them.

**Key Characteristics:**
- One persistent glass toolbar over three opaque panes.
- A filter rail, a result list as the widest column, and an inspector.
- Solid accent marks that show why each item matched.
- Green carries state and action; kind tiles and tag pills stay neutral.
- Bricolage Grotesque for interface and recognized text; JetBrains Mono for paths, measurements, and raw file text.
- Turkish and English copy, with theme and language following the system by default.

## Colors

Two library palettes, cool blue-black night and warm paper, share one green accent role and resolve through `data-theme`. Component tokens in the frontmatter cite the night values; each has a paper counterpart with the same suffix.

### Primary
- **Signal Green** (`night-accent`, `paper-accent`, from `--nc-accent`): match marks, the selected-row tint, active rail filters and filter chips, the focused search border, library on-states such as switches, checks, and the active tab line, and primary buttons.
- **Ink on Signal** (`night-on-accent`, `paper-on-accent`): text on solid green, including marks and primary buttons.
- **Selection Wash** (`night-selected`, `paper-selected`): the selected result, mixed as 15% accent into the page background in OKLab.

### Neutral
- **Desk** (`night-bg`, `paper-bg`): the result pane and app background.
- **Well** (`night-sunk`, `paper-sunk`): the filter rail, search field, preview frames, and raw text wells.
- **Inspector Sheet** (`night-surface`, `paper-surface`): the inspector pane and settings action rows.
- **Raised** (`night-raised`, `paper-raised`): library hover fills and the indexing status strip.
- **Hairline** (`night-line`, `paper-line`): pane dividers, wells, listing rows, and detail separators. Pane dividers use it at 78%.
- **Muted** (`night-muted`, `paper-muted`): scrollbar thumbs and key-cap borders.
- **Text ramp** (`*-dim`, `*-fg`, `*-bright`): secondary metadata, running text, and titles or typed values.

### Status
- **Keyboard Focus** (`night-focus`, `paper-focus`): the 2px focus ring on rail items, the result list, and disclosure summaries, plus library input focus.
- **Caution Yellow** (`night-yellow`, `paper-yellow`): the border and low-alpha tint of unreadable-item and duplicate notices, which keep bright text.
- **Danger Red** (`night-red`, `paper-red`): destructive confirmation and error notes.

### Named Rules

**The Earned Green Rule.** Green means selected, matched, active, or primary. A resting kind tile, tag pill, row, or icon never carries it. The build's transfer progress fill, update-available note, and drop-target icon also use the accent; they are recorded exceptions, not precedents.

**The Solid Proof Rule.** A search match is a solid accent block with on-accent text, never a tint, underline, or colored word. It must read as evidence at 11px inside any surface.

**The Neutral Inventory Rule.** Kind tiles use the bright token at 8% alpha and tags use the library's default dim pill. File types and tags are never color-coded.

## Typography

**Interface Font:** Bricolage Grotesque Variable (with `ui-sans-serif, system-ui, sans-serif`)
**Data Font:** JetBrains Mono Variable (with `ui-monospace, SFMono-Regular, Menlo, monospace`)

**Character:** Bricolage brings a slightly condensed, inked warmth to titles through its optical-size and width axes, then settles into a plain working voice at 14px. JetBrains Mono marks machine truth: where a file lives, how large it is, and what its raw text says.

### Hierarchy
- **About Title** (700, 20px): the product name in Settings, the largest text in the app.
- **Inspector Title** (680, 18px, 1.2): the selected item, up to three balanced lines.
- **Brand** (680, 16px): the lowercase `forgetag` wordmark in the toolbar.
- **Results Title** (660, 15px): the live item count that heads the list.
- **Body** (400, 14px, 1.45): the base interface size, search input, rail items, and notes.
- **Item Title** (600, 14px, 1.45): result titles in the list.
- **Section Title** (620, 13px): inspector sections and settings groups.
- **Reading** (400, 13px, 1.5): recognized text and extracted document text, in Bricolage because they are read as language.
- **Rail Label and Caption** (600 and 400, 12px): rail group labels, tags, snippets, and supporting notes. Labels stay sentence case.
- **Mono Text** (400, 12px, 1.55): raw file text and archive listings.
- **Mono Data** (400, 11px, tabular): list dates and sizes, counts, stored and source paths, and transfer amounts.

### Named Rules

**The Machine Truth Rule.** JetBrains Mono is only for paths, measurements, and raw file text, plus the key caps the library draws. Titles, labels, notes, and recognized text stay in Bricolage. The inspector's date and size rows currently render in Bricolage; new measurement surfaces follow this rule rather than that exception.

**The Recognized Is Read Rule.** OCR and extracted document text use the Reading style even inside a raw-text well, because the user reads them as language rather than as source.

## Layout

The window is a full-height three-column desk that never scrolls as a page; each pane scrolls independently. The columns are the rail (`rail-width`), a fluid result list, and the inspector (`inspector-width`). The toolbar floats 10px from the top and 12px from each side, and every pane reserves `toolbar-clearance` at its top so content scrolls under the glass and still lands clear of it.

Density is compact and row-based: 34px rail rows, 54px minimum result rows, 2px between results, 14px pane gutters, and 20px between rail groups.

The configured window opens at 1280 by 820 with a 980 by 640 minimum.

- **1240px and below:** the rail narrows to `rail-width-compact`, the inspector to `inspector-width-compact`, and detail labels to 96px.
- **900px and below:** the inspector leaves the grid and opens as a right-side sheet when a result is clicked.
- **760px and below:** the rail also moves into a right-side sheet behind a filter button in the toolbar. The wordmark, the Add label, and search key hints hide, and forms collapse to one column.

The 900px and 760px tiers sit below the configured minimum width, so they apply only where the window is allowed to become narrower than that minimum.

### Named Rules

**The Search Stays Rule.** At every breakpoint the search field and the result list stay in the main layout. Filters and the inspector are what yield.

## Elevation & Depth

Depth has exactly two levels: opaque tonal panes at rest and library glass for anything floating. Panes never cast shadows; they separate by background tone and a hairline. The persistent toolbar is the one glass surface in the resting layout. Menus, dialogs, sheets, toasts, the command palette, the transfer dock, and the drop card are transient glass layers from the same library material.

Renderer behavior differs and both results are intended to hold up. On WebView2 (Windows), Chromium support enables SVG refraction on the toolbar. On WebKitGTK (Linux), refraction is unavailable and the same surface falls back to the library's blur and saturation. With reduced transparency, glass becomes the opaque well color. The transfer dock and drop card disable refraction and use the strong glass tint on both platforms.

### Shadow Vocabulary
- **Glass shadow** (`--nc-glass-shadow`, with the library's inset highlight and edge): floating glass only. Its exact value is theme-specific and owned by the library.

### Named Rules

**The One Pane of Glass Rule.** Only one glass surface persists in the layout: the toolbar. Content containers, panes, rows, and wells stay opaque, and glass never nests inside glass.

**The Fallback Is the Design Rule.** Every glass surface must stay legible with blur alone, because that is what Linux users see. Refraction is an enhancement and never carries meaning.

## Shapes

Corners come from the library scale: small for rail items, tiles, and text wells; medium for result rows, preview frames, inputs, and buttons; extra large for the toolbar; 2xl for the drop card. Tags and active filter chips are full pills. Match marks use a tight 3px radius and clone their box across line breaks, so a wrapped match stays a clean highlight. Borders are 1px hairlines, used for wells and dividers rather than around every row.

## Components

Standard controls come from `@noirlang/components` and keep its anatomy. Prefer a library component with a tone or size over a local rebuild. Everything below is the app-specific composition.

### Buttons
- **Shape:** library button radii (`rounded.md`, or `rounded.sm` at the small size).
- **Primary:** solid Signal Green with on-accent text, used for Add, Show in folder, Export, and non-destructive dialog confirmations. Move to trash confirms through the library's danger tone.
- **Hover / Focus:** the library's brightness shift on primary and raised fill on quiet.
- **Secondary / Quiet:** secondary icon buttons hold Edit and Move to trash beside the primary inspector action; quiet buttons handle Clear filters, Cancel, and external links.

### Chips
- **Tag pill:** the library's default dim pill, without a colored tone. A matched tag shows a solid mark inside it.
- **Filter chip:** a 26px full pill with a 17% accent tint, bright text, and a small remove button. It appears in the results header for each active tag.

### Inputs / Fields
- **Search field:** a 40px well, up to 640px wide, centered in the toolbar. It is the only control in the toolbar's center.
- **Focus:** the border and search icon turn green and the Ctrl F key hint hides.
- **Forms:** library Field, Input, and Textarea in a two-column grid that collapses at the narrow breakpoint.

### Navigation
- **Glass toolbar:** brand, search, Add, command palette, theme, and settings, in that order.
- **Filter rail:** kind filters with counts, then tags with counts. Rows are sentence case with an 18px icon column. Hover uses a faint bright wash, the active row uses a 17% accent tint with accent icon and count, and tags with no matches are disabled in place.

### Result Row
A three-part listbox option: kind tile, text stack, and right-aligned mono date and size. The text stack holds the title, tags, and an optional two-line snippet. Arrow keys, Home, End, Enter, and Delete operate the list. Selection uses the Selection Wash; keyboard focus adds the cyan ring to the selected row.

### Inspector
A single evidence column in fixed priority: preview, title with kind tile, actions, status notes, tags, notes, recognized text, raw contents or archive listing, extracted document text in a disclosure, then details. Stored and source paths are mono and selectable.

### Floating Status
The transfer dock is a strong-glass status bar centered at the bottom. The drop card appears over a scrim while files are dragged in. Toasts are library toasts at bottom right.

## Do's and Don'ts

### Do:
- **Do** take colors, radii, easing, and component anatomy from `@noirlang/components`, and follow its SKILL.md.
- **Do** run new visible strings through both the Turkish and English dictionaries, including library labels such as close, cancel, placeholder, and empty text.
- **Do** highlight matches with the shared Turkish-aware highlight so `isik` marks `IŞIK` in its original spelling.
- **Do** verify glass on both WebKitGTK and WebView2, with the blur fallback treated as the baseline.
- **Do** keep theme and language on the system setting until the user chooses otherwise.
- **Do** write `forgetag` in lowercase.

### Don't:
- **Don't** turn the library into a file-manager icon grid or a dashboard of cards.
- **Don't** add a second persistent glass surface, make a pane glass, or nest glass inside glass.
- **Don't** use green to decorate a resting tile, tag, row, or icon.
- **Don't** color-code file kinds or tags.
- **Don't** use JetBrains Mono for titles, labels, notes, or recognized text.
- **Don't** make refraction carry information or assume it exists on Linux.
- **Don't** redefine `--nc-*` values or copy library component styles into the app layer.
