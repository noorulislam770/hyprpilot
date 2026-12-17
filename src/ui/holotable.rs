//! Interactive Star Wars Tactical Holotable for live & historical tool-execution telemetry.
//!
//! Renders an animated Cairo vector tactical graph inside both chat replies (inline mini-holotable)
//! and an interactive pan/zoom modal (`Ctrl+T` / `⤢ Tactical View`), paired with a collapsible
//! Engineering Telemetry Inspector Deck showing domain, risk policy, target, duration, redacted
//! JSON arguments, and bounded stdout/stderr/diff output.

use adw::prelude::*;
use gtk4::cairo::{self, FontSlant, FontWeight};
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::rc::{Rc, Weak};
use std::time::Duration;

use crate::agent::{
    ToolTraceNode, effective_domain, is_trace_node_active,
};
use crate::ui::copy_to_clipboard;
use crate::ui::markdown_gtk::render_diff_pango;

/// Hit target returned by [`hit_test_layout`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitTarget {
    Core,
    /// Index into the full `ToolTraceNode` slice.
    Node(usize),
}

/// Positioned tool emitter node on the tactical canvas.
#[derive(Debug, Clone, PartialEq)]
pub struct NodeGeometry {
    pub index: usize,
    pub cx: f64,
    pub cy: f64,
    pub radius: f64,
    pub turn: usize,
}

/// Computed tactical graph geometry for a canvas viewport of `(width, height)`.
#[derive(Debug, Clone, PartialEq)]
pub struct HolotableLayout {
    pub width: f64,
    pub height: f64,
    pub core_pos: (f64, f64),
    pub core_radius: f64,
    pub nodes: Vec<NodeGeometry>,
}

/// Formats millisecond durations cleanly for tactical HUD readouts.
pub fn format_duration_compact(ms: u64) -> String {
    if ms < 1_000 {
        format!("{ms}ms")
    } else if ms < 60_000 {
        format!("{:.1}s", ms as f64 / 1_000.0)
    } else {
        let secs = ms / 1_000;
        format!("{}m {}s", secs / 60, secs % 60)
    }
}

/// Formats raw byte sizes for engineering output badges.
pub fn format_bytes_compact(bytes: usize) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

/// Computes deterministic tactical node positions inside `width × height` pixels.
///
/// Groups visible nodes by reasoning turn (`turn == 0` treated as `1`), places `AI CORE` on the
/// left, and lays out turn columns left-to-right (wrapping cleanly into serpentine bands when more
/// than 5 columns exist on compact inline viewports).
pub fn compute_holotable_layout(
    nodes: &[ToolTraceNode],
    width: f64,
    height: f64,
    domain_filter: Option<&str>,
) -> HolotableLayout {
    let w = width.max(220.0);
    let h = height.max(120.0);

    let mut by_turn: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (idx, node) in nodes.iter().enumerate() {
        if let Some(filter) = domain_filter {
            if !effective_domain(node).eq_ignore_ascii_case(filter) {
                continue;
            }
        }
        let turn = node.turn.max(1);
        by_turn.entry(turn).or_default().push(idx);
    }

    if by_turn.is_empty() {
        let empty_core_r = (h * 0.135).clamp(17.0, 24.0);
        return HolotableLayout {
            width: w,
            height: h,
            core_pos: (w * 0.5, h * 0.5),
            core_radius: empty_core_r,
            nodes: Vec::new(),
        };
    }

    let turn_groups: Vec<(usize, Vec<usize>)> = by_turn.into_iter().collect();
    let max_per_col = turn_groups.iter().map(|(_, v)| v.len()).max().unwrap_or(1);
    let max_cols_per_row = if w < 640.0 { 5 } else { 8 };
    let num_cols = turn_groups.len();
    let num_rows = num_cols.div_ceil(max_cols_per_row).max(1);

    let core_radius = (h * 0.135).clamp(17.0, 24.0);
    let pad_x = 34.0 + core_radius;
    let pad_y = 34.0;

    let core_x = pad_x.min(w * 0.18);
    let core_y = if num_rows == 1 {
        h * 0.5
    } else {
        pad_y + (h - 2.0 * pad_y) * (0.5 / num_rows as f64)
    };

    let graph_left = core_x + core_radius + 48.0;
    let graph_right = (w - 38.0).max(graph_left + 40.0);
    let row_height = ((h - 2.0 * pad_y) / num_rows as f64).max(48.0);
    let node_radius = (row_height / (max_per_col as f64 * 2.55 + 0.6)).clamp(12.5, 21.0);

    let mut positioned = Vec::new();
    for (col_idx, (turn, indices)) in turn_groups.into_iter().enumerate() {
        let band = col_idx / max_cols_per_row;
        let band_pos = col_idx % max_cols_per_row;
        let cols_in_band = if band + 1 < num_rows {
            max_cols_per_row
        } else {
            num_cols - band * max_cols_per_row
        }
        .max(1);

        let frac = if cols_in_band == 1 {
            0.5
        } else {
            band_pos as f64 / (cols_in_band - 1) as f64
        };
        let eff_frac = if band % 2 == 1 { 1.0 - frac } else { frac };
        let cx = graph_left + eff_frac * (graph_right - graph_left);

        let band_top = pad_y + band as f64 * row_height;
        let count = indices.len();
        for (slot, orig_idx) in indices.into_iter().enumerate() {
            let cy = band_top + ((slot as f64 + 0.5) / count as f64) * row_height;
            positioned.push(NodeGeometry {
                index: orig_idx,
                cx,
                cy,
                radius: node_radius,
                turn,
            });
        }
    }

    positioned.sort_by_key(|g| g.index);

    HolotableLayout {
        width: w,
        height: h,
        core_pos: (core_x, core_y),
        core_radius,
        nodes: positioned,
    }
}

/// Checks whether canvas pointer coordinates `(x, y)` intersect `AI CORE` or any tool emitter.
pub fn hit_test_layout(layout: &HolotableLayout, x: f64, y: f64) -> Option<HitTarget> {
    let dx = x - layout.core_pos.0;
    let dy = y - layout.core_pos.1;
    let core_limit = layout.core_radius * 1.25;
    if dx * dx + dy * dy <= core_limit * core_limit {
        return Some(HitTarget::Core);
    }
    for node in &layout.nodes {
        let ndx = x - node.cx;
        let ndy = y - node.cy;
        let limit = node.radius * 1.25;
        if ndx * ndx + ndy * ndy <= limit * limit {
            return Some(HitTarget::Node(node.index));
        }
    }
    None
}

fn domain_color(domain: &str, dark: bool) -> (f64, f64, f64) {
    if dark {
        match domain {
            "ssh" => (0.769, 0.580, 0.910),  // Orchid #C494E8
            "web" => (0.220, 0.851, 0.753),  // Holo Teal #38D9C0
            "fs" => (0.910, 0.729, 0.384),   // Amber #E8BA62
            "diff" => (0.463, 0.816, 0.596), // Emerald #76D098
            _ => (0.302, 0.851, 1.000),      // Cyber Cyan #4DD9FF
        }
    } else {
        match domain {
            "ssh" => (0.478, 0.259, 0.659),  // #7A42A8
            "web" => (0.055, 0.455, 0.565),  // #0E7490
            "fs" => (0.620, 0.278, 0.145),   // #9E4725
            "diff" => (0.086, 0.365, 0.255), // #165D41
            _ => (0.106, 0.365, 0.549),      // #1B5D8C
        }
    }
}

fn status_color(status: &str, dark: bool) -> (f64, f64, f64) {
    if dark {
        match status {
            "ok" => (0.463, 0.816, 0.596),
            "blocked" | "rejected" | "timed_out" | "timeout" | "skipped" => (0.910, 0.729, 0.384),
            "error" | "failed" | "stopped" | "cancelled" => (0.851, 0.467, 0.341),
            _ => (0.412, 0.745, 0.882),
        }
    } else {
        match status {
            "ok" => (0.086, 0.420, 0.247),
            "blocked" | "rejected" | "timed_out" | "timeout" | "skipped" => (0.706, 0.325, 0.035),
            "error" | "failed" | "stopped" | "cancelled" => (0.557, 0.157, 0.118),
            _ => (0.106, 0.365, 0.549),
        }
    }
}

