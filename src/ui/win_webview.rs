//! Embedded Microsoft Edge WebView2 host for GTK4 windows on Windows.
//!
//! WebKitGTK is Linux-only, so on Windows (`--no-default-features --features gui`) HyprPilot
//! embeds a native Chromium-based WebView2 child window inside the GTK4 top-level `HWND`
//! using `gdk4-win32` and `wry`. Bounds and visibility are kept synchronized with a GTK4
//! `DrawingArea` placeholder widget so the Preview side panel and Web Portals render live
//! HTML, CSS, SVG, and JavaScript directly inside the desktop app.

use gtk4::glib::translate::ToGlibPtr;
use gtk4::prelude::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle};
use std::cell::RefCell;
use std::num::NonZeroIsize;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use wry::dpi::{PhysicalPosition, PhysicalSize};
use wry::{Rect, WebContext, WebView, WebViewBuilder};

#[derive(Clone)]
enum PendingContent {
    Html(String),
    Url(String),
}

struct GtkWin32Parent(Win32WindowHandle);

impl HasWindowHandle for GtkWin32Parent {
    fn window_handle(&self) -> Result<WindowHandle<'_>, raw_window_handle::HandleError> {
        let raw = RawWindowHandle::Win32(self.0);
        // SAFETY: The HWND belongs to the live GTK4 top-level window during `build_as_child`,
        // and the child WebView2 is dropped when the owning GTK widget is destroyed.
        Ok(unsafe { WindowHandle::borrow_raw(raw) })
    }
}

struct HostInner {
    data_dir: Option<PathBuf>,
    sandboxed: bool,
    web_context: Option<WebContext>,
    webview: Option<WebView>,
    pending: Option<PendingContent>,
    last_bounds: Option<(i32, i32, u32, u32, bool)>,
    last_url: Arc<Mutex<Option<String>>>,
    init_error: Option<String>,
    explicit_visible: bool,
}

/// Hosts a native Windows Edge WebView2 instance anchored to a GTK4 placeholder widget.
#[derive(Clone)]
pub struct WinWebViewHost {
    pub widget: gtk4::DrawingArea,
    inner: Rc<RefCell<HostInner>>,
}

impl WinWebViewHost {
    /// Creates a new WebView2 host. When `data_dir` is `Some`, cookies and storage persist
    /// across sessions (used for Web Portals); when `sandboxed` is `true`, external HTTP/HTTPS
    /// navigation opens in the system browser (used for the Preview panel).
    pub fn new(data_dir: Option<PathBuf>, sandboxed: bool) -> Self {
        let widget = gtk4::DrawingArea::new();
        widget.set_hexpand(true);
        widget.set_vexpand(true);

        let inner = Rc::new(RefCell::new(HostInner {
            data_dir,
            sandboxed,
            web_context: None,
            webview: None,
            pending: None,
            last_bounds: None,
            last_url: Arc::new(Mutex::new(None)),
            init_error: None,
            explicit_visible: true,
        }));

        let host = Self {
            widget: widget.clone(),
            inner: inner.clone(),
        };

        // Sync bounds immediately on resize, map, and unmap using weak widget references
        // to avoid a strong `DrawingArea -> closure -> WinWebViewHost -> DrawingArea` cycle.
        {
            let weak = widget.downgrade();
            let inner_ref = Rc::clone(&inner);
            widget.connect_resize(move |_, _, _| {
                if let Some(w) = weak.upgrade() {
                    sync_host(&w, &inner_ref);
                }
            });
        }
        {
            let weak = widget.downgrade();
            let inner_ref = Rc::clone(&inner);
            widget.connect_map(move |_| {
                if let Some(w) = weak.upgrade() {
                    sync_host(&w, &inner_ref);
                }
            });
        }
        {
            let inner_ref = Rc::clone(&inner);
            widget.connect_unmap(move |_| {
                hide_native_inner(&inner_ref);
            });
        }

        // Lightweight periodic bounds check while the widget is mapped to catch pure
        // position shifts (e.g. toggling the sidebar or resizing a parent split pane).
        {
            let weak_widget = widget.downgrade();
            let inner_ref = Rc::clone(&inner);
            gtk4::glib::timeout_add_local(Duration::from_millis(120), move || {
                let Some(w) = weak_widget.upgrade() else {
                    return gtk4::glib::ControlFlow::Break;
                };
                if w.is_mapped() {
                    sync_host(&w, &inner_ref);
                } else {
                    hide_native_inner(&inner_ref);
                }
                gtk4::glib::ControlFlow::Continue
            });
        }

        host
    }

