use gtk4::prelude::*;
use libadwaita as adw;
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::copy_to_clipboard;
use super::markdown_gtk::render_markdown_widgets;
use crate::preview::{
    PreviewKind, detect_preview_kind, expand_user_path, extract_pdf_text, inspect_pdf,
    render_pdf_page_png, wrap_svg_as_html,
};
use crate::storage::config::state_dir;

const MAX_PREVIEW_TEXT_BYTES: usize = 2 * 1024 * 1024;

fn read_preview_text_bounded(path: &Path) -> std::io::Result<(String, bool, u64)> {
    use std::io::Read;
    let file = fs::File::open(path)?;
    let total = file.metadata().map(|m| m.len()).unwrap_or(0);
    let mut buf = Vec::with_capacity(MAX_PREVIEW_TEXT_BYTES.min(total as usize).saturating_add(1));
    file.take((MAX_PREVIEW_TEXT_BYTES + 1) as u64)
        .read_to_end(&mut buf)?;
    let truncated = buf.len() > MAX_PREVIEW_TEXT_BYTES;
    if truncated {
        buf.truncate(MAX_PREVIEW_TEXT_BYTES);
    }
    let text = String::from_utf8(buf)
        .unwrap_or_else(|e| String::from_utf8_lossy(&e.into_bytes()).into_owned());
    Ok((text, truncated, total))
}

#[derive(Clone)]
pub struct PreviewPane {
    pub root: gtk4::Box,
    state: Rc<RefCell<PreviewState>>,
}

struct PreviewState {
    open_btn: gtk4::Button,
    path_entry: gtk4::Entry,
    open_ext_btn: gtk4::Button,
    mode_badge: gtk4::Label,
    stack: gtk4::Stack,
    pdf_bar: gtk4::Box,
    pdf_prev_btn: gtk4::Button,
    pdf_page_lbl: gtk4::Label,
    pdf_next_btn: gtk4::Button,
    pdf_text_btn: gtk4::ToggleButton,
    img_bar: gtk4::Box,
    img_zoom_lbl: gtk4::Label,
    img_zoom_pct: Option<i32>,
    picture: gtk4::Picture,
    md_box: gtk4::Box,
    text_view: gtk4::TextView,
    status_lbl: gtk4::Label,
    current_file: Option<PathBuf>,
    #[cfg(any(feature = "web-portal", target_os = "windows"))]
    web_container: gtk4::Box,
    #[cfg(feature = "web-portal")]
    webview: Option<webkit6::WebView>,
    #[cfg(all(target_os = "windows", not(feature = "web-portal")))]
    win_webview: Option<crate::ui::win_webview::WinWebViewHost>,
    current_pdf: Option<PathBuf>,
    pdf_page: u32,
    pdf_total: u32,
    pdf_dpi: u32,
    render_gen: u64,
    copy_text_btn: gtk4::Button,
    on_close: Option<Box<dyn Fn()>>,
}

fn set_mode_badge(badge: &gtk4::Label, text: &str, state_cls: &str) {
    badge.set_text(text);
    badge.remove_css_class("hypr-preview-badge-idle");
    badge.remove_css_class("hypr-preview-badge-ok");
    badge.remove_css_class("hypr-preview-badge-error");
    badge.add_css_class(state_cls);
}