fn draw_status_vector_icon(
    cr: &cairo::Context,
    cx: f64,
    cy: f64,
    status: &str,
    rgb: (f64, f64, f64),
    phase: f64,
) {
    cr.set_source_rgba(rgb.0, rgb.1, rgb.2, 0.98);
    cr.set_line_width(1.65);
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_line_join(cairo::LineJoin::Round);
    match status {
        "ok" => {
            cr.move_to(cx - 4.0, cy + 0.2);
            cr.line_to(cx - 1.2, cy + 3.0);
            cr.line_to(cx + 4.3, cy - 2.6);
            let _ = cr.stroke();
        }
        "blocked" => {
            cr.arc(cx, cy, 3.8, 0.0, 2.0 * PI);
            cr.move_to(cx - 2.6, cy + 2.6);
            cr.line_to(cx + 2.6, cy - 2.6);
            let _ = cr.stroke();
        }
        "rejected" | "timed_out" | "timeout" => {
            cr.move_to(cx, cy - 3.3);
            cr.line_to(cx, cy + 0.8);
            let _ = cr.stroke();
            cr.arc(cx, cy + 2.8, 0.95, 0.0, 2.0 * PI);
            let _ = cr.fill();
        }
        "skipped" => {
            cr.move_to(cx - 3.4, cy - 2.3);
            cr.line_to(cx - 0.8, cy);
            cr.line_to(cx - 3.4, cy + 2.3);
            cr.move_to(cx + 0.4, cy - 2.3);
            cr.line_to(cx + 3.0, cy);
            cr.line_to(cx + 0.4, cy + 2.3);
            let _ = cr.stroke();
        }
        "error" | "failed" | "stopped" | "cancelled" => {
            cr.move_to(cx - 3.2, cy - 3.2);
            cr.line_to(cx + 3.2, cy + 3.2);
            cr.move_to(cx + 3.2, cy - 3.2);
            cr.line_to(cx - 3.2, cy + 3.2);
            let _ = cr.stroke();
        }
        _ => {
            let _ = cr.save();
            cr.translate(cx, cy);
            cr.rotate(phase * 2.0 * PI);
            let d = 3.5;
            cr.move_to(0.0, -d);
            cr.line_to(d, 0.0);
            cr.line_to(0.0, d);
            cr.line_to(-d, 0.0);
            cr.close_path();
            let _ = cr.stroke();
            let _ = cr.restore();
        }
    }
}

fn hex_path(cr: &cairo::Context, cx: f64, cy: f64, r: f64) {
    cr.new_path();
    for i in 0..6 {
        let angle = (i as f64) * PI / 3.0 - PI / 6.0;
        let x = cx + r * angle.cos();
        let y = cy + r * angle.sin();
        if i == 0 {
            cr.move_to(x, y);
        } else {
            cr.line_to(x, y);
        }
    }
    cr.close_path();
}

fn cubic_bezier_point(
    p0: (f64, f64),
    p1: (f64, f64),
    p2: (f64, f64),
    p3: (f64, f64),
    t: f64,
) -> (f64, f64) {
    let u = 1.0 - t;
    let tt = t * t;
    let uu = u * u;
    let uuu = uu * u;
    let ttt = tt * t;
    let x = uuu * p0.0 + 3.0 * uu * t * p1.0 + 3.0 * u * tt * p2.0 + ttt * p3.0;
    let y = uuu * p0.1 + 3.0 * uu * t * p1.1 + 3.0 * u * tt * p2.1 + ttt * p3.1;
    (x, y)
}

fn draw_centered_text(cr: &cairo::Context, cx: f64, cy: f64, text: &str) {
    if let Ok(ext) = cr.text_extents(text) {
        cr.move_to(cx - ext.width() * 0.5 - ext.x_bearing(), cy);
        let _ = cr.show_text(text);
    }
}

fn clip_label(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

fn draw_conduit(
    cr: &cairo::Context,
    from: (f64, f64),
    to: (f64, f64),
    rgb: (f64, f64, f64),
    alpha: f64,
    phase: f64,
    animated: bool,
    reverse_packet: bool,
) {
    let dx = to.0 - from.0;
    let cp_off = (dx.abs() * 0.45).max(28.0);
    let p1 = if dx >= 0.0 {
        (from.0 + cp_off, from.1)
    } else {
        (from.0 - cp_off, from.1)
    };
    let p2 = if dx >= 0.0 {
        (to.0 - cp_off, to.1)
    } else {
        (to.0 + cp_off, to.1)
    };

    // Outer holographic glow
    cr.set_source_rgba(rgb.0, rgb.1, rgb.2, alpha * 0.22);
    cr.set_line_width(4.5);
    cr.move_to(from.0, from.1);
    cr.curve_to(p1.0, p1.1, p2.0, p2.1, to.0, to.1);
    let _ = cr.stroke();

    // Inner bright beam
    cr.set_source_rgba(rgb.0, rgb.1, rgb.2, alpha * 0.85);
    cr.set_line_width(1.35);
    cr.move_to(from.0, from.1);
    cr.curve_to(p1.0, p1.1, p2.0, p2.1, to.0, to.1);
    let _ = cr.stroke();

    // Traveling photon pulse
    if animated {
        for pulse_idx in 0..2 {
            let mut t = (phase + pulse_idx as f64 * 0.5) % 1.0;
            if reverse_packet {
                t = 1.0 - t;
            }
            let (px, py) = cubic_bezier_point(from, p1, p2, to, t);
            cr.set_source_rgba(rgb.0, rgb.1, rgb.2, 0.35);
            cr.arc(px, py, 5.2, 0.0, 2.0 * PI);
            let _ = cr.fill();
            cr.set_source_rgba(0.94, 0.99, 1.0, 0.95);
            cr.arc(px, py, 2.2, 0.0, 2.0 * PI);
            let _ = cr.fill();
        }
    }
}

#[derive(Clone)]
struct DrawParams<'a> {
    nodes: &'a [ToolTraceNode],
    model: &'a str,
    live: bool,
    domain_filter: Option<&'a str>,
    selected: Option<HitTarget>,
    hovered: Option<HitTarget>,
    phase: f64,
    zoom: f64,
    pan: (f64, f64),
    is_dragging: bool,
}