    /// Loads raw HTML directly into the embedded WebView2.
    pub fn load_html(&self, html: &str) {
        {
            let mut st = self.inner.borrow_mut();
            st.pending = Some(PendingContent::Html(html.to_string()));
            if let Some(wv) = st.webview.as_ref() {
                let _ = wv.load_html(html);
                st.pending = None;
            }
        }
        self.sync();
    }

    /// Navigates the embedded WebView2 to `url` (supports `https://`, `http://`, and `file://`).
    pub fn load_url(&self, url: &str) {
        {
            let mut st = self.inner.borrow_mut();
            if let Ok(mut guard) = st.last_url.lock() {
                *guard = Some(url.to_string());
            }
            st.pending = Some(PendingContent::Url(url.to_string()));
            if let Some(wv) = st.webview.as_ref() {
                let _ = wv.load_url(url);
                st.pending = None;
            }
        }
        self.sync();
    }

    /// Explicitly shows or hides the child WebView2 window (e.g. when a modal dialog opens).
    pub fn set_visible(&self, visible: bool) {
        self.inner.borrow_mut().explicit_visible = visible;
        if visible {
            self.sync();
        } else {
            self.hide_native();
        }
    }

    /// Navigates back in session history.
    pub fn go_back(&self) {
        if let Some(wv) = self.inner.borrow().webview.as_ref() {
            let _ = wv.evaluate_script("window.history.back();");
        }
    }

    /// Navigates forward in session history.
    pub fn go_forward(&self) {
        if let Some(wv) = self.inner.borrow().webview.as_ref() {
            let _ = wv.evaluate_script("window.history.forward();");
        }
    }

    /// Reloads the current page.
    pub fn reload(&self) {
        if let Some(wv) = self.inner.borrow().webview.as_ref() {
            let _ = wv.evaluate_script("window.location.reload();");
        }
    }

    /// Returns the current URL if known.
    pub fn current_url(&self) -> Option<String> {
        let st = self.inner.borrow();
        if let Some(wv) = st.webview.as_ref() {
            if let Ok(u) = wv.url() {
                if !u.is_empty() {
                    return Some(u);
                }
            }
        }
        st.last_url.lock().ok().and_then(|g| g.clone())
    }

    /// Returns the initialization error if WebView2 failed to start (e.g. missing runtime).
    pub fn init_error(&self) -> Option<String> {
        self.inner.borrow().init_error.clone()
    }

    fn hide_native(&self) {
        hide_native_inner(&self.inner);
    }

    /// Synchronizes WebView2 creation, pending content, bounds, and visibility with GTK4.
    pub fn sync(&self) {
        sync_host(&self.widget, &self.inner);
    }
}

fn hide_native_inner(inner: &Rc<RefCell<HostInner>>) {
    let mut st = inner.borrow_mut();
    if let Some(wv) = st.webview.as_ref() {
        if st.last_bounds.map(|b| b.4).unwrap_or(true) {
            let _ = wv.set_visible(false);
            if let Some((x, y, w, h, _)) = st.last_bounds {
                st.last_bounds = Some((x, y, w, h, false));
            } else {
                st.last_bounds = Some((0, 0, 1, 1, false));
            }
        }
    }
}

