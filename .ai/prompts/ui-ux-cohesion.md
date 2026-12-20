# UI/UX Cohesion Audit Prompt

You are acting as **Lead Product & UI/UX Designer** for **HyprPilot** (`/mnt/shared126/hyprpilot`).

Review `.ai/DESIGN_SYSTEM.md`, then inspect `src/bin/hyprpilot-tui.rs`, `src/markdown.rs`, `src/ui/`, and `assets/style*.css` for cross-surface coherence between TUI and GUI.

## Evaluation Criteria
1. **Palette & Theme Parity**: Check adherence to Obsidian Slate + Sky Focus `#69BEE1` + Terracotta `#D97757` + Emerald `#76D098` across dark and light modes; flag hardcoded dark-only hexes or raw ANSI `DarkGray`/`White`.
2. **Hierarchy & Chrome Quietness**: Ensure solid fills are reserved for primary mode/live pills and primary CTAs; avoid redundant chrome across sidebar and headerbar.
3. **Geometry, Wrapping & Scrollbars**: Verify TUI scrollbars render strictly on inner scrollable rects, wrapped code/blockquotes preserve gutters, hitboxes remain strictly within panel bounds at `80x24` and `160x44`, and narrow GUI panels do not clip controls.
4. **Feedback & Safety States**: Verify empty states, disabled send button when empty/offline, inline loading indicators, clear distinction between progress info and error banners, copy confirmations that reset, and destructive action confirmations.