fn draw_holotable(cr: &cairo::Context, width: f64, height: f64, p: &DrawParams<'_>) {
    let dark = !gtk4::is_initialized() || adw::StyleManager::default().is_dark();

    // 1. Holographic backdrop radial gradient
    let grad = cairo::RadialGradient::new(
        width * 0.42,
        height * 0.48,
        8.0,
        width * 0.5,
        height * 0.5,
        width.max(height) * 0.78,
    );
    if dark {
        grad.add_color_stop_rgba(0.0, 0.039, 0.090, 0.157, 1.0); // #0A1728
        grad.add_color_stop_rgba(1.0, 0.020, 0.039, 0.071, 1.0); // #050A12
    } else {
        grad.add_color_stop_rgba(0.0, 0.953, 0.980, 1.000, 1.0); // #F3FAFF
        grad.add_color_stop_rgba(1.0, 0.894, 0.945, 0.980, 1.0); // #E4F1FA
    }
    let _ = cr.set_source(&grad);
    cr.rectangle(0.0, 0.0, width, height);
    let _ = cr.fill();

    // 2. Subtle tactical grid + horizontal holoprojector scanlines
    let grid_rgb = if dark {
        (0.302, 0.851, 1.0)
    } else {
        (0.106, 0.365, 0.549)
    };
    cr.set_source_rgba(grid_rgb.0, grid_rgb.1, grid_rgb.2, if dark { 0.055 } else { 0.08 });
    cr.set_line_width(1.0);
    let step = 28.0;
    let mut gx = 14.0;
    while gx < width {
        cr.move_to(gx, 0.0);
        cr.line_to(gx, height);
        gx += step;
    }
    let mut gy = 14.0;
    while gy < height {
        cr.move_to(0.0, gy);
        cr.line_to(width, gy);
        gy += step;
    }
    let _ = cr.stroke();

    if dark {
        cr.set_source_rgba(0.412, 0.745, 0.882, 0.028);
        let mut sy = 2.0;
        while sy < height {
            cr.move_to(0.0, sy);
            cr.line_to(width, sy);
            sy += 4.0;
        }
        let _ = cr.stroke();
    }

    // Apply modal zoom/pan transform around canvas center
    let layout = compute_holotable_layout(
        p.nodes,
        width / p.zoom.max(0.25),
        height / p.zoom.max(0.25),
        p.domain_filter,
    );

    let _ = cr.save();
    cr.translate(
        width * 0.5 + p.pan.0,
        height * 0.5 + p.pan.1,
    );
    cr.scale(p.zoom, p.zoom);
    cr.translate(-layout.width * 0.5, -layout.height * 0.5);

    // 3. Animated targeting radar pulse behind active node or AI CORE
    let active_geom = layout
        .nodes
        .iter()
        .find(|g| p.nodes.get(g.index).is_some_and(|n| is_trace_node_active(&n.status)));
    let synthesizing = p.live && active_geom.is_none();
    if p.live || active_geom.is_some() {
        let (rx, ry, base_r, pulse_rgb) = if let Some(ag) = active_geom {
            let dom = effective_domain(&p.nodes[ag.index]);
            (ag.cx, ag.cy, ag.radius, domain_color(dom, dark))
        } else {
            (
                layout.core_pos.0,
                layout.core_pos.1,
                layout.core_radius,
                if dark { (0.412, 0.745, 0.882) } else { (0.106, 0.365, 0.549) },
            )
        };
        let ripple = (p.phase * 1.4) % 1.0;
        cr.set_source_rgba(pulse_rgb.0, pulse_rgb.1, pulse_rgb.2, (1.0 - ripple) * 0.45);
        cr.set_line_width(1.6);
        cr.arc(rx, ry, base_r + ripple * 22.0, 0.0, 2.0 * PI);
        let _ = cr.stroke();
    }

    // 4. Energy conduits linking AI CORE -> turns -> AI CORE synthesis arc
    let mut by_turn: BTreeMap<usize, Vec<&NodeGeometry>> = BTreeMap::new();
    for geom in &layout.nodes {
        by_turn.entry(geom.turn).or_default().push(geom);
    }
    let hover_node_idx = match p.hovered {
        Some(HitTarget::Node(idx)) => Some(idx),
        _ => None,
    };

    let turn_keys: Vec<usize> = by_turn.keys().copied().collect();
    if let Some(&first_turn) = turn_keys.first() {
        for geom in &by_turn[&first_turn] {
            let node = &p.nodes[geom.index];
            let rgb = domain_color(effective_domain(node), dark);
            let dimmed = hover_node_idx.is_some_and(|h| h != geom.index);
            let alpha = if dimmed { 0.25 } else { 0.82 };
            let active = is_trace_node_active(&node.status);
            draw_conduit(
                cr,
                (layout.core_pos.0 + layout.core_radius, layout.core_pos.1),
                (geom.cx - geom.radius, geom.cy),
                rgb,
                alpha,
                p.phase,
                active,
                false,
            );
        }
    }

    for win in turn_keys.windows(2) {
        let prev_nodes = &by_turn[&win[0]];
        let next_nodes = &by_turn[&win[1]];
        for prev in prev_nodes {
            for next in next_nodes {
                let next_node = &p.nodes[next.index];
                let rgb = domain_color(effective_domain(next_node), dark);
                let dimmed = hover_node_idx
                    .is_some_and(|h| h != prev.index && h != next.index);
                let active = is_trace_node_active(&next_node.status);
                draw_conduit(
                    cr,
                    (prev.cx + prev.radius, prev.cy),
                    (next.cx - next.radius, next.cy),
                    rgb,
                    if dimmed { 0.20 } else { 0.72 },
                    p.phase,
                    active,
                    false,
                );
            }
        }
    }

    // Synthesis return arc from last turn back to AI CORE while synthesizing
    if synthesizing {
        if let Some(&last_turn) = turn_keys.last() {
            if let Some(last_geom) = by_turn[&last_turn].first() {
                let synth_rgb = if dark {
                    (0.851, 0.467, 0.341)
                } else {
                    (0.769, 0.353, 0.220)
                };
                draw_conduit(
                    cr,
                    (layout.core_pos.0, layout.core_pos.1 + layout.core_radius),
                    (last_geom.cx, last_geom.cy + last_geom.radius),
                    synth_rgb,
                    0.55,
                    p.phase,
                    true,
                    true,
                );
            }
        }
    }

    // 5. Draw AI CORE emitter
    let core_selected = p.selected == Some(HitTarget::Core);
    let core_hovered = p.hovered == Some(HitTarget::Core);
    let core_rgb = if synthesizing {
        if dark { (0.851, 0.467, 0.341) } else { (0.769, 0.353, 0.220) }
    } else if dark {
        (0.412, 0.745, 0.882)
    } else {
        (0.106, 0.365, 0.549)
    };

    // Rotating orbital dashed ring
    let _ = cr.save();
    cr.translate(layout.core_pos.0, layout.core_pos.1);
    cr.rotate(p.phase * 2.0 * PI);
    cr.set_source_rgba(core_rgb.0, core_rgb.1, core_rgb.2, if p.live { 0.75 } else { 0.35 });
    cr.set_line_width(1.3);
    cr.set_dash(&[6.0, 5.0], 0.0);
    cr.arc(0.0, 0.0, layout.core_radius + 5.5, 0.0, 2.0 * PI);
    let _ = cr.stroke();
    cr.set_dash(&[], 0.0);
    let _ = cr.restore();

    hex_path(cr, layout.core_pos.0, layout.core_pos.1, layout.core_radius);
    if dark {
        cr.set_source_rgba(0.055, 0.110, 0.188, 0.94);
    } else {
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.96);
    }
    let _ = cr.fill_preserve();
    cr.set_source_rgba(
        core_rgb.0,
        core_rgb.1,
        core_rgb.2,
        if core_selected || core_hovered { 1.0 } else { 0.78 },
    );
    cr.set_line_width(if core_selected { 2.4 } else { 1.6 });
    let _ = cr.stroke();

    cr.select_font_face("Sans", FontSlant::Normal, FontWeight::Bold);
    cr.set_font_size(9.5);
    cr.set_source_rgba(core_rgb.0, core_rgb.1, core_rgb.2, 0.98);
    draw_centered_text(cr, layout.core_pos.0, layout.core_pos.1 - 1.0, "AI");
    cr.set_font_size(7.8);
    draw_centered_text(cr, layout.core_pos.0, layout.core_pos.1 + 9.0, "CORE");

    if !p.model.trim().is_empty() {
        cr.select_font_face("Monospace", FontSlant::Normal, FontWeight::Normal);
        cr.set_font_size(8.5);
        if dark {
            cr.set_source_rgba(0.659, 0.706, 0.776, 0.85);
        } else {
            cr.set_source_rgba(0.275, 0.329, 0.427, 0.90);
        }
        draw_centered_text(
            cr,
            layout.core_pos.0,
            layout.core_pos.1 + layout.core_radius + 15.0,
            &clip_label(p.model, 14),
        );
    }

    if core_selected {
        draw_lock_brackets(
            cr,
            layout.core_pos.0,
            layout.core_pos.1,
            layout.core_radius + 9.0,
            core_rgb,
        );
    }

    // 6. Draw Tool Emitter Hex Nodes
    for geom in &layout.nodes {
        let node = &p.nodes[geom.index];
        let dom = effective_domain(node);
        let d_rgb = domain_color(dom, dark);
        let s_rgb = status_color(&node.status, dark);
        let is_active = is_trace_node_active(&node.status);
        let is_selected = p.selected == Some(HitTarget::Node(geom.index));
        let is_hovered = p.hovered == Some(HitTarget::Node(geom.index));

        if is_active {
            // Rotating 3-segment Star Wars targeting ring
            let _ = cr.save();
            cr.translate(geom.cx, geom.cy);
            cr.rotate(-p.phase * 2.0 * PI);
            cr.set_source_rgba(d_rgb.0, d_rgb.1, d_rgb.2, 0.88);
            cr.set_line_width(1.6);
            cr.set_dash(&[8.0, 5.0], 0.0);
            cr.arc(0.0, 0.0, geom.radius + 5.0, 0.0, 2.0 * PI);
            let _ = cr.stroke();
            cr.set_dash(&[], 0.0);
            let _ = cr.restore();
        }

        // Outer domain aura on hover/select
        if is_selected || is_hovered {
            hex_path(cr, geom.cx, geom.cy, geom.radius + 4.5);
            cr.set_source_rgba(d_rgb.0, d_rgb.1, d_rgb.2, 0.16);
            let _ = cr.fill();
        }

        hex_path(cr, geom.cx, geom.cy, geom.radius);
        if dark {
            cr.set_source_rgba(0.067, 0.102, 0.165, 0.96);
        } else {
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.97);
        }
        let _ = cr.fill_preserve();
        cr.set_source_rgba(
            d_rgb.0,
            d_rgb.1,
            d_rgb.2,
            if is_selected || is_hovered || is_active { 1.0 } else { 0.72 },
        );
        cr.set_line_width(if is_selected { 2.4 } else { 1.5 });
        let _ = cr.stroke();

        // Top step + domain tag inside node
        cr.select_font_face("Monospace", FontSlant::Normal, FontWeight::Bold);
        cr.set_font_size(if geom.radius < 15.0 { 7.2 } else { 8.0 });
        cr.set_source_rgba(d_rgb.0, d_rgb.1, d_rgb.2, 0.95);
        draw_centered_text(
            cr,
            geom.cx,
            geom.cy - 2.0,
            &format!("{:02} {}", node.step, dom.to_ascii_uppercase()),
        );

        // Crisp pure-Cairo vector status icon inside lower half (immune to font tofu)
        draw_status_vector_icon(cr, geom.cx, geom.cy + geom.radius * 0.36, &node.status, s_rgb, p.phase);

        // Tool name above node
        cr.select_font_face("Monospace", FontSlant::Normal, FontWeight::Bold);
        cr.set_font_size(8.6);
        if dark {
            cr.set_source_rgba(0.925, 0.941, 0.965, 0.92);
        } else {
            cr.set_source_rgba(0.094, 0.125, 0.188, 0.92);
        }
        draw_centered_text(
            cr,
            geom.cx,
            geom.cy - geom.radius - 10.0,
            &clip_label(&node.tool, 15),
        );

        // Duration or live target below node
        cr.select_font_face("Monospace", FontSlant::Normal, FontWeight::Normal);
        cr.set_font_size(8.0);
        let sub = if let Some(ms) = node.duration_ms {
            format_duration_compact(ms)
        } else if !node.target.trim().is_empty() {
            clip_label(&node.target, 14)
        } else {
            node.status.replace('_', " ")
        };
        cr.set_source_rgba(s_rgb.0, s_rgb.1, s_rgb.2, 0.92);
        draw_centered_text(cr, geom.cx, geom.cy + geom.radius + 11.5, &sub);

        if is_selected {
            draw_lock_brackets(cr, geom.cx, geom.cy, geom.radius + 5.5, d_rgb);
        }
    }

    let _ = cr.restore();

    // 7. HUD Corner Reticles (screen space)
    let hud_rgb = if dark {
        (0.412, 0.745, 0.882, 0.45)
    } else {
        (0.106, 0.365, 0.549, 0.42)
    };
    cr.set_source_rgba(hud_rgb.0, hud_rgb.1, hud_rgb.2, hud_rgb.3);
    cr.set_line_width(1.5);
    let m = 7.0;
    let arm = 12.0;
    for (cx, cy, sx, sy) in [
        (m, m, 1.0, 1.0),
        (width - m, m, -1.0, 1.0),
        (m, height - m, 1.0, -1.0),
        (width - m, height - m, -1.0, -1.0),
    ] {
        cr.move_to(cx + sx * arm, cy);
        cr.line_to(cx, cy);
        cr.line_to(cx, cy + sy * arm);
    }
    let _ = cr.stroke();

    // Top-right HUD telemetry tag
    cr.select_font_face("Monospace", FontSlant::Normal, FontWeight::Bold);
    cr.set_font_size(8.5);
    cr.set_source_rgba(hud_rgb.0, hud_rgb.1, hud_rgb.2, 0.75);
    let hud_text = if p.live {
        format!("SEC-01 // LIVE ({}/{})", layout.nodes.len(), p.nodes.len())
    } else {
        format!("SEC-01 // {} OPS", p.nodes.len())
    };
    if let Ok(ext) = cr.text_extents(&hud_text) {
        cr.move_to(width - ext.width() - 14.0, 17.0);
        let _ = cr.show_text(&hud_text);
    }

    // 8. On-canvas hover callout
    if !p.is_dragging {
        if let Some(HitTarget::Node(idx)) = p.hovered {
            if let (Some(node), Some(geom)) = (
                p.nodes.get(idx),
                layout.nodes.iter().find(|g| g.index == idx),
            ) {
                let sx = width * 0.5 + p.pan.0 + (geom.cx - layout.width * 0.5) * p.zoom;
                let sy = height * 0.5 + p.pan.1 + (geom.cy - layout.height * 0.5) * p.zoom;
                let tip_w = 246.0_f64.min(width - 20.0);
                let tip_h = 56.0;
                let tx = (sx - tip_w * 0.5).clamp(10.0, (width - tip_w - 10.0).max(10.0));
                let ty = if sy > height * 0.52 {
                    (sy - geom.radius * p.zoom - tip_h - 14.0).max(10.0)
                } else {
                    (sy + geom.radius * p.zoom + 16.0).min((height - tip_h - 10.0).max(10.0))
                };

                let dom = effective_domain(node);
                let d_rgb = domain_color(dom, dark);
                if dark {
                    cr.set_source_rgba(0.047, 0.082, 0.141, 0.94);
                } else {
                    cr.set_source_rgba(1.0, 1.0, 1.0, 0.96);
                }
                cr.rectangle(tx, ty, tip_w, tip_h);
                let _ = cr.fill_preserve();
                cr.set_source_rgba(d_rgb.0, d_rgb.1, d_rgb.2, 0.72);
                cr.set_line_width(1.2);
                let _ = cr.stroke();

                cr.select_font_face("Monospace", FontSlant::Normal, FontWeight::Bold);
                cr.set_font_size(9.5);
                cr.set_source_rgba(d_rgb.0, d_rgb.1, d_rgb.2, 0.98);
                cr.move_to(tx + 9.0, ty + 16.0);
                let _ = cr.show_text(&clip_label(
                    &format!(
                        "{:02} {} [{}]",
                        node.step,
                        node.tool,
                        dom.to_ascii_uppercase()
                    ),
                    32,
                ));

                cr.select_font_face("Sans", FontSlant::Normal, FontWeight::Normal);
                cr.set_font_size(9.5);
                if dark {
                    cr.set_source_rgba(0.86, 0.90, 0.95, 0.94);
                } else {
                    cr.set_source_rgba(0.14, 0.18, 0.26, 0.94);
                }
                cr.move_to(tx + 9.0, ty + 32.0);
                let _ = cr.show_text(&clip_label(&node.purpose, 34));

                cr.select_font_face("Monospace", FontSlant::Normal, FontWeight::Normal);
                cr.set_font_size(8.3);
                if dark {
                    cr.set_source_rgba(0.55, 0.65, 0.78, 0.85);
                } else {
                    cr.set_source_rgba(0.32, 0.40, 0.50, 0.90);
                }
                let hint = if !node.target.trim().is_empty() {
                    format!("{} · Click to inspect", clip_label(&node.target, 20))
                } else {
                    "Click to inspect telemetry".to_string()
                };
                cr.move_to(tx + 9.0, ty + 47.0);
                let _ = cr.show_text(&hint);
            }
        }
    }
}