fn sync_host(widget: &gtk4::DrawingArea, inner: &Rc<RefCell<HostInner>>) {
    let bounds = compute_widget_bounds(widget);
    let explicit_visible = inner.borrow().explicit_visible;
    let Some((x, y, w, h)) = bounds else {
        hide_native_inner(inner);
        return;
    };

    if !explicit_visible {
        hide_native_inner(inner);
        return;
    }

    // Lazily create WebView2 once the GTK4 window has a realized Win32 HWND.
    let needs_create = {
        let st = inner.borrow();
        st.webview.is_none() && st.init_error.is_none()
    };
    if needs_create {
        create_webview_inner(widget, inner, x, y, w, h);
    }

    let mut st = inner.borrow_mut();
    let Some(wv) = st.webview.as_ref() else {
        return;
    };

    let target = (x, y, w, h, true);
    if st.last_bounds != Some(target) {
        let rect = Rect {
            position: PhysicalPosition::new(x, y).into(),
            size: PhysicalSize::new(w, h).into(),
        };
        let _ = wv.set_bounds(rect);
        let _ = wv.set_visible(true);
        st.last_bounds = Some(target);
    }
}

fn create_webview_inner(
    widget: &gtk4::DrawingArea,
    inner: &Rc<RefCell<HostInner>>,
    x: i32,
    y: i32,
    w: u32,
    h: u32,
) {
    let Some(hwnd) = extract_hwnd(widget) else {
        return;
    };
    let parent = GtkWin32Parent(hwnd);

    let mut st = inner.borrow_mut();
        if st.webview.is_some() || st.init_error.is_some() {
            return;
        }

        if let Some(dir) = st.data_dir.clone() {
            let _ = std::fs::create_dir_all(&dir);
            st.web_context = Some(WebContext::new(Some(dir)));
        }

        let rect = Rect {
            position: PhysicalPosition::new(x, y).into(),
            size: PhysicalSize::new(w, h).into(),
        };

        let sandboxed = st.sandboxed;
        let last_url = st.last_url.clone();
        let pending = st.pending.take();

        let mut builder = if let Some(ctx) = st.web_context.as_mut() {
            WebViewBuilder::with_web_context(ctx)
        } else {
            WebViewBuilder::new()
        };

        builder = builder.with_bounds(rect).with_visible(true);

        if sandboxed {
            builder = builder.with_navigation_handler(|uri| {
                if uri.starts_with("http://") || uri.starts_with("https://") {
                    let target = uri.clone();
                    gtk4::glib::MainContext::default().invoke(move || {
                        crate::ui::open_uri_external(&target);
                    });
                    return false;
                }
                true
            });
        } else {
            builder = builder.with_navigation_handler(move |uri| {
                if let Ok(mut guard) = last_url.lock() {
                    *guard = Some(uri);
                }
                true
            });
        }

        match &pending {
            Some(PendingContent::Html(html)) => {
                builder = builder.with_html(html.clone());
            }
            Some(PendingContent::Url(url)) => {
                builder = builder.with_url(url.clone());
            }
            None => {}
        }

        match builder.build_as_child(&parent) {
            Ok(wv) => {
                st.webview = Some(wv);
                st.last_bounds = Some((x, y, w, h, true));
            }
            Err(err) => {
                st.pending = pending;
                st.init_error = Some(format!("Microsoft Edge WebView2 unavailable: {err}"));
            }
        }
}

fn extract_hwnd(widget: &gtk4::DrawingArea) -> Option<Win32WindowHandle> {
    let native = widget.native()?;
    let surface = native.surface()?;
    let win32_surface = surface.downcast_ref::<gdk4_win32::Win32Surface>()?;
    let hwnd =
        unsafe { gdk4_win32::ffi::gdk_win32_surface_get_handle(win32_surface.to_glib_none().0) };
    let nonzero = NonZeroIsize::new(hwnd as isize)?;
    Some(Win32WindowHandle::new(nonzero))
}

fn compute_widget_bounds(widget: &gtk4::DrawingArea) -> Option<(i32, i32, u32, u32)> {
    if !widget.is_mapped() || !widget.is_visible() {
        return None;
    }
    let native = widget.native()?;
    let root = widget.root()?;
    let rect = widget.compute_bounds(&root)?;
    let (tx, ty) = native.surface_transform();
    let scale = widget.scale_factor().max(1) as f64;
    let x = ((rect.x() as f64 + tx) * scale).round() as i32;
    let y = ((rect.y() as f64 + ty) * scale).round() as i32;
    let w = (rect.width() as f64 * scale).round() as i32;
    let h = (rect.height() as f64 * scale).round() as i32;
    if w <= 1 || h <= 1 {
        return None;
    }
    Some((x, y, w as u32, h as u32))
}
