---
version: 1
slug: "src-app-tsx"
primary_target: "src/app.tsx"
related_targets: []
---

# forgetag desktop app

Scope: the whole desktop interface. Mode: Operate.
Audience and job: technical users who keep many files locally and repeatedly find, check, and reveal one.
Constraints: built with `@noirlang/components`; Turkish and English; theme follows the system; usable in narrow tiled windows.

## Direction contract

THESIS: A finding desk, where the searched word visibly proves why each item matched. It refuses the file-manager grid and the dashboard of cards.
OWN-WORLD: noir-components night and paper palettes, Bricolage Grotesque for interface text, JetBrains Mono only for paths and measurements, one floating glass toolbar over opaque panes, green reserved for selection, matches, and the primary action.
STORY: The user types, sees matches light up with their evidence, checks the preview, then reveals the file.
FIRST VIEWPORT: Glass toolbar with brand, central search, Add, command palette, theme, and settings. Below it a filter rail, the result list as the widest column, and an inspector with preview, details, and actions.
FORM: User-selected "Find and inspect" structure, first on the presented list, inside the user-pinned noir-components world. seed: not rolled (user-pinned direction)
FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