impl PreviewPane {
    pub fn new(parent_window: Option<gtk4::Window>) -> Self {
        let root = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        root.set_vexpand(true);
        root.set_hexpand(true);
        root.set_overflow(gtk4::Overflow::Hidden);

        // Top bar
        let top_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        top_bar.add_css_class("portal-tab-bar");

        let open_btn = gtk4::Button::with_label("Open");
        open_btn.add_css_class("claude-new-chat-btn");
        open_btn.set_tooltip_text(Some(
            "Open HTML, PDF, SVG, Markdown, Image, or Code file (Ctrl+O)",
        ));

        let path_entry = gtk4::Entry::new();
        path_entry.add_css_class("claude-sidebar-search");
        path_entry.set_placeholder_text(Some("Path to .html, .pdf, .svg, .md, image..."));
        path_entry.set_hexpand(true);

        let mode_badge = gtk4::Label::new(Some("Idle"));
        mode_badge.add_css_class("hypr-preview-badge");
        mode_badge.add_css_class("hypr-preview-badge-idle");
        mode_badge.set_valign(gtk4::Align::Center);

        let go_btn = gtk4::Button::from_icon_name("hp-chevron-right-symbolic");
        go_btn.add_css_class("flat");
        go_btn.add_css_class("hypr-header-action");
        go_btn.set_tooltip_text(Some("Load path"));

        let open_ext_btn = gtk4::Button::from_icon_name("hp-external-link-symbolic");
        open_ext_btn.add_css_class("flat");
        open_ext_btn.add_css_class("hypr-header-action");
        open_ext_btn.set_tooltip_text(Some("Open Externally"));
        open_ext_btn.set_visible(false);

        let close_btn = gtk4::Button::from_icon_name("hp-close-symbolic");
        close_btn.add_css_class("flat");
        close_btn.add_css_class("hypr-header-action");
        close_btn.add_css_class("hypr-header-close");
        close_btn.set_tooltip_text(Some("Close viewer (Esc)"));

        top_bar.append(&open_btn);
        top_bar.append(&path_entry);
        top_bar.append(&mode_badge);
        top_bar.append(&go_btn);
        top_bar.append(&open_ext_btn);
        top_bar.append(&close_btn);

        // PDF Controls Bar (hidden unless viewing PDF)
        let pdf_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        pdf_bar.add_css_class("hypr-preview-subbar");
        pdf_bar.set_visible(false);

        let pdf_prev_btn = gtk4::Button::from_icon_name("hp-chevron-left-symbolic");
        pdf_prev_btn.add_css_class("flat");
        pdf_prev_btn.add_css_class("hypr-action-pill");
        pdf_prev_btn.set_tooltip_text(Some("Previous PDF page"));
        let pdf_page_lbl = gtk4::Label::new(Some("Page 1 / 1"));
        pdf_page_lbl.add_css_class("model-badge");
        let pdf_next_btn = gtk4::Button::from_icon_name("hp-chevron-right-symbolic");
        pdf_next_btn.add_css_class("flat");
        pdf_next_btn.add_css_class("hypr-action-pill");
        pdf_next_btn.set_tooltip_text(Some("Next PDF page"));
        let pdf_zoom_out = gtk4::Button::with_label("−");
        pdf_zoom_out.add_css_class("flat");
        pdf_zoom_out.add_css_class("hypr-action-pill");
        pdf_zoom_out.set_tooltip_text(Some("Zoom out PDF"));
        let pdf_zoom_in = gtk4::Button::with_label("+");
        pdf_zoom_in.add_css_class("flat");
        pdf_zoom_in.add_css_class("hypr-action-pill");
        pdf_zoom_in.set_tooltip_text(Some("Zoom in PDF"));
        let pdf_text_btn = gtk4::ToggleButton::with_label("Extract Text");
        pdf_text_btn.add_css_class("claude-pill-toggle");
        pdf_text_btn.set_tooltip_text(Some("Extract plain text from PDF"));

        let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
        spacer.set_hexpand(true);

        pdf_bar.append(&pdf_prev_btn);
        pdf_bar.append(&pdf_page_lbl);
        pdf_bar.append(&pdf_next_btn);
        pdf_bar.append(&spacer);
        pdf_bar.append(&pdf_zoom_out);
        pdf_bar.append(&pdf_zoom_in);
        pdf_bar.append(&pdf_text_btn);

        // Image Zoom Controls Bar (hidden unless viewing Image)
        let img_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        img_bar.add_css_class("hypr-preview-subbar");
        img_bar.set_visible(false);
        let img_zoom_out = gtk4::Button::with_label("−");
        img_zoom_out.add_css_class("flat");
        img_zoom_out.add_css_class("hypr-action-pill");
        img_zoom_out.set_tooltip_text(Some("Zoom out image"));
        let img_zoom_lbl = gtk4::Label::new(Some("Fit"));
        img_zoom_lbl.add_css_class("model-badge");
        let img_zoom_in = gtk4::Button::with_label("+");
        img_zoom_in.add_css_class("flat");
        img_zoom_in.add_css_class("hypr-action-pill");
        img_zoom_in.set_tooltip_text(Some("Zoom in image"));
        let img_zoom_100 = gtk4::Button::with_label("100%");
        img_zoom_100.add_css_class("flat");
        img_zoom_100.add_css_class("hypr-action-pill");
        let img_zoom_fit = gtk4::Button::with_label("Fit");
        img_zoom_fit.add_css_class("flat");
        img_zoom_fit.add_css_class("hypr-action-pill");
        img_bar.append(&img_zoom_out);
        img_bar.append(&img_zoom_lbl);
        img_bar.append(&img_zoom_in);
        img_bar.append(&img_zoom_100);
        img_bar.append(&img_zoom_fit);

        // Content Stack
        let stack = gtk4::Stack::new();
        stack.set_vexpand(true);
        stack.set_hexpand(true);

        // 1. Empty view
        let empty_box = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
        empty_box.set_valign(gtk4::Align::Center);
        empty_box.set_halign(gtk4::Align::Center);
        empty_box.set_margin_start(24);
        empty_box.set_margin_end(24);
        let e_spark = gtk4::Label::new(Some("✦"));
        e_spark.add_css_class("hypr-welcome-spark");
        let e_title = gtk4::Label::new(Some("Preview Engine"));
        e_title.add_css_class("hypr-welcome-title");
        let e_sub = gtk4::Label::new(Some(
            "Render HTML, SVG, PDFs, Markdown, Images, and source files.\nOr click Expand on any artifact inside Native Chat.",
        ));
        e_sub.add_css_class("hypr-welcome-sub");
        e_sub.set_justify(gtk4::Justification::Center);
        e_sub.set_wrap(true);
        let fmt_row = gtk4::FlowBox::new();
        fmt_row.set_selection_mode(gtk4::SelectionMode::None);
        fmt_row.set_max_children_per_line(6);
        fmt_row.set_min_children_per_line(2);
        fmt_row.set_row_spacing(6);
        fmt_row.set_column_spacing(6);
        fmt_row.set_halign(gtk4::Align::Center);
        fmt_row.set_margin_top(4);
        for fmt in ["HTML", "SVG", "PDF", "Markdown", "Images", "Code"] {
            let chip = gtk4::Label::new(Some(fmt));
            chip.add_css_class("hypr-preview-format-pill");
            fmt_row.insert(&chip, -1);
        }
        let empty_open_btn = gtk4::Button::with_label("Open File…");
        empty_open_btn.add_css_class("hypr-secondary-btn");
        empty_open_btn.set_halign(gtk4::Align::Center);
        empty_open_btn.set_margin_top(6);
        {
            let ob = open_btn.clone();
            empty_open_btn.connect_clicked(move |_| {
                ob.emit_by_name::<()>("clicked", &[]);
            });
        }
        empty_box.append(&e_spark);
        empty_box.append(&e_title);
        empty_box.append(&e_sub);
        empty_box.append(&fmt_row);
        empty_box.append(&empty_open_btn);
        stack.add_named(&empty_box, Some("empty"));

        // 2. Picture view (Images & PDF pages)
        let picture = gtk4::Picture::new();
        picture.set_content_fit(gtk4::ContentFit::Contain);
        picture.set_can_shrink(true);
        picture.set_hexpand(true);
        picture.set_vexpand(true);

        let pic_scroll = gtk4::ScrolledWindow::new();
        pic_scroll.set_vexpand(true);
        pic_scroll.set_hexpand(true);
        pic_scroll.set_child(Some(&picture));
        stack.add_named(&pic_scroll, Some("picture"));

        // 3. Markdown view
        let md_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        md_box.set_margin_top(16);
        md_box.set_margin_bottom(24);
        md_box.set_margin_start(20);
        md_box.set_margin_end(20);
        let md_clamp = adw::Clamp::new();
        md_clamp.set_maximum_size(780);
        md_clamp.set_child(Some(&md_box));
        let md_scroll = gtk4::ScrolledWindow::new();
        md_scroll.set_vexpand(true);
        md_scroll.set_hexpand(true);
        md_scroll.set_child(Some(&md_clamp));
        stack.add_named(&md_scroll, Some("markdown"));

        // 4. Text / Code view
        let text_outer = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        let text_toolbar = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        text_toolbar.add_css_class("hypr-preview-subbar");
        let text_lbl = gtk4::Label::new(Some("Source / Plain Text"));
        text_lbl.add_css_class("code-card-lang");
        let text_spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
        text_spacer.set_hexpand(true);
        let copy_text_btn = gtk4::Button::with_label("Copy All");
        copy_text_btn.add_css_class("flat");
        copy_text_btn.add_css_class("code-copy-btn");
        copy_text_btn.set_tooltip_text(Some("Copy all text to clipboard"));
        text_toolbar.append(&text_lbl);
        text_toolbar.append(&text_spacer);
        text_toolbar.append(&copy_text_btn);

        let text_view = gtk4::TextView::new();
        text_view.set_editable(false);
        text_view.set_monospace(true);
        text_view.set_wrap_mode(gtk4::WrapMode::WordChar);
        text_view.add_css_class("code-card-text");
        text_view.set_margin_top(10);
        text_view.set_margin_bottom(14);
        text_view.set_margin_start(14);
        text_view.set_margin_end(14);
        let text_scroll = gtk4::ScrolledWindow::new();
        text_scroll.set_vexpand(true);
        text_scroll.set_hexpand(true);
        text_scroll.set_child(Some(&text_view));
        text_outer.append(&text_toolbar);
        text_outer.append(&text_scroll);
        stack.add_named(&text_outer, Some("text"));

        // 5. Web view (HTML / SVG)
        #[cfg(any(feature = "web-portal", target_os = "windows"))]
        let web_container = {
            let b = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
            b.set_vexpand(true);
            b.set_hexpand(true);
            stack.add_named(&b, Some("web"));
            b
        };
        #[cfg(not(any(feature = "web-portal", target_os = "windows")))]
        {
            let lbl = gtk4::Label::new(Some("WebKitGTK is required for live HTML rendering."));
            stack.add_named(&lbl, Some("web"));
        }

        stack.set_visible_child_name("empty");

        let status_lbl = gtk4::Label::new(None);
        status_lbl.add_css_class("hypr-preview-error");
        status_lbl.set_halign(gtk4::Align::Fill);
        status_lbl.set_xalign(0.0);
        status_lbl.set_wrap(true);
        status_lbl.set_visible(false);

        root.append(&top_bar);
        root.append(&pdf_bar);
        root.append(&img_bar);
        root.append(&stack);
        root.append(&status_lbl);

        let state = Rc::new(RefCell::new(PreviewState {
            open_btn: open_btn.clone(),
            path_entry: path_entry.clone(),
            open_ext_btn: open_ext_btn.clone(),
            mode_badge,
            stack,
            pdf_bar,
            pdf_prev_btn: pdf_prev_btn.clone(),
            pdf_page_lbl,
            pdf_next_btn: pdf_next_btn.clone(),
            pdf_text_btn: pdf_text_btn.clone(),
            img_bar,
            img_zoom_lbl,
            img_zoom_pct: None,
            picture,
            md_box,
            text_view: text_view.clone(),
            status_lbl,
            current_file: None,
            #[cfg(any(feature = "web-portal", target_os = "windows"))]
            web_container,
            #[cfg(feature = "web-portal")]
            webview: None,
            #[cfg(all(target_os = "windows", not(feature = "web-portal")))]
            win_webview: None,
            current_pdf: None,
            pdf_page: 1,
            pdf_total: 1,
            pdf_dpi: 150,
            render_gen: 0,
            copy_text_btn: copy_text_btn.clone(),
            on_close: None,
        }));

        let pane = Self { root, state };
        {
            let pane_ext = pane.clone();
            open_ext_btn.connect_clicked(move |_| {
                if let Some(p) = pane_ext.state.borrow().current_file.clone() {
                    let uri = gtk4::gio::File::for_path(&p).uri().to_string();
                    crate::ui::open_uri_external(&uri);
                }
            });
        }
        {
            let p1 = pane.clone();
            img_zoom_out.connect_clicked(move |_| p1.adjust_image_zoom(-25));
            let p2 = pane.clone();
            img_zoom_in.connect_clicked(move |_| p2.adjust_image_zoom(25));
            let p3 = pane.clone();
            img_zoom_100.connect_clicked(move |_| p3.set_image_zoom(Some(100)));
            let p4 = pane.clone();
            img_zoom_fit.connect_clicked(move |_| p4.set_image_zoom(None));
        }
        pane.wire_signals(
            parent_window,
            open_btn,
            path_entry,
            go_btn,
            close_btn,
            pdf_prev_btn,
            pdf_next_btn,
            pdf_zoom_out,
            pdf_zoom_in,
            pdf_text_btn,
            copy_text_btn,
        );
        pane
    }