fn draw_lock_brackets(cr: &cairo::Context, cx: f64, cy: f64, half: f64, rgb: (f64, f64, f64)) {
    let arm = 6.5;
    cr.set_source_rgba(rgb.0, rgb.1, rgb.2, 0.95);
    cr.set_line_width(1.8);
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let bx = cx + sx * half;
        let by = cy + sy * half;
        cr.move_to(bx - sx * arm, by);
        cr.line_to(bx, by);
        cr.line_to(bx, by - sy * arm);
    }
    let _ = cr.stroke();
}

struct HolotableState {
    nodes: Vec<ToolTraceNode>,
    model: String,
    live: bool,
    domain_filter: Option<String>,
    selected: Option<HitTarget>,
    hovered: Option<HitTarget>,
    phase: f64,
    idle_frames: u32,
    anim_running: bool,
    zoom: f64,
    pan: (f64, f64),
    drag_origin: (f64, f64),
    is_dragging: bool,
    // Widgets updated dynamically on `update()` / selection changes (`area_weak` prevents Rc cycles):
    area_weak: glib::WeakRef<gtk4::DrawingArea>,
    stats_lbl: gtk4::Label,
    phase_lbl: gtk4::Label,
    filter_box: gtk4::Box,
    inspector_rev: gtk4::Revealer,
    inspector_box: gtk4::Box,
}

impl HolotableState {
    fn queue_draw(&self) {
        if let Some(area) = self.area_weak.upgrade() {
            area.queue_draw();
        }
    }

    fn area_size(&self) -> (f64, f64) {
        if let Some(area) = self.area_weak.upgrade() {
            (
                f64::from(area.width()).max(220.0),
                f64::from(area.height()).max(120.0),
            )
        } else {
            (220.0, 120.0)
        }
    }

    fn set_cursor(&self, name: Option<&str>) {
        if let Some(area) = self.area_weak.upgrade() {
            area.set_cursor_from_name(name);
        }
    }
}

fn inline_canvas_height(nodes: &[ToolTraceNode], live: bool) -> i32 {
    let mut by_turn: BTreeMap<usize, usize> = BTreeMap::new();
    for n in nodes {
        *by_turn.entry(n.turn.max(1)).or_insert(0) += 1;
    }
    let max_stack = by_turn.into_values().max().unwrap_or(1).max(1) as i32;
    if live {
        (max_stack * 96 + 44).clamp(200, 320)
    } else {
        (max_stack * 90 + 36).clamp(168, 300)
    }
}

/// Interactive handle to a mounted Star Wars Tactical Holotable widget (live or archived).
#[derive(Clone)]
pub struct HolotableHandle {
    pub root: gtk4::Box,
    state: Rc<RefCell<HolotableState>>,
}

