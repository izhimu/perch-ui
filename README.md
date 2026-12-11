# perch-ui

Shared Rust **Edition 2024** + **GPUI (`=0.2.2`)** design tokens, RGBA palette crossfades, interruptible motion engine, UTF-16 IME `TextInput`, vector SVG icon catalog, and frameless desktop components unifying UI/UX across [Waldo](https://github.com/izhimu/Waldo) and [Quaker](https://github.com/izhimu/Quaker).

## Modules

- **`color`** — Straight-alpha linear sRGB `Color` primitives with zero-drift RGBA channel interpolation.
- **`theme`** — `ThemePalette`, `Rems` dynamic layout scaling (`ui_length`), and 12 monotonic-luminance presets (`WaldoDark`/`WaldoLight`, `QuakerDark`/`QuakerLight`, `IdeaDarcula`/`IdeaLight`, `VscodeDark`/`VscodeLight`, `GithubDark`/`GithubLight`, `OneDark`, `Nord`).
- **`motion`** — Unified timing tokens (`100ms` Micro to `2200ms` focused-only `ambient_pulse_window`), first-frame `24ms` spike protection, keyboard focus-ring gating (`with_focus_visible`), `PaletteCrossfade`, `PageTransition`, `KeyedEntrance`, `sliding_segmented`, `animated_collapse`, `animated_presence`, and spring transitions.
- **`icons`** — 62 built-in `currentColor` vector SVG icons and extensible `PerchAssets` (`gpui::AssetSource`).
- **`input`** — Superset single-line UTF-16 IME `TextInput` with password masking/reveal, clear button, leading icon, compact borderless mode, monospace toggle, horizontal scroll, and breathing caret.
- **`components`** — Domain-agnostic atomic widgets: concentric radar-ring `hero_card`, tiling-aware frameless `window_controls` & `window_resize_handles`, gliding sidebar & segmented pill bars, tactile buttons, spring switches/cards, progress bars, tooltips, and modal/alert/toast overlays.