    pub fn set_on_close(&self, cb: impl Fn() + 'static) {
        self.state.borrow_mut().on_close = Some(Box::new(cb));
    }

    /// Opens the native file chooser dialog for loading a local file into the preview sheet.
    pub fn prompt_open_file(&self) {
        let btn = self.state.borrow().open_btn.clone();
        btn.activate();
    }

    #[allow(clippy::too_many_arguments)]
    fn wire_signals(
        &self,
        parent_window: Option<gtk4::Window>,
        open_btn: gtk4::Button,
        path_entry: gtk4::Entry,
        go_btn: gtk4::Button,
        close_btn: gtk4::Button,
        pdf_prev_btn: gtk4::Button,
        pdf_next_btn: gtk4::Button,
        pdf_zoom_out: gtk4::Button,
        pdf_zoom_in: gtk4::Button,
        pdf_text_btn: gtk4::ToggleButton,
        copy_text_btn: gtk4::Button,
    ) {
        {
            let st = self.state.clone();
            close_btn.connect_clicked(move |_| {
                if let Some(cb) = st.borrow().on_close.as_ref() {
                    cb();
                }
            });
        }
        {
            let pane = self.clone();
            open_btn.connect_clicked(move |_| {
                let dialog = gtk4::FileDialog::new();
                dialog.set_title("Open File to Preview");
                let pane2 = pane.clone();
                dialog.open(parent_window.as_ref(), gtk4::gio::Cancellable::NONE, move |res| {
                    if let Ok(file) = res {
                        if let Some(p) = file.path() {
                            pane2.open_file(&p);
                        }
                    }
                });
            });
        }

        {
            let pane = self.clone();
            let entry = path_entry.clone();
            go_btn.connect_clicked(move |_| {
                let raw = entry.text().to_string();
                if !raw.trim().is_empty() {
                    pane.open_file(&expand_user_path(&raw));
                }
            });
        }
        {
            let pane = self.clone();
            path_entry.connect_activate(move |e| {
                let raw = e.text().to_string();
                if !raw.trim().is_empty() {
                    pane.open_file(&expand_user_path(&raw));
                }
            });
        }

        {
            let pane = self.clone();
            pdf_prev_btn.connect_clicked(move |_| pane.step_pdf_page(-1));
        }
        {
            let pane = self.clone();
            pdf_next_btn.connect_clicked(move |_| pane.step_pdf_page(1));
        }
        {
            let pane = self.clone();
            pdf_zoom_out.connect_clicked(move |_| pane.adjust_pdf_dpi(-30));
        }
        {
            let pane = self.clone();
            pdf_zoom_in.connect_clicked(move |_| pane.adjust_pdf_dpi(30));
        }
        {
            let pane = self.clone();
            pdf_text_btn.connect_toggled(move |_| pane.refresh_current_pdf());
        }

        {
            let st = self.state.clone();
            copy_text_btn.connect_clicked(move |btn| {
                let tv = st.borrow().text_view.clone();
                let buf = tv.buffer();
                let txt = buf.text(&buf.start_iter(), &buf.end_iter(), false);
                copy_to_clipboard(&txt);
                btn.set_label("Copied ✓");
                let btn_reset = btn.clone();
                gtk4::glib::timeout_add_local_once(std::time::Duration::from_millis(1400), move || {
                    btn_reset.set_label("Copy All");
                });
            });
        }
    }