impl HolotableHandle {
    /// Updates the Holotable in-place during streaming without destroying canvas hover/selection state.
    pub fn update(&self, nodes: &[ToolTraceNode], model: Option<&str>, live: bool) {
        {
            let mut st = self.state.borrow_mut();
            let prev_len = st.nodes.len();
            st.nodes = nodes.to_vec();
            if let Some(m) = model {
                st.model = m.to_string();
            }
            st.live = live;
            st.idle_frames = 0;

            if live && nodes.len() > prev_len {
                // Auto-select latest node when new tool fires during live run if inspector open.
                if st.inspector_rev.reveals_child() {
                    st.selected = Some(HitTarget::Node(nodes.len() - 1));
                }
            }
            if let Some(HitTarget::Node(idx)) = st.selected {
                if idx >= st.nodes.len() {
                    st.selected = st.nodes.len().checked_sub(1).map(HitTarget::Node);
                }
            }
            if let Some(area) = st.area_weak.upgrade() {
                area.set_content_height(inline_canvas_height(&st.nodes, st.live));
            }
        }
        refresh_header_and_filters(&self.state);
        refresh_inspector(&self.state);
        ensure_animation_loop(&self.state);
        self.state.borrow().queue_draw();
    }
}

/// Builds a collapsed-inspector inline Star Wars Tactical Holotable card for completed messages.
pub fn build_holotable_card(nodes: &[ToolTraceNode]) -> gtk4::Box {
    build_holotable_internal(nodes, None, false, false).root
}

/// Builds a live-updating Star Wars Tactical Holotable handle (`200–320px` expanded canvas) for streams.
pub fn build_live_holotable_card(nodes: &[ToolTraceNode], model: &str) -> HolotableHandle {
    build_holotable_internal(nodes, Some(model), true, false)
}

fn ensure_animation_loop(state_rc: &Rc<RefCell<HolotableState>>) {
    let (should_start, area_weak) = {
        let mut st = state_rc.borrow_mut();
        if st.anim_running {
            return;
        }
        let has_active = st.live || st.nodes.iter().any(|n| is_trace_node_active(&n.status));
        if !has_active && st.idle_frames > 15 {
            return;
        }
        st.anim_running = true;
        (true, st.area_weak.clone())
    };
    if !should_start {
        return;
    }

    let state_weak: Weak<RefCell<HolotableState>> = Rc::downgrade(state_rc);
    gtk4::glib::timeout_add_local(Duration::from_millis(33), move || {
        let Some(area) = area_weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        let Some(state_strong) = state_weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        let keep_going = {
            let mut st = state_strong.borrow_mut();
            let has_active = st.live || st.nodes.iter().any(|n| is_trace_node_active(&n.status));
            if !area.is_mapped() {
                st.idle_frames = st.idle_frames.saturating_add(1);
                if st.idle_frames > 30 {
                    st.anim_running = false;
                    false
                } else {
                    true
                }
            } else if has_active {
                st.phase = (st.phase + 0.022) % 1.0;
                st.idle_frames = 0;
                true
            } else {
                st.phase = (st.phase + 0.012) % 1.0;
                st.idle_frames = st.idle_frames.saturating_add(1);
                if st.idle_frames > 15 {
                    st.anim_running = false;
                    false
                } else {
                    true
                }
            }
        };
        if keep_going {
            area.queue_draw();
            glib::ControlFlow::Continue
        } else {
            glib::ControlFlow::Break
        }
    });
}

