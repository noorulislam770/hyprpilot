# Cross-Surface Design System (GTK4 + Ratatui TUI)

Both **HyprPilot GUI** (`assets/style.css`, `assets/style_light.css`) and **HyprPilot TUI** (`src/bin/hyprpilot-tui.rs::theme`, `src/markdown.rs`) share one visual language: **Obsidian Slate + Sky Focus + Terracotta**.

## 1. Semantic Palette

| Role | Dark Hex / RGB | Light Hex | Usage |
| --- | --- | --- | --- |
| **Brand / Terracotta** | `#D97757` (`Rgb(217, 119, 87)`) | `#C45A38` | Brand spark `✦`, active send pill, live streaming dot, error accent |
| **Primary / Sky Focus** | `#69BEE1` (`Rgb(105, 190, 225)`) | `#1B5D8C` | Active pane borders, focus rings, keycap accents, active portal tabs |
| **Warm / Amber** | `#E8BA62` (`Rgb(232, 186, 98)`) | `#9E4725` | Model IDs, inline code highlight, live status badges |
| **Ok / Emerald** | `#76D098` (`Rgb(118, 208, 152)`) | `#165D41` | Copy confirmations, `[Copy]` pills, connected/active indicators |
| **Secondary / Orchid** | `#C494E8` (`Rgb(196, 148, 232)`) | `#7A42A8` | Tier badges, `:command` prompt accent |
| **Text Primary** | `#ECF0F6` (`Rgb(236, 240, 246)`) | `#182030` | Primary body copy, titles |
| **Text Secondary** | `#A8B4C6` (`Rgb(168, 180, 198)`) | `#46546D` | Subtitles, non-active headers, hints |
| **Text Muted** | `#7C8AA2` (`Rgb(124, 138, 162)`) | `#5B677E` | Placeholders, rule chrome, subtle stats |
| **Surface Elevated / Modal** | `#161B27` (`Rgb(22, 27, 39)`) | `#FFFFFF` | Modals, tool cards, boxed preference lists |
| **Surface Subtle (User Turn)** | `#181E2C` (`Rgb(24, 30, 44)`) | `#E9EEF6` | User prompt bubble / TUI user band |

## 2. TUI Design Rules (`src/bin/hyprpilot-tui.rs` & `src/markdown.rs`)

- **Quiet Chrome**: Reserve solid saturated badge fills strictly for the active Vim `Mode` pill (`BG_MODE_INSERT` / `BG_MODE_NORMAL`) and live background stream count; use `BG_HEADER` across top/bottom bars and `BG_SURFACE` for sidebar/composer rails.
- **Claude Code Tool Cards**: Structured tool-call outputs (`✓ Ran`, `⛔ Blocked`, `✕ Rejected`, `✕ Failed`) render in `src/markdown.rs` with status dots (`●`) + `│`/`└` tree connectors and unified diff colors without emitting `[Copy Code N]` pills.
- **Display Width**: Measure TUI layout in terminal columns (`unicode-width`), never `chars().count()`: CJK and emoji take two columns.
- **Line-Wrap & Block Continuity**: Wrapped lines in both the transcript and composer preserve gutter borders (`" ┃ "`, `"▎ "`, `"▍ "`, `"│ "`). Never clip mid-word or leak raw borders into clean copy/selection, and extract base64 image payloads via `extract_prompt_parts`.
- **Scrollbars**: Use `render_inner_scrollbar` directly on scrollable content rects (reserving 1 column on sidebar cards) and `render_scrollbar` only on outer `Block` borders so tracks never paint over modal headers, tabs, or footers.
- **Modal Consistency**: Every modal uses `render_modal_shell` (`BG_MODAL` elevated fill + single rounded outer frame) + top bar + hairline rule + scrollable body + bottom `render_modal_footer` keycap chips.
- **Truecolor Contrast**: Never use raw `Color::DarkGray` or `Color::White` inside Markdown or TUI chrome; always use calibrated RGB values from `theme::` or explicit accessible RGBs.

## 3. GTK4 / Libadwaita Rules (`assets/style*.css`, `src/ui/`)

- **Consistent Layout Rhythm**:
  - Sidebar: `235–290px` collapsible `OverlaySplitView` (brand row, `New chat`, `Search`, recency-grouped Recents with `.hypr-recent-active-bar` pill, single-row `Settings` + `v0.x.y` footer).
  - Conversation column: proportional, `84%` of the chat area clamped to `720–880px` (`thread_column_width`). The composer always matches the thread width.
  - Previews: inline in messages, plus a full-area viewer sheet over the chat (no side panel) with semantic `.hypr-preview-badge-{idle,ok,error}` states and an empty-state `Open File…` CTA.
- **Tool Cards & Agent Banners**:
  - Tool executions render as collapsible `.hypr-tool-card` `gtk4::Revealer` accordions (`coalesce_tool_cards`), showing status dot, verb, command summary, optional status pill (`Blocked` / `Rejected` / `Failed`), and unified diff coloring.
  - Interactive Approval & SSH Password banners display severity icon, badge pill, monospace command box, and distinct approve/reject action buttons.
- **Status vs Error Distinction**: Always use `.hypr-preview-info` / `.hypr-success-banner` for progress/confirmations and `.hypr-preview-error` / `.hypr-error-banner` for failures.
- **Theme-Aware Pango**: Inline code spans in `markdown_gtk.rs` branch on `adw::StyleManager::default().is_dark()` (guarding headless unit tests with `gtk4::is_initialized()`).
- **Recents Sidebar (`hypr-recents`)**: Flat single-line rows (34px, 8px radius, no borders), grouped under sentence-case recency headers (Today, Yesterday, Previous 7 days, Previous 30 days, Older). Hover = faint neutral tint. The open chat gets a Sky Focus tint + `inset 2px 0` accent bar + 600 weight. A streaming chat gets a pulsing Terracotta dot. Destructive row actions are hidden until hover, `:focus-within`, or active. Secondary metadata (model, time) goes in tooltips, not extra lines. Rows are `ListBoxRow` activations (never buttons nested in rows) so keyboard navigation works.
- **Chat Surface**:
  - User turns are right-aligned bubbles (18px radius with a 6px tail corner). Assistant turns are unboxed text, indented 34px under an avatar + name + model-chip row.
  - Action bars (Copy, Regenerate, stats) show on hover or focus, and always on the newest reply.
  - The composer is a 22px-radius card: mode chips on the left; provider/model pickers and a round Terracotta Send (or neutral Stop) on the right; a muted model + key-hint line under it.
  - On an empty chat the composer sits centered under a time-of-day greeting.
  - Editing an earlier prompt shows `.hypr-edit-banner` at the top of the composer card: a soft sky-blue tint (`rgba(105,190,225,0.10)`, 12px radius), the `hp-edit` icon, a one-line explanation, and a flat Cancel. Edits always branch; never rewrite history in place.
- **Artifacts**: 14px-radius cards with an icon tile, title + meta line, a Preview / Code segmented control, Copy, and Expand. HTML previews sit on a white canvas, SVGs are never upscaled, and Markdown renders inline.
- **Icons**: use only bundled `hp-*-symbolic` icons (`src/ui/icons.rs`; fill-only, 16px) for anything new. Theme icon names can render as broken images under non-Adwaita themes such as Breeze.
- **Empty & Disabled Affordances**: Empty sidebars/modals display centered helpful states (`.hypr-empty-state`); the Send button stays disabled while the composer is empty, offline, or waiting on `pending_send`.