    fn next_gen(&self) -> u64 {
        let mut st = self.state.borrow_mut();
        st.render_gen = st.render_gen.wrapping_add(1);
        st.copy_text_btn.set_label("Copy All");
        st.render_gen
    }

    pub fn open_file(&self, path: &Path) {
        let cur_gen = self.next_gen();
        {
            let mut st = self.state.borrow_mut();
            st.path_entry.set_text(&path.display().to_string());
            st.current_file = Some(path.to_path_buf());
            st.open_ext_btn.set_visible(path.exists());
            st.status_lbl.set_visible(false);
        }

        if !path.exists() {
            let mut st = self.state.borrow_mut();
            set_mode_badge(&st.mode_badge, "Error", "hypr-preview-badge-error");
            st.pdf_bar.set_visible(false);
            st.img_bar.set_visible(false);
            st.current_pdf = None;
            st.stack.set_visible_child_name("empty");
            drop(st);
            self.show_error(&format!("File not found: {}", path.display()));
            return;
        }

        let kind = detect_preview_kind(path);
        let badge_label = match kind {
            PreviewKind::Html => "HTML",
            PreviewKind::Svg => "SVG",
            PreviewKind::Pdf => "PDF",
            PreviewKind::Markdown => "Markdown",
            PreviewKind::Image => "Image",
            PreviewKind::CodeOrText => "Code",
        };
        {
            let mut st = self.state.borrow_mut();
            set_mode_badge(&st.mode_badge, badge_label, "hypr-preview-badge-ok");
            st.pdf_bar.set_visible(kind == PreviewKind::Pdf);
            st.img_bar.set_visible(kind == PreviewKind::Image);
            if kind != PreviewKind::Pdf {
                st.current_pdf = None;
            }
        }

        match kind {
            PreviewKind::Html => {
                let abs = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
                #[cfg(target_os = "windows")]
                let abs = {
                    let s = abs.to_string_lossy();
                    if let Some(stripped) = s.strip_prefix(r"\\?\") {
                        PathBuf::from(stripped)
                    } else {
                        abs
                    }
                };
                let uri = gtk4::gio::File::for_path(&abs).uri().to_string();
                self.load_web_uri(&uri);
            }
            PreviewKind::Image => {
                {
                    let st = self.state.borrow();
                    st.picture.set_filename(Some(path));
                    st.stack.set_visible_child_name("picture");
                }
                self.set_image_zoom(None);
            }
            PreviewKind::Svg | PreviewKind::Markdown | PreviewKind::CodeOrText => {
                let path_owned = path.to_path_buf();
                let pane = self.clone();
                let (tx, rx) = tokio::sync::oneshot::channel();
                std::thread::spawn(move || {
                    let _ = tx.send(read_preview_text_bounded(&path_owned));
                });
                self.show_info(&format!("Loading {}...", path.display()));
                gtk4::glib::MainContext::default().spawn_local(async move {
                    let Ok(res) = rx.await else { return };
                    if pane.state.borrow().render_gen != cur_gen {
                        return;
                    }
                    pane.state.borrow().status_lbl.set_visible(false);
                    match (kind, res) {
                        (PreviewKind::Svg, Ok((svg, _, _))) => {
                            pane.load_web_html(&wrap_svg_as_html(&svg))
                        }
                        (PreviewKind::Markdown, Ok((md, truncated, total))) => {
                            pane.render_markdown(&md);
                            if truncated {
                                pane.show_info(&format!(
                                    "Showing first 2 MiB of {:.1} MiB — use Open Externally for full file.",
                                    total as f64 / (1024.0 * 1024.0)
                                ));
                            }
                        }
                        (PreviewKind::CodeOrText, Ok((txt, truncated, total))) => {
                            pane.render_plain_text(&txt);
                            if truncated {
                                pane.show_info(&format!(
                                    "Showing first 2 MiB of {:.1} MiB — use Open Externally for full file.",
                                    total as f64 / (1024.0 * 1024.0)
                                ));
                            }
                        }
                        (_, Err(e)) => {
                            pane.state.borrow().stack.set_visible_child_name("empty");
                            pane.show_error(&format!("Cannot preview file: {e}"));
                        }
                        _ => {}
                    }
                });
            }
            PreviewKind::Pdf => {
                let path_owned = path.to_path_buf();
                let path_thread = path_owned.clone();
                let pane = self.clone();
                let (tx, rx) = tokio::sync::oneshot::channel();
                std::thread::spawn(move || {
                    let _ = tx.send(inspect_pdf(&path_thread));
                });
                self.show_info("Inspecting PDF...");
                gtk4::glib::MainContext::default().spawn_local(async move {
                    let Ok(res) = rx.await else { return };
                    if pane.state.borrow().render_gen != cur_gen {
                        return;
                    }
                    match res {
                        Ok(info) => {
                            {
                                let mut st = pane.state.borrow_mut();
                                st.current_pdf = Some(path_owned);
                                st.pdf_page = 1;
                                st.pdf_total = info.pages;
                                st.pdf_text_btn.set_active(false);
                            }
                            pane.refresh_current_pdf();
                        }
                        Err(e) => {
                            let mut st = pane.state.borrow_mut();
                            st.pdf_bar.set_visible(false);
                            st.current_pdf = None;
                            st.stack.set_visible_child_name("empty");
                            drop(st);
                            pane.show_error(&format!("PDF error: {e:#}"));
                        }
                    }
                });
            }
        }
    }

