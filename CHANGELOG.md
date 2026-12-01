# egui_commonmark changelog

## 0.27.0 - 2026-12-01

### Added

- `CommonMarkViewer::table_column_spacing` to customize the horizontal gap between
  table columns ([#116](https://github.com/lampsitter/egui_commonmark/pull/116) by
  [@yay](https://github.com/yay)).
- `CommonMarkViewer::render_codeblock_fn` to render customized content based on
  code block language.

### Changed

- Upgraded egui to 0.38.

### Fixed

- Fixed codeblocks expanding past the ui in some cases, causing the parent to grow
  ([#112](https://github.com/lampsitter/egui_commonmark/pull/112) by [@lucasmerlin](https://github.com/lucasmerlin))

## 0.26.0 - 2026-10-15

### Added

- Full-text search with match highlighting in body text, link text, alert
  titles, and fenced/indented code blocks (including with `better_syntax_highlighting`
  enabled). The search API lives on `CommonMarkCache`:
  - `update_search_matches(&Id, &str)` — recomputes match ranges from rendered
    text only (link destinations, heading `{#id}` syntax etc. are never
    matched), anchoring to the current viewport so results start from what is
    already on screen.
  - `search_ranges(&Id)`, `active_match(&Id)`, `go_to_match(&Id, isize)` —
    query and navigate matches; `go_to_match` scrolls the active match into
    view automatically.
  - `search_query_mut(&Id) -> &mut String` — bind directly to a `TextEdit`.
  - `search_options_mut(&Id) -> &mut SearchOptions` — bind to toggle buttons
    for case-sensitive, whole-word and regex modes.
  - `search_regex_error(&Id) -> Option<String>` — surface regex parse errors.
  - `sync_active_match(&Id, bool)` / `sync_scrollable_active_match(&Id, bool, bool)`
    — re-anchor the active match to the viewport after manual scrolling.

    ([#106](https://github.com/lampsitter/egui_commonmark/pull/106) by [@durbanlegend](https://github.com/durbanlegend))
- `SearchOptions` bitflags (`CASE_SENSITIVE`, `WHOLE_WORD`, `REGEX`) to
  configure the search mode. ([#106](https://github.com/lampsitter/egui_commonmark/pull/106)
  by [@durbanlegend](https://github.com/durbanlegend))

- `regex` feature flag (enabled by default; disable for WASM or other
  size-sensitive targets to drop the `regex` dependency and entire search API).
    ([#106](https://github.com/lampsitter/egui_commonmark/pull/106) by [@durbanlegend](https://github.com/durbanlegend))
- `CommonMarkViewer::show_with_id` — like `show` but records the viewport
  position so `update_search_matches` anchors new searches to the current
  scroll location rather than the document top.
    ([#106](https://github.com/lampsitter/egui_commonmark/pull/106) by [@durbanlegend](https://github.com/durbanlegend))
- `CommonMarkViewer::search_match_color` and `search_active_match_color` to
  override the default theme-derived highlight colours.
    ([#106](https://github.com/lampsitter/egui_commonmark/pull/106) by [@durbanlegend](https://github.com/durbanlegend))

- `CommonMarkCache::scroll_to_heading(&Id, Option<String>)` — programmatically
  trigger a scroll-to-heading, e.g. when a separate TOC widget is clicked.
    ([#106](https://github.com/lampsitter/egui_commonmark/pull/106) by [@durbanlegend](https://github.com/durbanlegend))

- Added `CommonMarkScrollOptions`.


### Changed

- `show_scrollable` now takes `egui::Id` directly (breaking)
    ([#106](https://github.com/lampsitter/egui_commonmark/pull/106) by [@durbanlegend](https://github.com/durbanlegend))
- `clear_scrollable_with_id` / `clear_scrollable` are renamed to `clear_viewer` / `clear_viewers` (breaking)
    ([#106](https://github.com/lampsitter/egui_commonmark/pull/106) by [@durbanlegend](https://github.com/durbanlegend))
- `show_scrollable` now takes a `CommonMarkScrollOptions` for allowing control of a subset
    `ScrollArea` options.
- Update egui to 0.37
- Upgrade syn to 3.0 (egui_commonmark_macros)

### Fixed

- Code blocks inside list items are no longer squeezed into the width left over
  after the item's text ([#105](https://github.com/lampsitter/egui_commonmark/pull/105) by
  [@emilk](https://github.com/emilk))
- Fix `show_scrollable` to support seamless scrolling of large documents
  ([#98](https://github.com/lampsitter/egui_commonmark/pull/98) by [@durbanlegend](https://github.com/durbanlegend))
- Language in code blocks with `better_syntax_highlighting` is detected also by
  name instead of just by file extension.

## 0.25.0 - 2026-08-05

### Changed

- Update egui to 0.36 ([#100](https://github.com/lampsitter/egui_commonmark/pull/100) by
  [@lucasmerlin](https://github.com/lucasmerlin))

### Fixed

- Fixed badges getting superimposed ([#95](https://github.com/lampsitter/egui_commonmark/pull/95) by
  [@durbanlegend](https://github.com/durbanlegend))

## 0.24.0 - 2026-06-26

### Added

- Scroll to heading functionality ([#90](https://github.com/lampsitter/egui_commonmark/pull/90) by
  [@ashley-hawkins](https://github.com/ashley-hawkins))

### Changed

- Update egui to 0.35 ([#93](https://github.com/lampsitter/egui_commonmark/pull/93) by
  [@lucasmerlin](https://github.com/lucasmerlin))

## 0.23.0 - 2026-03-26

### Added

- Re-export `syntect` when the `better_syntax_highlighting` feature is enabled

### Changed

- Return Result from `add_syntax_from_str`
- Update egui to 0.34 ([#89](https://github.com/lampsitter/egui_commonmark/pull/89) by
  [@emilk](https://github.com/emilk) and [@lucasmerlin](https://github.com/lucasmerlin))

## 0.22.0 - 2025-10-09

### Changed

- Update egui to 0.33.0 ([#82](https://github.com/lampsitter/egui_commonmark/pull/82) by
  [@lucasmerlin](https://github.com/lucasmerlin))
- Update msrv to 1.88

## 0.21.1 - 2025-07-13

### Fixed

- Loose lists would get a newline between the bullet point and the text when it
  is the first markdown element.

## 0.21.0 - 2025-07-10

### Changed

- Updated to pulldown-cmark 0.13
- Updated egui to 0.32 ([#76](https://github.com/lampsitter/egui_commonmark/pull/76) by
  [@lucasmerlin](https://github.com/lucasmerlin))


### Fixed

- Rendering of html in macros
- Mark response as changed when clicking a checkbox using `show_mut`
  ([#75](https://github.com/lampsitter/egui_commonmark/pull/75) by
  [nacl42](https://github.com/nacl42))

## 0.20.0 - 2025-02-04

### Added

- Callback function `render_math_fn` for custom math rendering
- Callback function `render_html_fn` for custom html rendering

### Changed

- Updated egui to 0.31 ([#71](https://github.com/lampsitter/egui_commonmark/pull/71) by
  [@Wumpf](https://github.com/Wumpf) and [@emilk](https://github.com/emilk))

### Fixed

- Html is rendered as text instead of not being displayed

## 0.19.0 - 2024-12-17

## Added

- Support for loading images embedded in the markdown with data urls.

### Changed

- Updated egui to 0.30 ([#69](https://github.com/lampsitter/egui_commonmark/pull/69) by [@abey79](https://github.com/abey79))

## 0.18.0 - 2024-09-26

### Added

- Definition lists
- Proper inline code block rendering

### Changed

- `CommonMarkViewer::new` no longer takes in an id.
- `commonmark!` and `commonmark_str!` no longer takes in an id.
- `CommonMarkViewer::show_scrollable` takes in an id explicitly.

- Updated pulldown-cmark to 0.12
- Newlines are no longer inserted before/after markdown ([#56](https://github.com/lampsitter/egui_commonmark/pull/56))
    > For the old behaviour you can call `ui.label("");` before and after

### Removed

- Experimental comrak backend ([#57](https://github.com/lampsitter/egui_commonmark/pull/57))
- Deprecated method `syntax_theme`

## 0.17.0 - 2024-07-03

### Changed

- Updated egui to 0.28 ([#51](https://github.com/lampsitter/egui_commonmark/pull/51) by [@emilk](https://github.com/emilk))
- Updated pulldown-cmark to 0.11

## 0.16.1 - 2024-05-12

## Fixed

- Fixed docs.rs build

## 0.16.0 - 2024-05-12

### Added

- `commonmark!` and `commonmark_str!` for compile time parsing of markdown. The
  proc macros will output egui widgets directly into your code. To use this
  enable the `macros` feature.

### Changed

- MSRV bumped to 1.76

### Fixed

- Missing newline before alerts

## 0.15.0 - 2024-04-02

### Added

- Replace copy icon with checkmark when clicking copy button in code blocks
([#42](https://github.com/lampsitter/egui_commonmark/pull/42) by [@zeozeozeo](https://github.com/zeozeozeo))
- Interactive tasklists with `CommonMarkViewer::show_mut`
([#40](https://github.com/lampsitter/egui_commonmark/pull/40) by [@crumblingstatue](https://github.com/crumblingstatue))

### Changed

- MSRV bumped to 1.74 due to pulldown_cmark
- Alerts are case-insensitive
- More spacing between list indicator and elements ([#46](https://github.com/lampsitter/egui_commonmark/pull/46))

### Fixed

- Lists align text when wrapping instead of wrapping at the beginning of the next
  line ([#46](https://github.com/lampsitter/egui_commonmark/pull/46))
- Code blocks won't insert a newline when in lists
- In certain scenarios there was no newline after lists
- Copy button for code blocks show the correct cursor again on hover (regression
  after egui 0.27)

## 0.14.0 - 2024-03-26

### Added

- `AlertBundle::from_alerts`
- `AlertBundle::into_alerts`

### Changed

- Update to egui 0.27 ([#37](https://github.com/lampsitter/egui_commonmark/pull/37) by [@emilk](https://github.com/emilk))
- `CommonMarkViewer::show` returns `InnerResponse<()>`
([#36](https://github.com/lampsitter/egui_commonmark/pull/36) by [@ElhamAryanpur](https://github.com/ElhamAryanpur))

### Fixed

- A single table cell split into multiple cells ([#35](https://github.com/lampsitter/egui_commonmark/pull/35))

## 0.13.0 - 2024-02-20

### Added

- Alerts ([#32](https://github.com/lampsitter/egui_commonmark/pull/32))

> [!TIP]
> Alerts like this can be used

### Changed

- Prettier blockquotes

    Before two simple horizontal lines were rendered. Now it's a single horizontal
    line in front of the elements.

- Upgraded to pulldown-cmark 0.10

### Fixed

- Ordered lists remember their number when mixing bullet and ordered lists

## 0.12.1 - 2024-02-12

### Fixed

- Build failure with 1.72


## 0.12.0 - 2024-02-05

### Changed

- Update to egui 0.26

### Fixed

- Missing space after tables


## 0.11.0 - 2024-01-08

### Changed

- Update to egui 0.25 ([#27](https://github.com/lampsitter/egui_commonmark/pull/27) by [@emilk](https://github.com/emilk))


## 0.10.2 - 2023-12-13

### Added

- Option to change default implicit uri scheme [#24](https://github.com/lampsitter/egui_commonmark/pull/24)

## 0.10.1 - 2023-12-03

### Changed

- Code block has borders.

### Fixed

- Make code blocks non-editable ([#22](https://github.com/lampsitter/egui_commonmark/pull/22) by [@emilk](https://github.com/emilk)).


## 0.10.0 - 2023-11-23

### Changed

- Update to egui 0.24

## 0.9.2 - 2023-11-07

### Fixed

- Header sizing issues ([#20](https://github.com/lampsitter/egui_commonmark/pull/20) by [@abey79](https://github.com/abey79)).

## 0.9.1 - 2023-10-24

### Fixed

- Missing space after heading when preceded by an image
- Missing space after separator

## 0.9.0 - 2023-10-14

### Added

- Copy text button in code blocks

## 0.8.0 - 2023-09-28

### Added

- Primitive syntax highlighting by default
- Code blocks now use the syntax highlighting theme's caret and selection colors while using the
`better_syntax_highlighting` feature.
- Image loading errors are shown ([#8](https://github.com/lampsitter/egui_commonmark/pull/8) by [@emilk](https://github.com/emilk)).
- `CommonMarkCache` implements `Debug` ([#7](https://github.com/lampsitter/egui_commonmark/pull/7) by [@ChristopherPerry6060](https://github.com/ChristopherPerry6060)).
- `CommonMarkCache::add_syntax_themes_from_folder`
- `CommonMarkCache::add_syntax_theme_from_bytes`
- `CommonMarkViewer::explicit_image_uri_scheme`

### Fixed

- Links of the type ``[`fancy` _link_](..)`` is rendered correctly.

### Changed

- Update to egui 0.23
- Image formats are no longer implicitly enabled.
- Use new image API from egui ([#11](https://github.com/lampsitter/egui_commonmark/pull/11) by [@jprochazk](https://github.com/jprochazk)).
- Feature `syntax_highlighting` has been renamed to `better_syntax_highlighting`.

### Removed

- `CommonMarkCache::reload_images`
- Removed trimming of svg's transparency. The function has been removed from resvg.

## 0.7.4 - 2023-07-08

### Changed

- Better looking checkboxes

## 0.7.3 - 2023-05-24

### Added

- Support for egui 0.22. This release can also still be used with 0.21.
An explicit dependency update might be needed to use egui 0.22: `cargo update -p egui_commonmark`

## 0.7.2 - 2023-04-22

### Added

- `CommonMarkCache::clear_scrollable_with_id` to clear the cache for only a single scrollable viewer.

### Fixed

- Removed added spacing between elements in `show_scrollable`

## 0.7.1 - 2023-04-21

### Added

- Only render visible elements within a ScrollArea with `show_scrollable`
 ([#4](https://github.com/lampsitter/egui_commonmark/pull/4) by [@localcc](https://github.com/localcc)).

## 0.7.0 - 2023-02-09

### Changed

- Upgraded egui to 0.21

## 0.6.0 - 2022-12-08

### Changed

- Upgraded egui to 0.20

## 0.5.0 - 2022-11-29

### Changed

- Default dark syntax highlighting theme has been changed from base16-mocha.dark
  to base16-ocean.dark.

### Fixed

- Render text in svg images.
- Fixed erroneous newline after images.
- Fixed missing newline after lists and quotes.

## 0.4.0 - 2022-08-25

### Changed

- Upgraded egui to 0.19.

### Fixed

- Display indented code blocks in a single code block ([#1](https://github.com/lampsitter/egui_commonmark/pull/1) by [@lazytanuki](https://github.com/lazytanuki)).

## 0.3.0 - 2022-08-13

### Added

- Automatic light/dark theme in code blocks.
- Copyable code blocks.

### Changed

- Deprecated `syntax_theme` in favour of `syntax_theme_dark` and
  `syntax_theme_light`.

### Fixed

- No longer panic upon unknown syntax theme.
- Fixed incorrect line endings within headings.