fn build_holotable_internal(
    nodes: &[ToolTraceNode],
    model: Option<&str>,
    live: bool,
    modal_mode: bool,
) -> HolotableHandle {
    let root = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    root.add_css_class("hypr-holo-card");
    if modal_mode {
        root.add_css_class("hypr-holo-modal-root");
    }
    root.set_overflow(gtk4::Overflow::Hidden);

    // Header row
    let header = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    header.add_css_class("hypr-holo-header");

    let glyph = gtk4::Label::new(Some("✦"));
    glyph.add_css_class("hypr-holo-glyph");

    let title = gtk4::Label::new(Some("TACTICAL HOLOTABLE"));
    title.add_css_class("hypr-holo-title");
    title.set_xalign(0.0);

    let stats_lbl = gtk4::Label::new(None);
    stats_lbl.add_css_class("hypr-holo-stats");
    stats_lbl.set_hexpand(true);
    stats_lbl.set_xalign(0.0);

    let phase_lbl = gtk4::Label::new(None);
    phase_lbl.add_css_class("hypr-holo-phase");

    let filter_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
    filter_box.add_css_class("hypr-holo-filters");

    let modal_btn = gtk4::Button::from_icon_name("hp-expand-symbolic");
    modal_btn.add_css_class("flat");
    modal_btn.add_css_class("hypr-holo-btn");
    modal_btn.set_tooltip_text(Some("Open full Tactical Holotable (Ctrl+T)"));
    modal_btn.set_visible(!modal_mode);

    let collapse_btn = gtk4::ToggleButton::with_label("Collapse");
    collapse_btn.add_css_class("flat");
    collapse_btn.add_css_class("hypr-holo-btn");
    collapse_btn.set_active(false);
    collapse_btn.set_visible(!modal_mode);

    header.append(&glyph);
    header.append(&title);
    header.append(&stats_lbl);
    header.append(&phase_lbl);
    if !modal_mode {
        header.append(&modal_btn);
        header.append(&collapse_btn);
    }

    // Canvas container
    let area = gtk4::DrawingArea::new();
    area.set_hexpand(true);
    if modal_mode {
        area.set_vexpand(true);
        area.set_content_height(360);
    } else {
        area.set_content_height(inline_canvas_height(nodes, live));
    }
    area.add_css_class("hypr-holo-canvas");

    let canvas_frame = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    canvas_frame.add_css_class("hypr-holo-canvas-frame");
    canvas_frame.append(&filter_box);
    canvas_frame.append(&area);

    let canvas_rev = gtk4::Revealer::new();
    canvas_rev.set_transition_type(gtk4::RevealerTransitionType::SlideDown);
    canvas_rev.set_transition_duration(150);
    canvas_rev.set_reveal_child(true);
    canvas_rev.set_child(Some(&canvas_frame));

    // Engineering Telemetry Inspector Deck
    let inspector_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    inspector_box.add_css_class("hypr-holo-inspector");

    let inspector_rev = gtk4::Revealer::new();
    inspector_rev.set_transition_type(gtk4::RevealerTransitionType::SlideDown);
    inspector_rev.set_transition_duration(150);
    inspector_rev.set_reveal_child(modal_mode && !nodes.is_empty());
    inspector_rev.set_child(Some(&inspector_box));

    let initial_selected = if modal_mode {
        nodes.len().checked_sub(1).map(HitTarget::Node).or(Some(HitTarget::Core))
    } else {
        None
    };

    let state = Rc::new(RefCell::new(HolotableState {
        nodes: nodes.to_vec(),
        model: model.unwrap_or_default().to_string(),
        live,
        domain_filter: None,
        selected: initial_selected,
        hovered: None,
        phase: 0.0,
        idle_frames: 0,
        anim_running: false,
        zoom: 1.0,
        pan: (0.0, 0.0),
        drag_origin: (0.0, 0.0),
        is_dragging: false,
        area_weak: area.downgrade(),
        stats_lbl,
        phase_lbl,
        filter_box,
        inspector_rev: inspector_rev.clone(),
        inspector_box,
    }));

    // DrawingArea owns a strong Rc<RefCell<HolotableState>> so archived cards stay alive until
    // GTK drops the DrawingArea (while `area_weak` inside state guarantees zero Rc cycles).
    {
        let st_strong = Rc::clone(&state);
        area.set_draw_func(move |_da, cr, w, h| {
            let st = st_strong.borrow();
            let params = DrawParams {
                nodes: &st.nodes,
                model: &st.model,
                live: st.live,
                domain_filter: st.domain_filter.as_deref(),
                selected: st.selected,
                hovered: st.hovered,
                phase: st.phase,
                zoom: st.zoom,
                pan: st.pan,
                is_dragging: st.is_dragging,
            };
            draw_holotable(cr, f64::from(w), f64::from(h), &params);
        });
    }

    // Hover motion controller
    {
        let motion = gtk4::EventControllerMotion::new();
        let st_weak = Rc::downgrade(&state);
        motion.connect_motion(move |_, x, y| {
            let Some(st_rc) = st_weak.upgrade() else { return };
            let changed = {
                let mut st = st_rc.borrow_mut();
                let (w, h) = st.area_size();
                let layout = compute_holotable_layout(
                    &st.nodes,
                    w / st.zoom.max(0.25),
                    h / st.zoom.max(0.25),
                    st.domain_filter.as_deref(),
                );
                let lx = layout.width * 0.5 + (x - w * 0.5 - st.pan.0) / st.zoom.max(0.25);
                let ly = layout.height * 0.5 + (y - h * 0.5 - st.pan.1) / st.zoom.max(0.25);
                let hit = hit_test_layout(&layout, lx, ly);
                let prev = st.hovered;
                st.hovered = hit;
                st.set_cursor(hit.map(|_| "pointer"));
                prev != hit
            };
            if changed {
                st_rc.borrow().queue_draw();
            }
        });
        let st_weak_leave = Rc::downgrade(&state);
        motion.connect_leave(move |_| {
            let Some(st_rc) = st_weak_leave.upgrade() else { return };
            {
                let mut st = st_rc.borrow_mut();
                st.hovered = None;
                st.set_cursor(None);
            }
            st_rc.borrow().queue_draw();
        });
        area.add_controller(motion);
    }

    // Click selection controller
    {
        let click = gtk4::GestureClick::new();
        let st_weak = Rc::downgrade(&state);
        click.connect_released(move |_, _, x, y| {
            let Some(st_rc) = st_weak.upgrade() else { return };
            let hit = {
                let st = st_rc.borrow();
                let (w, h) = st.area_size();
                let layout = compute_holotable_layout(
                    &st.nodes,
                    w / st.zoom.max(0.25),
                    h / st.zoom.max(0.25),
                    st.domain_filter.as_deref(),
                );
                let lx = layout.width * 0.5 + (x - w * 0.5 - st.pan.0) / st.zoom.max(0.25);
                let ly = layout.height * 0.5 + (y - h * 0.5 - st.pan.1) / st.zoom.max(0.25);
                hit_test_layout(&layout, lx, ly)
            };
            if let Some(target) = hit {
                {
                    let mut st = st_rc.borrow_mut();
                    st.idle_frames = 0;
                    if !modal_mode && st.selected == Some(target) && st.inspector_rev.reveals_child() {
                        st.inspector_rev.set_reveal_child(false);
                        st.selected = None;
                    } else {
                        st.selected = Some(target);
                        st.inspector_rev.set_reveal_child(true);
                    }
                }
                refresh_inspector(&st_rc);
                ensure_animation_loop(&st_rc);
                st_rc.borrow().queue_draw();
            }
        });
        area.add_controller(click);
    }

    // Pan & Zoom controllers in modal mode
    if modal_mode {
        let drag = gtk4::GestureDrag::new();
        let st_weak_b = Rc::downgrade(&state);
        drag.connect_drag_begin(move |_, _, _| {
            if let Some(st_rc) = st_weak_b.upgrade() {
                let mut st = st_rc.borrow_mut();
                st.drag_origin = st.pan;
                st.is_dragging = true;
            }
        });
        let st_weak_u = Rc::downgrade(&state);
        drag.connect_drag_update(move |_, dx, dy| {
            if let Some(st_rc) = st_weak_u.upgrade() {
                {
                    let mut st = st_rc.borrow_mut();
                    let base = st.drag_origin;
                    st.pan = (base.0 + dx, base.1 + dy);
                }
                st_rc.borrow().queue_draw();
            }
        });
        let st_weak_e = Rc::downgrade(&state);
        drag.connect_drag_end(move |_, _, _| {
            if let Some(st_rc) = st_weak_e.upgrade() {
                {
                    st_rc.borrow_mut().is_dragging = false;
                }
                st_rc.borrow().queue_draw();
            }
        });
        area.add_controller(drag);

        let scroll = gtk4::EventControllerScroll::new(gtk4::EventControllerScrollFlags::VERTICAL);
        let st_weak_s = Rc::downgrade(&state);
        scroll.connect_scroll(move |_, _, dy| {
            let Some(st_rc) = st_weak_s.upgrade() else {
                return glib::Propagation::Proceed;
            };
            if dy != 0.0 {
                {
                    let mut st = st_rc.borrow_mut();
                    let factor = if dy < 0.0 { 1.1 } else { 1.0 / 1.1 };
                    st.zoom = (st.zoom * factor).clamp(0.55, 2.5);
                }
                st_rc.borrow().queue_draw();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        area.add_controller(scroll);
    }

    // Collapse inline canvas toggle
    if !modal_mode {
        let rev_ref = canvas_rev.clone();
        collapse_btn.connect_toggled(move |b| {
            let collapsed = b.is_active();
            rev_ref.set_reveal_child(!collapsed);
            b.set_label(if collapsed { "Expand" } else { "Collapse" });
        });

        let st_weak_m = Rc::downgrade(&state);
        modal_btn.connect_clicked(move |btn| {
            let Some(st_rc) = st_weak_m.upgrade() else { return };
            let (nodes_snap, model_snap, live_snap) = {
                let st = st_rc.borrow();
                (st.nodes.clone(), st.model.clone(), st.live)
            };
            let parent = btn.root().and_then(|r| r.downcast::<gtk4::Window>().ok());
            show_tactical_holotable_modal(parent.as_ref(), &nodes_snap, &model_snap, live_snap);
        });
    }

    root.append(&header);
    if modal_mode {
        let paned = gtk4::Paned::new(gtk4::Orientation::Horizontal);
        paned.set_vexpand(true);
        paned.set_hexpand(true);
        paned.set_wide_handle(true);
        paned.set_start_child(Some(&canvas_rev));

        let insp_scroll = gtk4::ScrolledWindow::new();
        insp_scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
        insp_scroll.set_min_content_width(280);
        insp_scroll.set_child(Some(&inspector_rev));
        paned.set_end_child(Some(&insp_scroll));
        paned.set_position(560);
        root.append(&paned);
    } else {
        root.append(&canvas_rev);
        root.append(&inspector_rev);
    }

    refresh_header_and_filters(&state);
    refresh_inspector(&state);
    ensure_animation_loop(&state);

    HolotableHandle { root, state }
}

fn refresh_header_and_filters(state_rc: &Rc<RefCell<HolotableState>>) {
    let (nodes_count, total_ms, phase_text, phase_class, domains, active_filter, filter_box) = {
        let st = state_rc.borrow();
        let total_ms: u64 = st.nodes.iter().filter_map(|n| n.duration_ms).sum();
        let active = st.nodes.iter().rfind(|n| is_trace_node_active(&n.status));
        let (pt, pc) = if let Some(act) = active {
            let dom = effective_domain(act).to_ascii_uppercase();
            let text = match act.status.as_str() {
                "awaiting_approval" | "awaiting_password" => "● AWAITING CLEARANCE".to_string(),
                _ => format!("● EXECUTING {dom}"),
            };
            (text, "hypr-holo-phase-live")
        } else if st.live {
            ("● SYNTHESIZING".to_string(), "hypr-holo-phase-live")
        } else {
            ("✓ COMPLETE".to_string(), "hypr-holo-phase-done")
        };

        let mut doms: Vec<String> = Vec::new();
        for n in &st.nodes {
            let d = effective_domain(n).to_ascii_lowercase();
            if !doms.contains(&d) {
                doms.push(d);
            }
        }
        (
            st.nodes.len(),
            total_ms,
            pt,
            pc,
            doms,
            st.domain_filter.clone(),
            st.filter_box.clone(),
        )
    };

    {
        let st = state_rc.borrow();
        let time_str = if total_ms > 0 {
            format!(" · {}", format_duration_compact(total_ms))
        } else {
            String::new()
        };
        st.stats_lbl.set_text(&format!(
            "{nodes_count} STEP{}{time_str}",
            if nodes_count == 1 { "" } else { "S" }
        ));
        st.phase_lbl.set_text(&phase_text);
        st.phase_lbl.remove_css_class("hypr-holo-phase-live");
        st.phase_lbl.remove_css_class("hypr-holo-phase-done");
        st.phase_lbl.add_css_class(phase_class);
    }

    while let Some(child) = filter_box.first_child() {
        filter_box.remove(&child);
    }
    if domains.len() > 1 {
        filter_box.set_visible(true);
        let add_filter_btn = |label: &str, filter_val: Option<&str>| {
            let b = gtk4::ToggleButton::with_label(label);
            b.add_css_class("flat");
            b.add_css_class("hypr-holo-filter");
            let active = active_filter.as_deref() == filter_val;
            b.set_active(active);
            let st_w = Rc::downgrade(state_rc);
            let target_f = filter_val.map(str::to_string);
            b.connect_toggled(move |btn| {
                if !btn.is_active() {
                    return;
                }
                if let Some(st_rc) = st_w.upgrade() {
                    {
                        let mut st = st_rc.borrow_mut();
                        if st.domain_filter == target_f {
                            return;
                        }
                        st.domain_filter = target_f.clone();
                        st.idle_frames = 0;
                    }
                    refresh_header_and_filters(&st_rc);
                    st_rc.borrow().queue_draw();
                }
            });
            filter_box.append(&b);
        };
        add_filter_btn("ALL", None);
        for d in &domains {
            add_filter_btn(&d.to_ascii_uppercase(), Some(d.as_str()));
        }
    } else {
        filter_box.set_visible(false);
    }
}

fn refresh_inspector(state_rc: &Rc<RefCell<HolotableState>>) {
    let (selected, nodes, model, inspector_box, inspector_rev) = {
        let st = state_rc.borrow();
        (
            st.selected,
            st.nodes.clone(),
            st.model.clone(),
            st.inspector_box.clone(),
            st.inspector_rev.clone(),
        )
    };

    while let Some(child) = inspector_box.first_child() {
        inspector_box.remove(&child);
    }

    let Some(target) = selected else {
        return;
    };

    // Navigation header inside inspector
    let nav = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    nav.add_css_class("hypr-holo-insp-nav");

    let prev_btn = gtk4::Button::from_icon_name("hp-chevron-left-symbolic");
    prev_btn.add_css_class("flat");
    prev_btn.add_css_class("hypr-holo-btn");
    prev_btn.set_tooltip_text(Some("Previous telemetry node"));

    let next_btn = gtk4::Button::from_icon_name("hp-chevron-right-symbolic");
    next_btn.add_css_class("flat");
    next_btn.add_css_class("hypr-holo-btn");
    next_btn.set_tooltip_text(Some("Next telemetry node"));

    let total_nodes = nodes.len();
    let pos_text = match target {
        HitTarget::Core => format!("AI CORE · {} STEPS", total_nodes),
        HitTarget::Node(idx) => format!("{:02} / {:02}", idx + 1, total_nodes),
    };
    let pos_lbl = gtk4::Label::new(Some(&pos_text));
    pos_lbl.add_css_class("hypr-holo-pos");
    pos_lbl.set_hexpand(true);
    pos_lbl.set_xalign(0.0);

    let close_btn = gtk4::Button::from_icon_name("hp-close-symbolic");
    close_btn.add_css_class("flat");
    close_btn.add_css_class("hypr-holo-btn");
    close_btn.set_tooltip_text(Some("Close telemetry inspector"));

    {
        let st_w = Rc::downgrade(state_rc);
        prev_btn.connect_clicked(move |_| {
            let Some(st_rc) = st_w.upgrade() else { return };
            {
                let mut st = st_rc.borrow_mut();
                st.selected = match st.selected {
                    Some(HitTarget::Node(0)) => Some(HitTarget::Core),
                    Some(HitTarget::Node(i)) => Some(HitTarget::Node(i - 1)),
                    Some(HitTarget::Core) | None => st.nodes.len().checked_sub(1).map(HitTarget::Node),
                };
            }
            refresh_inspector(&st_rc);
            st_rc.borrow().queue_draw();
        });
    }
    {
        let st_w = Rc::downgrade(state_rc);
        next_btn.connect_clicked(move |_| {
            let Some(st_rc) = st_w.upgrade() else { return };
            {
                let mut st = st_rc.borrow_mut();
                let n = st.nodes.len();
                st.selected = match st.selected {
                    Some(HitTarget::Core) => (n > 0).then_some(HitTarget::Node(0)),
                    Some(HitTarget::Node(i)) if i + 1 < n => Some(HitTarget::Node(i + 1)),
                    _ => Some(HitTarget::Core),
                };
            }
            refresh_inspector(&st_rc);
            st_rc.borrow().queue_draw();
        });
    }
    {
        let rev_w = inspector_rev.downgrade();
        let st_w = Rc::downgrade(state_rc);
        close_btn.connect_clicked(move |_| {
            if let Some(rev) = rev_w.upgrade() {
                rev.set_reveal_child(false);
            }
            if let Some(st_rc) = st_w.upgrade() {
                st_rc.borrow_mut().selected = None;
                st_rc.borrow().queue_draw();
            }
        });
    }

    nav.append(&prev_btn);
    nav.append(&pos_lbl);
    nav.append(&next_btn);

    match target {
        HitTarget::Core => {
            nav.append(&close_btn);
            inspector_box.append(&nav);

            let turns = nodes.iter().map(|n| n.turn.max(1)).max().unwrap_or(0);
            let total_ms: u64 = nodes.iter().filter_map(|n| n.duration_ms).sum();
            let ok_count = nodes.iter().filter(|n| n.status == "ok").count();
            let mut dom_counts: BTreeMap<String, usize> = BTreeMap::new();
            for n in &nodes {
                *dom_counts
                    .entry(effective_domain(n).to_ascii_uppercase())
                    .or_insert(0) += 1;
            }
            let dom_summary: String = if dom_counts.is_empty() {
                "none".into()
            } else {
                dom_counts
                    .into_iter()
                    .map(|(k, v)| format!("{k}:{v}"))
                    .collect::<Vec<_>>()
                    .join(" · ")
            };

            let summary_lbl = gtk4::Label::new(Some(&format!(
                "Model: {}   •   Turns: {}   •   Succeeded: {}/{}\nTotal tool time: {}   •   Domains: {}",
                if model.is_empty() { "active model" } else { &model },
                turns,
                ok_count,
                nodes.len(),
                format_duration_compact(total_ms),
                dom_summary,
            )));
            summary_lbl.add_css_class("hypr-holo-kv");
            summary_lbl.set_xalign(0.0);
            summary_lbl.set_wrap(true);
            summary_lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
            summary_lbl.set_selectable(true);
            inspector_box.append(&summary_lbl);
        }
        HitTarget::Node(idx) => {
            let Some(node) = nodes.get(idx) else {
                return;
            };
            let dom = effective_domain(node).to_ascii_lowercase();

            // Copy Cmd & Copy Out buttons
            let copy_cmd = quick_copy_btn(&node.summary, "Copy Cmd", "Copy command");
            nav.append(&copy_cmd);
            if !node.output_preview.trim().is_empty() {
                let copy_out = quick_copy_btn(&node.output_preview, "Copy Out", "Copy output");
                nav.append(&copy_out);
            }
            nav.append(&close_btn);
            inspector_box.append(&nav);

            // Metadata badges
            let badges = gtk4::FlowBox::new();
            badges.set_selection_mode(gtk4::SelectionMode::None);
            badges.set_column_spacing(6);
            badges.set_row_spacing(4);

            let tool_pill = gtk4::Label::new(Some(&node.tool));
            tool_pill.add_css_class("hypr-holo-badge");
            tool_pill.add_css_class("hypr-holo-badge-tool");
            badges.insert(&tool_pill, -1);

            let dom_pill = gtk4::Label::new(Some(&dom.to_ascii_uppercase()));
            dom_pill.add_css_class("hypr-holo-badge");
            dom_pill.add_css_class(&format!("hypr-holo-badge-{dom}"));
            badges.insert(&dom_pill, -1);

            if !node.risk.trim().is_empty() {
                let risk_lbl = match node.risk.as_str() {
                    "approval" => "APPROVAL",
                    "blocked" => "BLOCKED",
                    _ => "AUTO-ALLOW",
                };
                let risk_pill = gtk4::Label::new(Some(risk_lbl));
                risk_pill.add_css_class("hypr-holo-badge");
                risk_pill.add_css_class(&format!("hypr-holo-risk-{}", node.risk));
                badges.insert(&risk_pill, -1);
            }

            let status_pill =
                gtk4::Label::new(Some(&node.status.replace('_', " ").to_ascii_uppercase()));
            status_pill.add_css_class("hypr-holo-badge");
            status_pill.add_css_class(match node.status.as_str() {
                "ok" => "hypr-trace-ok",
                "blocked" | "rejected" | "timed_out" | "timeout" | "skipped" => "hypr-trace-warn",
                "error" | "failed" | "stopped" | "cancelled" => "hypr-trace-failed",
                _ => "hypr-trace-active",
            });
            badges.insert(&status_pill, -1);

            if let Some(ms) = node.duration_ms {
                let dur_pill = gtk4::Label::new(Some(&format_duration_compact(ms)));
                dur_pill.add_css_class("hypr-holo-badge");
                badges.insert(&dur_pill, -1);
            }

            if !node.target.trim().is_empty() {
                let tgt_pill = gtk4::Label::new(Some(&format!("@ {}", node.target)));
                tgt_pill.add_css_class("hypr-holo-badge");
                tgt_pill.set_ellipsize(gtk4::pango::EllipsizeMode::Middle);
                tgt_pill.set_max_width_chars(32);
                badges.insert(&tgt_pill, -1);
            }

            if node.output_bytes > 0 {
                let size_text = if node.truncated {
                    format!("{} · TRUNCATED", format_bytes_compact(node.output_bytes))
                } else {
                    format_bytes_compact(node.output_bytes)
                };
                let sz_pill = gtk4::Label::new(Some(&size_text));
                sz_pill.add_css_class("hypr-holo-badge");
                badges.insert(&sz_pill, -1);
            }

            inspector_box.append(&badges);

            // Structured engineering sections
            add_kv_section(&inspector_box, "INTENT", &node.purpose, false);
            add_kv_section(
                &inspector_box,
                "INVOCATION",
                &format!("$ {}", node.summary),
                true,
            );
            if !node.args_preview.trim().is_empty() {
                add_kv_section(&inspector_box, "ARGUMENTS", &node.args_preview, true);
            }
            if !node.output_preview.trim().is_empty() {
                let sec_lbl = gtk4::Label::new(Some("OUTPUT TELEMETRY"));
                sec_lbl.add_css_class("hypr-holo-sec-lbl");
                sec_lbl.set_xalign(0.0);
                inspector_box.append(&sec_lbl);

                let scroller = gtk4::ScrolledWindow::new();
                scroller.set_policy(gtk4::PolicyType::Automatic, gtk4::PolicyType::Automatic);
                scroller.set_propagate_natural_width(false);
                scroller.set_min_content_height(72);
                scroller.set_max_content_height(210);
                scroller.add_css_class("hypr-holo-output-wrap");

                let out_lbl = gtk4::Label::new(None);
                out_lbl.add_css_class("hypr-holo-output");
                out_lbl.set_xalign(0.0);
                out_lbl.set_yalign(0.0);
                out_lbl.set_selectable(true);
                let is_diff = node.tool == "diff_files"
                    || (node.output_preview.contains("\n@@ ")
                        && node.output_preview.contains("\n--- "));
                out_lbl.set_wrap(!is_diff);
                if !is_diff {
                    out_lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
                    out_lbl.set_text(&node.output_preview);
                } else {
                    out_lbl.set_markup(&render_diff_pango(&node.output_preview));
                }
                scroller.set_child(Some(&out_lbl));
                inspector_box.append(&scroller);
            }
        }
    }
}

fn add_kv_section(parent: &gtk4::Box, heading: &str, text: &str, mono: bool) {
    let sec_lbl = gtk4::Label::new(Some(heading));
    sec_lbl.add_css_class("hypr-holo-sec-lbl");
    sec_lbl.set_xalign(0.0);
    parent.append(&sec_lbl);

    let val_lbl = gtk4::Label::new(Some(text));
    val_lbl.add_css_class(if mono {
        "hypr-holo-kv-mono"
    } else {
        "hypr-holo-kv"
    });
    val_lbl.set_xalign(0.0);
    val_lbl.set_wrap(true);
    val_lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
    val_lbl.set_selectable(true);
    parent.append(&val_lbl);
}

fn quick_copy_btn(text: &str, label: &str, tooltip: &str) -> gtk4::Button {
    let btn = gtk4::Button::with_label(label);
    btn.add_css_class("flat");
    btn.add_css_class("hypr-holo-btn");
    btn.set_tooltip_text(Some(tooltip));
    let owned = text.to_string();
    let orig = label.to_string();
    btn.connect_clicked(move |b| {
        copy_to_clipboard(&owned);
        b.set_label("Copied ✓");
        let bw = b.downgrade();
        let orig_c = orig.clone();
        glib::timeout_add_local_once(Duration::from_millis(1400), move || {
            if let Some(btn_r) = bw.upgrade() {
                btn_r.set_label(&orig_c);
            }
        });
    });
    btn
}

/// Opens the full-screen-capable Interactive Star Wars Tactical Holotable modal (`960×640`).
pub fn show_tactical_holotable_modal(
    parent: Option<&gtk4::Window>,
    nodes: &[ToolTraceNode],
    model: &str,
    live: bool,
) -> adw::Window {
    let win = adw::Window::new();
    win.set_title(Some("Tactical Holotable — Engineering Telemetry"));
    win.set_default_size(960, 640);
    win.set_modal(true);
    if let Some(p) = parent {
        win.set_transient_for(Some(p));
    }
    win.add_css_class("hyprpilot-window");

    let handle = build_holotable_internal(nodes, Some(model), live, true);

    let header = adw::HeaderBar::new();
    header.add_css_class("claude-header");

    let zoom_out = gtk4::Button::with_label("−");
    zoom_out.add_css_class("flat");
    zoom_out.set_tooltip_text(Some("Zoom out"));

    let zoom_reset = gtk4::Button::with_label("100%");
    zoom_reset.add_css_class("flat");
    zoom_reset.set_tooltip_text(Some("Reset view & pan"));

    let zoom_in = gtk4::Button::with_label("+");
    zoom_in.add_css_class("flat");
    zoom_in.set_tooltip_text(Some("Zoom in"));

    let zoom_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 2);
    zoom_box.append(&zoom_out);
    zoom_box.append(&zoom_reset);
    zoom_box.append(&zoom_in);
    header.pack_end(&zoom_box);

    {
        let st_w = Rc::downgrade(&handle.state);
        let zr_w = zoom_reset.downgrade();
        zoom_out.connect_clicked(move |_| {
            if let Some(st_rc) = st_w.upgrade() {
                let z = {
                    let mut st = st_rc.borrow_mut();
                    st.zoom = (st.zoom / 1.15).clamp(0.55, 2.5);
                    st.zoom
                };
                if let Some(zr) = zr_w.upgrade() {
                    zr.set_label(&format!("{}%", (z * 100.0).round() as i32));
                }
                st_rc.borrow().queue_draw();
            }
        });
    }
    {
        let st_w = Rc::downgrade(&handle.state);
        let zr_w = zoom_reset.downgrade();
        zoom_in.connect_clicked(move |_| {
            if let Some(st_rc) = st_w.upgrade() {
                let z = {
                    let mut st = st_rc.borrow_mut();
                    st.zoom = (st.zoom * 1.15).clamp(0.55, 2.5);
                    st.zoom
                };
                if let Some(zr) = zr_w.upgrade() {
                    zr.set_label(&format!("{}%", (z * 100.0).round() as i32));
                }
                st_rc.borrow().queue_draw();
            }
        });
    }
    {
        let st_w = Rc::downgrade(&handle.state);
        zoom_reset.connect_clicked(move |b| {
            if let Some(st_rc) = st_w.upgrade() {
                {
                    let mut st = st_rc.borrow_mut();
                    st.zoom = 1.0;
                    st.pan = (0.0, 0.0);
                }
                b.set_label("100%");
                st_rc.borrow().queue_draw();
            }
        });
    }

    let tv = adw::ToolbarView::new();
    tv.add_top_bar(&header);
    tv.set_content(Some(&handle.root));
    win.set_content(Some(&tv));

    let kc = gtk4::EventControllerKey::new();
    let win_w = win.downgrade();
    kc.connect_key_pressed(move |_, key, _, _| {
        if key == gtk4::gdk::Key::Escape {
            if let Some(w) = win_w.upgrade() {
                w.close();
            }
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    win.add_controller(kc);
    win.present();
    win
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_node(step: usize, turn: usize, tool: &str, domain: &str) -> ToolTraceNode {
        ToolTraceNode {
            step,
            tool: tool.into(),
            summary: format!("run {tool}"),
            purpose: format!("Inspect {tool}"),
            status: "ok".into(),
            turn,
            domain: domain.into(),
            ..Default::default()
        }
    }

    #[test]
    fn layout_positions_turns_without_overlaps_and_hit_tests() {
        let nodes = vec![
            sample_node(1, 1, "run_shell", "sys"),
            sample_node(2, 1, "web_search", "web"),
            sample_node(3, 2, "ssh_run", "ssh"),
            sample_node(4, 3, "diff_files", "diff"),
        ];
        let layout = compute_holotable_layout(&nodes, 760.0, 220.0, None);
        assert_eq!(layout.nodes.len(), 4);
        assert_eq!(
            hit_test_layout(&layout, layout.core_pos.0, layout.core_pos.1),
            Some(HitTarget::Core)
        );
        for g in &layout.nodes {
            assert_eq!(
                hit_test_layout(&layout, g.cx, g.cy),
                Some(HitTarget::Node(g.index))
            );
        }
        assert!(layout.nodes[0].cx < layout.nodes[2].cx);
        assert!(layout.nodes[2].cx < layout.nodes[3].cx);
        assert!((layout.nodes[0].cy - layout.nodes[1].cy).abs() > 20.0);

        let ssh_only = compute_holotable_layout(&nodes, 760.0, 220.0, Some("ssh"));
        assert_eq!(ssh_only.nodes.len(), 1);
        assert_eq!(ssh_only.nodes[0].index, 2);
    }

    #[test]
    fn layout_wraps_long_chains_cleanly_and_formats_units() {
        let nodes: Vec<_> = (1..=8)
            .map(|i| sample_node(i, i, "run_shell", "sys"))
            .collect();
        let layout = compute_holotable_layout(&nodes, 500.0, 220.0, None);
        assert_eq!(layout.nodes.len(), 8);
        // Column 6 wraps to a lower band on <640px canvas
        assert!(layout.nodes[5].cy > layout.nodes[0].cy);

        assert_eq!(format_duration_compact(42), "42ms");
        assert_eq!(format_duration_compact(1_460), "1.5s");
        assert_eq!(format_duration_compact(72_000), "1m 12s");
        assert_eq!(format_bytes_compact(512), "512 B");
        assert_eq!(format_bytes_compact(2048), "2.0 KB");
    }
}