    pub fn preview_inline(&self, kind: PreviewKind, title: &str, content: &str) {
        let _ = self.next_gen();
        let badge_label = match kind {
            PreviewKind::Html => "HTML",
            PreviewKind::Svg => "SVG",
            PreviewKind::Pdf => "PDF",
            PreviewKind::Markdown => "Markdown",
            PreviewKind::Image => "Image",
            PreviewKind::CodeOrText => "Code",
        };
        {
            let mut st = self.state.borrow_mut();
            st.path_entry.set_text(title);
            set_mode_badge(&st.mode_badge, badge_label, "hypr-preview-badge-ok");
            st.pdf_bar.set_visible(false);
            st.img_bar.set_visible(false);
            st.open_ext_btn.set_visible(false);
            st.current_file = None;
            st.current_pdf = None;
            st.status_lbl.set_visible(false);
        }
        match kind {
            PreviewKind::Html => self.load_web_html(content),
            PreviewKind::Svg => self.load_web_html(&wrap_svg_as_html(content)),
            PreviewKind::Markdown => self.render_markdown(content),
            _ => self.render_plain_text(content),
        }
    }

    fn step_pdf_page(&self, delta: i32) {
        {
            let mut st = self.state.borrow_mut();
            let next = (st.pdf_page as i32 + delta).clamp(1, st.pdf_total as i32) as u32;
            if next == st.pdf_page {
                return;
            }
            st.pdf_page = next;
        }
        self.refresh_current_pdf();
    }

    fn adjust_pdf_dpi(&self, delta: i32) {
        {
            let mut st = self.state.borrow_mut();
            st.pdf_dpi = (st.pdf_dpi as i32 + delta).clamp(90, 300) as u32;
        }
        self.refresh_current_pdf();
    }

    fn adjust_image_zoom(&self, delta: i32) {
        let cur = self.state.borrow().img_zoom_pct.unwrap_or(100);
        let next = (cur + delta).clamp(25, 400);
        self.set_image_zoom(Some(next));
    }

    fn set_image_zoom(&self, zoom: Option<i32>) {
        let mut st = self.state.borrow_mut();
        st.img_zoom_pct = zoom;
        match zoom {
            None => {
                st.img_zoom_lbl.set_text("Fit");
                st.picture.set_content_fit(gtk4::ContentFit::Contain);
                st.picture.set_can_shrink(true);
                st.picture.set_size_request(-1, -1);
            }
            Some(pct) => {
                st.img_zoom_lbl.set_text(&format!("{pct}%"));
                let (iw, ih) = st
                    .picture
                    .paintable()
                    .map(|p| (p.intrinsic_width(), p.intrinsic_height()))
                    .filter(|&(w, h)| w > 0 && h > 0)
                    .unwrap_or((800, 600));
                st.picture.set_content_fit(gtk4::ContentFit::Fill);
                st.picture.set_can_shrink(false);
                st.picture
                    .set_size_request((iw * pct / 100).max(40), (ih * pct / 100).max(40));
            }
        }
    }

    fn refresh_current_pdf(&self) {
        let cur_gen = self.next_gen();
        let (pdf_opt, page, total, dpi, text_mode) = {
            let st = self.state.borrow();
            st.pdf_page_lbl
                .set_text(&format!("Page {} / {}", st.pdf_page, st.pdf_total));
            st.pdf_prev_btn.set_sensitive(st.pdf_page > 1);
            st.pdf_next_btn.set_sensitive(st.pdf_page < st.pdf_total);
            (
                st.current_pdf.clone(),
                st.pdf_page,
                st.pdf_total,
                st.pdf_dpi,
                st.pdf_text_btn.is_active(),
            )
        };
        let Some(pdf_path) = pdf_opt else { return };

        if text_mode {
            let pane = self.clone();
            let (tx, rx) = tokio::sync::oneshot::channel();
            std::thread::spawn(move || {
                let _ = tx.send(extract_pdf_text(&pdf_path, Some(page)));
            });
            self.show_info(&format!("Extracting text from page {page}/{total}..."));
            gtk4::glib::MainContext::default().spawn_local(async move {
                let Ok(res) = rx.await else { return };
                if pane.state.borrow().render_gen != cur_gen {
                    return;
                }
                match res {
                    Ok(txt) => {
                        pane.state.borrow().status_lbl.set_visible(false);
                        pane.render_plain_text(&txt);
                    }
                    Err(e) => pane.show_error(&format!("PDF text error: {e:#}")),
                }
            });
            return;
        }

        let cache_dir = state_dir().join("pdf-preview");
        let pane = self.clone();
        let (tx, rx) = tokio::sync::oneshot::channel();
        std::thread::spawn(move || {
            let _ = tx.send(render_pdf_page_png(&pdf_path, page, dpi, &cache_dir));
        });
        self.show_info(&format!("Rendering page {page}/{total} at {dpi} DPI..."));
        gtk4::glib::MainContext::default().spawn_local(async move {
            let Ok(res) = rx.await else { return };
            if pane.state.borrow().render_gen != cur_gen {
                return;
            }
            match res {
                Ok(png_path) => {
                    {
                        let st = pane.state.borrow();
                        st.picture.set_filename(Some(&png_path));
                        st.stack.set_visible_child_name("picture");
                        st.status_lbl.set_visible(false);
                    }
                }
                Err(e) => pane.show_error(&format!("PDF render error: {e:#}")),
            }
        });
    }

    fn render_markdown(&self, md: &str) {
        let (md_box, stack) = {
            let st = self.state.borrow();
            (st.md_box.clone(), st.stack.clone())
        };
        while let Some(child) = md_box.first_child() {
            md_box.remove(&child);
        }
        render_markdown_widgets(&md_box, md);
        stack.set_visible_child_name("markdown");
    }

    fn render_plain_text(&self, txt: &str) {
        let st = self.state.borrow();
        st.text_view.buffer().set_text(txt);
        st.stack.set_visible_child_name("text");
    }

    fn show_info(&self, msg: &str) {
        let st = self.state.borrow();
        st.status_lbl.remove_css_class("hypr-preview-error");
        st.status_lbl.add_css_class("hypr-preview-info");
        st.status_lbl.set_text(msg);
        st.status_lbl.set_visible(true);
    }

    fn show_error(&self, msg: &str) {
        let st = self.state.borrow();
        st.status_lbl.remove_css_class("hypr-preview-info");
        st.status_lbl.add_css_class("hypr-preview-error");
        st.status_lbl.set_text(msg);
        st.status_lbl.set_visible(true);
    }

    #[cfg(feature = "web-portal")]
    fn ensure_webview(&self) -> webkit6::WebView {
        use webkit6::prelude::*;
        let existing = self.state.borrow().webview.clone();
        if let Some(wv) = existing {
            return wv;
        }
        // Previewed pages are often model-generated: same sandbox as inline artifacts.
        let wv = crate::ui::markdown_gtk::sandboxed_preview_webview();
        wv.set_vexpand(true);
        wv.set_hexpand(true);
        let mut st = self.state.borrow_mut();
        st.web_container.append(&wv);
        st.webview = Some(wv.clone());
        wv
    }

    #[cfg(all(target_os = "windows", not(feature = "web-portal")))]
    fn ensure_win_webview(&self) -> crate::ui::win_webview::WinWebViewHost {
        let existing = self.state.borrow().win_webview.clone();
        if let Some(host) = existing {
            return host;
        }
        let host = crate::ui::win_webview::WinWebViewHost::new(None, true);
        let mut st = self.state.borrow_mut();
        st.web_container.append(&host.widget);
        st.win_webview = Some(host.clone());
        host
    }

    fn load_web_uri(&self, uri: &str) {
        #[cfg(feature = "web-portal")]
        {
            use webkit6::prelude::*;
            let wv = self.ensure_webview();
            wv.load_uri(uri);
            self.state.borrow().stack.set_visible_child_name("web");
        }
        #[cfg(all(target_os = "windows", not(feature = "web-portal")))]
        {
            let host = self.ensure_win_webview();
            host.load_url(uri);
            self.state.borrow().stack.set_visible_child_name("web");
            if let Some(err) = host.init_error() {
                self.show_error(&err);
            }
        }
        #[cfg(not(any(feature = "web-portal", target_os = "windows")))]
        {
            self.show_error(&format!("Embedded webview unavailable; opening {uri} in browser"));
            crate::ui::open_uri_external(uri);
        }
    }

    fn load_web_html(&self, html: &str) {
        #[cfg(feature = "web-portal")]
        {
            use webkit6::prelude::*;
            let wv = self.ensure_webview();
            wv.load_html(html, None);
            self.state.borrow().stack.set_visible_child_name("web");
        }
        #[cfg(all(target_os = "windows", not(feature = "web-portal")))]
        {
            let host = self.ensure_win_webview();
            host.load_html(html);
            self.state.borrow().stack.set_visible_child_name("web");
            if let Some(err) = host.init_error() {
                self.show_error(&err);
            }
        }
        #[cfg(not(any(feature = "web-portal", target_os = "windows")))]
        {
            self.render_plain_text(html);
        }
    }

    /// Shows or hides the Windows child WebView2 preview surface beneath modal dialogs/popovers.
    pub fn set_native_overlays_visible(&self, visible: bool) {
        #[cfg(all(target_os = "windows", not(feature = "web-portal")))]
        {
            let st = self.state.borrow();
            let showing_web =
                self.root.is_visible() && st.stack.visible_child_name().as_deref() == Some("web");
            if let Some(ref host) = st.win_webview {
                host.set_visible(visible && showing_web);
            }
        }
        #[cfg(not(all(target_os = "windows", not(feature = "web-portal"))))]
        {
            let _ = visible;
        }
    }

    pub fn self_test_preview(&self) {
        self.preview_inline(
            PreviewKind::Markdown,
            "inline://readme.md",
            "# Test\n\nPreview **OK**",
        );
        assert_eq!(
            self.state.borrow().stack.visible_child_name().as_deref(),
            Some("markdown")
        );

        self.preview_inline(
            PreviewKind::Html,
            "inline://card.html",
            "<h1>Hello HTML</h1>",
        );
        #[cfg(any(feature = "web-portal", target_os = "windows"))]
        assert_eq!(
            self.state.borrow().stack.visible_child_name().as_deref(),
            Some("web")
        );

        self.preview_inline(
            PreviewKind::Svg,
            "inline://icon.svg",
            "<svg width=\"40\" height=\"40\"><circle cx=\"20\" cy=\"20\" r=\"16\"/></svg>",
        );
        self.preview_inline(PreviewKind::CodeOrText, "inline://note.txt", "plain text");
        assert_eq!(
            self.state.borrow().stack.visible_child_name().as_deref(),
            Some("text")
        );
    }
}
