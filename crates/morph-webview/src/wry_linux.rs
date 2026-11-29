//! The Linux backend: webkit2gtk views placed by wry as child windows of the
//! desktop shell's X11 window (ARCHITECTURE.md section 2.0).
//!
//! X11 only: wry has no child web view on Wayland, so the desktop shell runs
//! through XWayland on Wayland sessions. GTK must be initialised with
//! [`init`] on the UI thread, and [`Backend::poll`] pumps GTK's main loop, so
//! the shell calls it often (every few milliseconds).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk::glib::Propagation;
use gtk::glib::translate::ToGlibPtr;
use gtk::prelude::*;
use javascriptcore::ValueExt;
use raw_window_handle::{HandleError, HasWindowHandle, RawWindowHandle, WindowHandle, XlibWindowHandle};
use webkit2gtk::{
    FindControllerExt, FindOptions, LoadEvent, UserContentInjectedFrames, UserContentManagerExt, UserScript, UserScriptInjectionTime, WebViewExt,
};
use wry::dpi::{LogicalPosition, LogicalSize};
use wry::{NewWindowFeatures, NewWindowResponse, WebContext, WebViewBuilder, WebViewBuilderExtUnix, WebViewExtUnix};

use crate::bridge::{self, HostTransport, ViewBridge};
use crate::{Backend, Error, Event, LoadError, PageBridge, Rect, Result, Spec, ViewId, WebView, deliver_script, errors};

/// Start GTK on this thread. Call once, before [`WryBackend::new`].
pub fn init() -> Result<()> {
    gtk::init().map_err(|e| Error::Backend(format!("GTK did not start: {e}")))?;
    crate::appearance::start();
    Ok(())
}

/// The X11 window id behind a window handle, if it is an X11 window.
pub fn x11_window_id(handle: RawWindowHandle) -> Option<u64> {
    match handle {
        RawWindowHandle::Xcb(h) => Some(u64::from(h.window.get())),
        #[allow(clippy::useless_conversion)] // c_ulong is u32 on 32-bit targets
        RawWindowHandle::Xlib(h) => Some(u64::from(h.window)),
        _ => None,
    }
}

/// wry wants an Xlib handle; GPUI hands out an XCB one. The window id is the
/// same under both, so this re-labels it.
struct XlibParent(RawWindowHandle);

impl XlibParent {
    fn new(window: u64) -> Self {
        Self(RawWindowHandle::Xlib(XlibWindowHandle::new(window as _)))
    }
}

impl HasWindowHandle for XlibParent {
    fn window_handle(&self) -> std::result::Result<WindowHandle<'_>, HandleError> {
        // SAFETY: the handle names the shell's X11 window, which outlives the
        // backend and every web view made from it.
        Ok(unsafe { WindowHandle::borrow_raw(self.0) })
    }
}

pub(crate) type Queue = Rc<RefCell<Vec<(ViewId, Event)>>>;

/// WebKitGTK leaves undo and redo to the embedding app (Epiphany binds them
/// as app shortcuts). Morph does it in the page, after the page's own
/// handlers: if nothing called `preventDefault()` on Ctrl+Z, Ctrl+Shift+Z or
/// Ctrl+Y, the page's editing undo or redo runs. Pages with their own undo
/// (editors) keep it.
pub(crate) const UNDO_REDO_SCRIPT: &str = r#"(() => {
  addEventListener("keydown", (e) => {
    if (!e.ctrlKey || e.altKey || e.metaKey) return;
    const key = e.key.toLowerCase();
    const command = key === "z" ? (e.shiftKey ? "redo" : "undo") : (key === "y" && !e.shiftKey ? "redo" : null);
    if (!command) return;
    setTimeout(() => { if (!e.defaultPrevented) document.execCommand(command); }, 0);
  });
})();"#;

/// WebKitGTK draws a `<select>` with its own face, light or dark by the
/// element's `color-scheme`, and ignores the page's background for it, so
/// a dark site that styles its selects (`background: #1c2027; color: #eee`)
/// without saying `color-scheme: dark` got light text on a white face where
/// Chrome shows the page's dark one. A select whose page background is dark
/// and that asks for no scheme of its own is given `color-scheme: dark`
/// (and checked again when the page changes or the system scheme flips).
pub(crate) const CONTROL_SCHEME_SCRIPT: &str = r#"(() => {
  // A <select> on a dark background gets `color-scheme: dark`, so
  // WebKitGTK draws its face dark too. It runs when selects come or go, when
  // a select's own class or style changes, or when <html> or <body> change
  // class (a page's theme switch); never for the page's other changes (a
  // hover class on every pointer move in Gmail made it read the styles of
  // the whole page on every frame), and never for its own writes, which
  // looped once per frame forever on a page with a dark select.
  const MARK = "data-morph-scheme";
  const luminance = (color) => {
    const m = /rgba?\(([^)]+)\)/.exec(color);
    if (!m) return null;
    const [r, g, b, a = 1] = m[1].split(/[\s,\/]+/).filter(Boolean).map(Number);
    return a < 0.5 ? null : (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
  };
  const fix = (el) => {
    const had = el.getAttribute(MARK) === "dark";
    if (had) el.style.removeProperty("color-scheme");
    const style = getComputedStyle(el);
    const own = style.colorScheme && style.colorScheme !== "normal";
    const bg = luminance(style.backgroundColor);
    const dark = !own && bg !== null && bg < 0.4;
    if (dark) {
      el.style.setProperty("color-scheme", "dark");
      if (!had) el.setAttribute(MARK, "dark");
    } else if (had) {
      el.removeAttribute(MARK);
    }
  };
  let queued = false, observer = null;
  const run = () => {
    queued = false;
    const selects = document.querySelectorAll("select");
    selects.forEach(fix);
    // What this run wrote is not a change to answer.
    if (observer) observer.takeRecords();
  };
  const later = () => {
    if (!queued) { queued = true; requestAnimationFrame(run); }
  };
  const hasSelect = (nodes) => [...nodes].some((n) => n.nodeType === 1 && (n.tagName === "SELECT" || (n.querySelector && n.querySelector("select"))));
  const matters = (r) => {
    if (r.type === "childList") return hasSelect(r.addedNodes) || hasSelect(r.removedNodes);
    if (r.attributeName === MARK) return false;
    const t = r.target;
    return t.tagName === "SELECT" || ((t === document.documentElement || t === document.body) && r.attributeName === "class");
  };
  document.addEventListener("DOMContentLoaded", () => {
    run();
    observer = new MutationObserver((records) => {
      if (records.some(matters)) later();
    });
    observer.observe(document.documentElement, { childList: true, subtree: true, attributes: true, attributeFilter: ["class", "style"] });
  });
  addEventListener("load", later);
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", later);
})();"#;

pub(crate) struct Popup {
    pub(crate) window: gtk::Window,
    _view: wry::WebView,
}

pub(crate) type Popups = Rc<RefCell<HashMap<ViewId, Vec<Popup>>>>;

/// Where a window a page opened is: waiting for its features, shown as a
/// window, or handed to the shell as a tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PopupState {
    Pending,
    Shown,
    Tab,
}

/// How long a blank window opened with no features waits for the page to
/// send it somewhere (then it becomes a tab) before it shows as a window.
const BLANK_POPUP_WAIT: Duration = Duration::from_millis(1500);

/// The longest a window a page opened stays hidden waiting for WebKit's
/// `ready-to-show`.
const POPUP_SHOW_WAIT: Duration = Duration::from_secs(3);

/// A popup window's size when its page asked for none.
const POPUP_SIZE: (i32, i32) = (800, 600);

/// The features WebKit read from the page's `window.open` call.
fn popup_look(engine: &webkit2gtk::WebView) -> Option<crate::PopupLook> {
    use webkit2gtk::{WebViewExt, WindowPropertiesExt};
    let p = engine.window_properties()?;
    let geometry = p.geometry();
    Some(crate::PopupLook {
        toolbar: p.is_toolbar_visible(),
        menubar: p.is_menubar_visible(),
        locationbar: p.is_locationbar_visible(),
        width: geometry.width(),
        height: geometry.height(),
    })
}

/// The wry backend for one shell window.
pub struct WryBackend {
    parent: XlibParent,
    next: u64,
    queue: Queue,
    popups: Popups,
    contexts: HashMap<Option<PathBuf>, WebContext>,
    shortcuts: Rc<RefCell<HashSet<String>>>,
    keys: HostKeys,
    bridge: Option<PageBridge>,
    /// The shell's scale and every page's engine, so pages are zoomed to
    /// the shell's scale wherever GTK's own differs (GTK reads its scale
    /// from the X settings, GPUI from Xft.dpi).
    scale: f64,
    engines: Vec<gtk::glib::WeakRef<webkit2gtk::WebView>>,
    downloads: Downloads,
    hooked: HashSet<Option<PathBuf>>,
}

/// The zoom that makes a page as large as the shell around it.
pub(crate) fn page_zoom(shell_scale: f64, gtk_scale: i32) -> f64 {
    shell_scale.max(0.5) / f64::from(gtk_scale.max(1))
}

fn apply_zoom(engine: &webkit2gtk::WebView, shell_scale: f64) {
    let zoom = page_zoom(shell_scale, engine.scale_factor());
    if (engine.zoom_level() - zoom).abs() > 1e-6 {
        engine.set_zoom_level(zoom);
    }
}

/// An Xlib connection of the backend's own, for focus changes and forwarded
/// keys.
struct XConn {
    xlib: x11_dl::xlib::Xlib,
    display: *mut x11_dl::xlib::Display,
}

impl XConn {
    fn open() -> Option<Self> {
        let xlib = x11_dl::xlib::Xlib::open().ok()?;
        // SAFETY: a null name opens `$DISPLAY`; checked for null below.
        let display = unsafe { (xlib.XOpenDisplay)(std::ptr::null()) };
        (!display.is_null()).then_some(Self { xlib, display })
    }
}

impl Drop for XConn {
    fn drop(&mut self) {
        // SAFETY: opened in `open` and closed once, here.
        unsafe { (self.xlib.XCloseDisplay)(self.display) };
    }
}

/// Sends keys to the shell while the shell has focus.
///
/// X11 delivers a key to the window under the pointer when the focused
/// window is its ancestor. The web views are children of the shell's window,
/// so after Ctrl+T or Ctrl+L with the pointer over the page, keys reach the
/// page's window instead of the address bar. While the shell has focus, the
/// page windows hand such keys on to the shell's window unchanged; a click
/// into a page (or [`WebView::focus`]) gives the keys back to the pages.
#[derive(Clone)]
struct HostKeys {
    conn: Option<Rc<XConn>>,
    host: u64,
    active: Rc<Cell<bool>>,
    /// A page window that should have X focus and how many more polls to
    /// check it got it. A window that was just shown is not mapped yet, and
    /// X refuses focus to an unmapped window, so the backend tries again.
    pending: Rc<Cell<Option<(u64, u8)>>>,
    /// Key events a web view has already taken in (time, keycode, press).
    /// WebKit answers a key the page did not handle by sending the same
    /// event through GTK again, starting at the page's window; that copy
    /// must reach the web view, which expects it back (it skips the next key
    /// it sees otherwise, and the page loses a real key).
    seen: Rc<RefCell<SeenKeys>>,
}

/// How many key events [`SeenKeys`] remembers.
const SEEN_KEYS: usize = 64;

/// Key events (X time, keycode, press) a web view took in, newest last.
#[derive(Default)]
struct SeenKeys(VecDeque<(u32, u16, bool)>);

impl SeenKeys {
    fn saw(&mut self, id: (u32, u16, bool)) {
        if self.0.len() == SEEN_KEYS {
            self.0.pop_front();
        }
        self.0.push_back(id);
    }

    /// Whether `id` was taken in before (a resend); forgets it.
    fn take(&mut self, id: (u32, u16, bool)) -> bool {
        match self.0.iter().position(|k| *k == id) {
            Some(i) => {
                self.0.remove(i);
                true
            }
            None => false,
        }
    }
}

/// Polls (8 ms apart, so about a second) to keep re-checking a page's focus;
/// a resize or a panel closing beside it can take it back meanwhile.
const FOCUS_RETRIES: u8 = 125;

impl HostKeys {
    fn set_active(&self, active: bool) {
        self.active.set(active);
    }

    /// A web view took in `event`; remember it so its resend is let through.
    fn saw(&self, event: &gtk::gdk::EventKey, press: bool) {
        self.seen.borrow_mut().saw(key_id(event, press));
    }

    /// Whether `event` is WebKit sending back a key a web view already took
    /// in (and forgets it).
    fn is_resend(&self, event: &gtk::gdk::EventKey, press: bool) -> bool {
        self.seen.borrow_mut().take(key_id(event, press))
    }

    /// Forward `event` to the shell if the shell has focus. Returns whether
    /// it was forwarded (and must not reach the page).
    fn forward(&self, event: &gtk::gdk::EventKey, press: bool) -> bool {
        if self.is_resend(event, press) || !self.active.get() {
            return false;
        }
        let Some(conn) = self.conn.as_ref() else {
            return false;
        };
        let xlib = &conn.xlib;
        // SAFETY: the display is open; the event is a plain value naming the
        // shell's own window.
        unsafe {
            let root = (xlib.XDefaultRootWindow)(conn.display);
            let mut key = x11_dl::xlib::XKeyEvent {
                type_: if press { x11_dl::xlib::KeyPress } else { x11_dl::xlib::KeyRelease },
                serial: 0,
                send_event: 1,
                display: conn.display,
                window: self.host as _,
                root,
                subwindow: 0,
                time: event.time() as _,
                x: 1,
                y: 1,
                x_root: 1,
                y_root: 1,
                state: event.state().bits(),
                keycode: u32::from(event.hardware_keycode()),
                same_screen: 1,
            };
            let mask = if press { x11_dl::xlib::KeyPressMask } else { x11_dl::xlib::KeyReleaseMask };
            (xlib.XSendEvent)(conn.display, self.host as _, 1, mask, (&mut key as *mut x11_dl::xlib::XKeyEvent).cast());
            (xlib.XFlush)(conn.display);
        }
        true
    }

    /// Give X input focus to a page's GTK window `page` (an X window id), so
    /// keys reach the page wherever the pointer is. Without this the shell's
    /// window keeps X focus and keys typed with the pointer over the shell's
    /// tab strip or toolbar never reach the page.
    fn focus_page(&self, page: Option<u64>) {
        self.set_active(false);
        let Some(page) = page else {
            return;
        };
        self.pending.set(Some((page, FOCUS_RETRIES)));
        self.retry_focus();
    }

    /// Give the pending page X focus if it does not have it and can take it.
    fn retry_focus(&self) {
        let (Some(conn), Some((page, left))) = (self.conn.as_ref(), self.pending.get()) else {
            return;
        };
        self.pending.set(left.checked_sub(1).map(|left| (page, left)));
        // SAFETY: the display is open; the window id is a page window, a
        // child of the shell's window. Focus is only set while it is mapped.
        unsafe {
            let mut focused: x11_dl::xlib::Window = 0;
            let mut revert = 0;
            (conn.xlib.XGetInputFocus)(conn.display, &mut focused, &mut revert);
            if focused as u64 == page {
                return;
            }
            let mut attrs: x11_dl::xlib::XWindowAttributes = std::mem::zeroed();
            if (conn.xlib.XGetWindowAttributes)(conn.display, page as _, &mut attrs) == 0 || attrs.map_state != x11_dl::xlib::IsViewable {
                return;
            }
            (conn.xlib.XSetInputFocus)(conn.display, page as _, x11_dl::xlib::RevertToParent, x11_dl::xlib::CurrentTime);
            (conn.xlib.XFlush)(conn.display);
        }
    }

    fn focus_host(&self) {
        self.pending.set(None);
        self.set_active(true);
        let Some(conn) = self.conn.as_ref() else {
            return;
        };
        // SAFETY: the display is open; the window id is the shell's own
        // top-level window.
        unsafe {
            (conn.xlib.XSetInputFocus)(conn.display, self.host as _, x11_dl::xlib::RevertToParent, x11_dl::xlib::CurrentTime);
            (conn.xlib.XFlush)(conn.display);
        }
    }
}

/// The X window id to give input focus for web view `engine`: the web view
/// widget's own window, the one that selects key events. (The GTK window
/// around it does not, so keys sent there would pass up to the shell.)
fn page_window(engine: &webkit2gtk::WebView) -> Option<u64> {
    let window = engine.window()?;
    let x11 = window.downcast::<gdkx11::X11Window>().ok()?;
    Some(x11.xid())
}

impl WryBackend {
    /// A backend whose views are children of X11 window `window`.
    pub fn new(window: u64) -> Self {
        Self {
            parent: XlibParent::new(window),
            next: 0,
            queue: Rc::default(),
            popups: Rc::default(),
            contexts: HashMap::new(),
            shortcuts: Rc::default(),
            keys: HostKeys { conn: XConn::open().map(Rc::new), host: window, active: Rc::default(), pending: Rc::default(), seen: Rc::default() },
            bridge: None,
            scale: 1.0,
            engines: Vec::new(),
            downloads: Rc::default(),
            hooked: HashSet::new(),
        }
    }
}

/// X11 refuses windows of zero size (`BadValue` from `CreateWindow`), which
/// is what a page area is before the first layout, so sizes are at least 1.
fn wry_rect(bounds: Rect) -> wry::Rect {
    let size = LogicalSize::new(bounds.width.max(1.0), bounds.height.max(1.0));
    wry::Rect { position: LogicalPosition::new(bounds.x, bounds.y).into(), size: size.into() }
}

pub(crate) fn backend_err(e: impl std::fmt::Display) -> Error {
    Error::Backend(e.to_string())
}

/// What identifies one key event: its X time, keycode and direction.
fn key_id(event: &gtk::gdk::EventKey, press: bool) -> (u32, u16, bool) {
    (event.time(), event.hardware_keycode(), press)
}

/// Whether `event` is Ctrl, Alt or Super alone. Pages do not get these:
/// WebKit answers such a press a moment later (sending it back through
/// GTK when the page did not handle it), and when the next key was a
/// shell shortcut (Ctrl, then L for the address bar) that answer
/// sometimes never came; the page then swallowed its next real key, as if
/// it were the answer. Pages still see the modifiers held with other keys
/// and clicks (`ctrlKey` and so on).
fn shortcut_modifier(event: &gtk::gdk::EventKey) -> bool {
    use gtk::gdk::keys::constants as k;
    let key = event.keyval();
    [k::Control_L, k::Control_R, k::Alt_L, k::Alt_R, k::Meta_L, k::Meta_R, k::Super_L, k::Super_R, k::Hyper_L, k::Hyper_R].contains(&key)
}

/// GPUI notation for a key press, if it has Ctrl or Alt held or is a
/// function key (the only keys a shell shortcut can be).
fn keystroke(event: &gtk::gdk::EventKey) -> Option<String> {
    let state = event.state();
    let ctrl = state.contains(gtk::gdk::ModifierType::CONTROL_MASK);
    let alt = state.contains(gtk::gdk::ModifierType::MOD1_MASK);
    let shift = state.contains(gtk::gdk::ModifierType::SHIFT_MASK);
    let name = event.keyval().to_lower().name()?.to_ascii_lowercase();
    let key = match name.as_str() {
        "iso_left_tab" => "tab".to_string(),
        "page_up" => "pageup".into(),
        "page_down" => "pagedown".into(),
        "comma" => ",".into(),
        other => other.to_string(),
    };
    let function_key = key.len() >= 2 && key.starts_with('f') && key[1..].chars().all(|c| c.is_ascii_digit());
    if !ctrl && !alt && !function_key {
        return None;
    }
    let mut out = String::new();
    if ctrl {
        out.push_str("ctrl-");
    }
    if alt {
        out.push_str("alt-");
    }
    if shift {
        out.push_str("shift-");
    }
    out.push_str(&key);
    Some(out)
}

/// The page's open `<input type=file>` request, until the shell answers it.
pub(crate) type Chooser = Rc<RefCell<Option<webkit2gtk::FileChooserRequest>>>;

/// Downloads, shared with each context's download handler: where they
/// go and the ones under way (for [`Backend::cancel_download`]).
#[derive(Default)]
pub(crate) struct DownloadState {
    /// The downloads folder (`None`: the system's).
    pub(crate) dir: RefCell<Option<PathBuf>>,
    next: Cell<u64>,
    live: RefCell<HashMap<u64, webkit2gtk::Download>>,
    /// Each download's profile cookie store, for [`request_cookies`] (kept
    /// after the engine's download ends: a paused download resumes later).
    cookie_stores: RefCell<HashMap<u64, webkit2gtk::CookieManager>>,
}

pub(crate) type Downloads = Rc<DownloadState>;

impl DownloadState {
    /// The folder downloads are staged in (and the save dialog opens in).
    fn folder(&self) -> PathBuf {
        self.dir
            .borrow()
            .clone()
            .or_else(|| gtk::glib::user_special_dir(gtk::glib::UserDirectory::Downloads))
            .unwrap_or_else(|| gtk::glib::home_dir().join("Downloads"))
    }

    pub(crate) fn cancel(&self, id: u64) {
        use webkit2gtk::DownloadExt;
        if let Some(download) = self.live.borrow_mut().remove(&id) {
            download.cancel();
        }
    }
}

/// [`crate::Backend::request_cookies`] for WebKitGTK: ask download
/// `download`'s profile cookie store which cookies it sends to `url`; the
/// answer arrives as [`Event::Cookies`] on `view`'s queue.
pub(crate) fn request_cookies(downloads: &Downloads, queue: &Queue, download: u64, url: &str) -> bool {
    use webkit2gtk::CookieManagerExt;
    let Some(store) = downloads.cookie_stores.borrow().get(&download).cloned() else {
        return false;
    };
    let q = queue.clone();
    store.cookies(url, None::<&gtk::gio::Cancellable>, move |result| {
        let cookies = result.ok().map(|list| {
            list.into_iter()
                .map(|mut c| crate::Cookie {
                    name: c.name().map(|v| v.to_string()).unwrap_or_default(),
                    value: c.value().map(|v| v.to_string()).unwrap_or_default(),
                    domain: c.domain().map(|v| v.to_string()).unwrap_or_default(),
                    path: c.path().map(|v| v.to_string()).unwrap_or_default(),
                    secure: c.is_secure(),
                })
                .collect()
        });
        q.borrow_mut().push((ViewId(0), Event::Cookies { download, cookies }));
    });
    true
}

/// What WebKit tells about `download`'s request and response.
fn request_context(download: &webkit2gtk::Download) -> crate::RequestContext {
    use webkit2gtk::{DownloadExt, SettingsExt, URIRequestExt, URIResponseExt, WebViewExt};
    let mut headers = Vec::new();
    if let Some(h) = download.request().and_then(|r| r.http_headers()) {
        h.foreach(|n, v| headers.push((n.to_string(), v.to_string())));
    }
    let header = |name: &str| headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.clone());
    let response = download.response();
    let response_header = |name: &str| response.as_ref().and_then(|r| r.http_headers()).and_then(|h| h.one(name)).map(|v| v.to_string());
    let final_url =
        response.as_ref().and_then(|r| r.uri()).or_else(|| download.request().and_then(|r| r.uri())).map(|u| u.to_string()).unwrap_or_default();
    let user_agent = header("User-Agent")
        .or_else(|| download.web_view().and_then(|v| WebViewExt::settings(&v)).and_then(|s| s.user_agent()).map(|ua| ua.to_string()));
    crate::RequestContext {
        final_url,
        referer: header("Referer"),
        user_agent,
        etag: response_header("ETag"),
        last_modified: response_header("Last-Modified"),
        headers,
    }
}

/// A download destination as WebKit names it (a URI, or a path) as a path.
fn destination_path(destination: &str) -> Option<PathBuf> {
    match gtk::glib::filename_from_uri(destination) {
        Ok((path, _)) => Some(path),
        Err(_) if destination.starts_with('/') => Some(PathBuf::from(destination)),
        Err(_) => None,
    }
}

/// How often a download reports its progress at most.
const PROGRESS_EVERY: Duration = Duration::from_millis(200);

/// Links the user opens elsewhere: a click with Ctrl, Shift or the middle
/// button, or on a `target=_blank` link, becomes [`Event::OpenLink`] for
/// the shell (a tab or a window of its own) instead of WebKit's bare popup
/// window. Script popups (`window.open`, which need `window.opener`) are
/// left to [`popup_handler`].
pub(crate) fn watch_links(engine: &webkit2gtk::WebView, id: ViewId, queue: &Queue) {
    use webkit2gtk::{NavigationPolicyDecision, NavigationPolicyDecisionExt, NavigationType, PolicyDecisionExt, PolicyDecisionType, URIRequestExt};
    let q = queue.clone();
    engine.connect_decide_policy(move |_, decision, kind| {
        // A `target=_blank` link asks for a new window; a click with a
        // modifier or the middle button comes as a plain navigation that
        // carries them (as in Epiphany).
        let new_window = match kind {
            PolicyDecisionType::NewWindowAction => true,
            PolicyDecisionType::NavigationAction => false,
            _ => return false,
        };
        let Some(action) = decision.dynamic_cast_ref::<NavigationPolicyDecision>().and_then(|d| d.navigation_action()) else {
            return false;
        };
        if action.navigation_type() != NavigationType::LinkClicked {
            return false;
        }
        let Some(url) = action.request().and_then(|r| r.uri()).map(|u| u.to_string()).filter(|u| !u.is_empty()) else {
            return false;
        };
        let (modifiers, button) = (action.modifiers(), action.mouse_button());
        if !new_window && !crate::LinkTarget::elsewhere(modifiers, button) {
            return false;
        }
        let target = crate::LinkTarget::for_click(modifiers, button);
        q.borrow_mut().push((id, Event::OpenLink { url, target }));
        decision.ignore();
        true
    });
}

/// WebKit's own link and image menu (pages in windows of their own, X11):
/// its "Open Link in New Window" and "Open Image in New Window" made bare
/// popup windows, so they become Morph's "Open Link in New Tab" and "Open
/// Link in New Window", and "Open Image in New Tab" (issue #4; WebKit's
/// Copy, "Save Image As" and "Copy Image Address" stay).
pub(crate) fn link_menu_entries(engine: &webkit2gtk::WebView, id: ViewId, queue: &Queue) {
    use webkit2gtk::{ContextMenu, ContextMenuAction, ContextMenuExt, ContextMenuItem, ContextMenuItemExt, HitTestResultExt};
    // Replace WebKit's `stock` entry (or insert at `fallback`) with entries
    // that open `url` the Morph way.
    fn replace(
        menu: &ContextMenu,
        stock: ContextMenuAction,
        fallback: usize,
        entries: &[(&str, &str, crate::LinkTarget)],
        url: &str,
        id: ViewId,
        q: &Queue,
    ) {
        let items = menu.items();
        let at = items.iter().position(|i| i.stock_action() == stock);
        if let Some(old) = at.and_then(|i| items.get(i)) {
            menu.remove(old);
        }
        let at = at.unwrap_or(fallback) as i32;
        for (n, &(name, label, target)) in entries.iter().enumerate() {
            let action = webkit2gtk::gio::SimpleAction::new(name, None);
            let (q, url) = (q.clone(), url.to_string());
            action.connect_activate(move |_, _| q.borrow_mut().push((id, Event::OpenLink { url: url.clone(), target })));
            menu.insert(&ContextMenuItem::from_gaction(&action, label, None), at + n as i32);
        }
    }
    let q = queue.clone();
    engine.connect_context_menu(move |_, menu, _, hit| {
        if let Some(url) = hit.context_is_image().then(|| hit.image_uri()).flatten() {
            let tab = [("morph-open-image-tab", "Open _Image in New Tab", crate::LinkTarget::NewTab)];
            replace(menu, ContextMenuAction::OpenImageInNewWindow, 0, &tab, &url, id, &q);
        }
        if let Some(url) = hit.context_is_link().then(|| hit.link_uri()).flatten() {
            let entries = [
                ("morph-open-tab", "Open Link in New _Tab", crate::LinkTarget::NewTab),
                ("morph-open-window", "Open Link in New _Window", crate::LinkTarget::NewWindow),
            ];
            replace(menu, ContextMenuAction::OpenLinkInNewWindow, 1, &entries, &url, id, &q);
        }
        false
    });
}

/// The page's back/forward history, serialized (`WebKitWebViewSessionState`).
pub(crate) fn session_bytes(engine: &webkit2gtk::WebView) -> Option<Vec<u8>> {
    let state = engine.session_state()?;
    Some(state.serialize()?.to_vec())
}

/// Give a new page the history `bytes` holds and go to its current entry.
/// `false` when the bytes are not a session (the caller loads its address).
pub(crate) fn restore_session(engine: &webkit2gtk::WebView, bytes: &[u8]) -> bool {
    let state = webkit2gtk::WebViewSessionState::new(&gtk::glib::Bytes::from(bytes));
    engine.restore_session_state(&state);
    let Some(item) = engine.back_forward_list().and_then(|l| webkit2gtk::BackForwardListExt::current_item(&l)) else {
        return false;
    };
    engine.go_to_back_forward_list_item(&item);
    true
}

/// Hooks every WebKitGTK backend adds to a page: its icon (from
/// [`crate::icons::ICON_SCRIPT`], over a message handler of its own so a
/// page can only report its own icon), its scripts' clipboard writes
/// ([`crate::clipboard::WRITE_SCRIPT`]) and file chooser requests, which the
/// shell answers with the system's dialog (the desktop portal).
pub(crate) fn watch_more(engine: &webkit2gtk::WebView, id: ViewId, queue: &Queue, chooser: &Chooser) {
    if let Some(manager) = engine.user_content_manager() {
        let q = queue.clone();
        manager.connect_script_message_received(Some("morphIcon"), move |_, message| {
            let Some(body) = message.js_value().map(|v| v.to_str().to_string()) else {
                return;
            };
            if let Some(png) = crate::icons::decode(&body) {
                q.borrow_mut().push((id, Event::Favicon(png)));
            }
        });
        manager.register_script_message_handler("morphIcon");
        let q = queue.clone();
        manager.connect_script_message_received(Some("morphClip"), move |_, message| {
            let Some(text) = message.js_value().map(|v| v.to_str().to_string()) else {
                return;
            };
            if let Some(clip) = crate::clipboard::accept_write(text) {
                q.borrow_mut().push((id, Event::ClipboardWrite(clip)));
            }
        });
        manager.register_script_message_handler("morphClip");
    }
    let (q, c) = (queue.clone(), chooser.clone());
    engine.connect_run_file_chooser(move |_, request| {
        use webkit2gtk::FileChooserRequestExt;
        let multiple = request.selects_multiple();
        if let Some(old) = c.borrow_mut().replace(request.clone()) {
            old.cancel();
        }
        q.borrow_mut().push((id, Event::FileChooser { multiple }));
        true
    });
}

/// Answer a page's file chooser request.
pub(crate) fn answer_chooser(chooser: &Chooser, paths: Option<Vec<PathBuf>>) {
    use webkit2gtk::FileChooserRequestExt;
    let Some(request) = chooser.borrow_mut().take() else {
        return;
    };
    match paths.filter(|p| !p.is_empty()) {
        Some(paths) => {
            let names: Vec<String> = paths.iter().map(|p| p.to_string_lossy().into_owned()).collect();
            let refs: Vec<&str> = names.iter().map(String::as_str).collect();
            request.select_files(&refs);
        }
        None => request.cancel(),
    }
}

/// Report the downloads of `engine`'s web context as [`Event::Download`]
/// (once per context: every view shares it). The bytes go to a staging
/// file in the downloads folder; the shell asks where the file goes and
/// moves it there. (Through wry, WebKit saved into the Downloads folder
/// without a word: it had picked the file before wry's handler ran.)
pub(crate) fn hook_downloads(
    engine: &webkit2gtk::WebView,
    id: ViewId,
    hooked: &mut HashSet<Option<PathBuf>>,
    data_dir: &Option<PathBuf>,
    downloads: &Downloads,
    queue: &Queue,
) {
    use webkit2gtk::{DownloadExt, URIRequestExt, URIResponseExt, WebContextExt};
    if !hooked.insert(data_dir.clone()) {
        return;
    }
    let Some(context) = engine.context() else {
        return;
    };
    let (downloads, queue) = (downloads.clone(), queue.clone());
    context.connect_download_started(move |context, download| {
        let n = downloads.next.get() + 1;
        downloads.next.set(n);
        downloads.live.borrow_mut().insert(n, download.clone());
        if let Some(store) = context.cookie_manager() {
            downloads.cookie_stores.borrow_mut().insert(n, store);
        }
        let q = queue.clone();
        let push = Rc::new(move |change: crate::DownloadChange| q.borrow_mut().push((id, Event::Download(crate::Download { id: n, change }))));
        let url = download.request().and_then(|r| r.uri()).map(|u| u.to_string()).unwrap_or_default();
        // Started once WebKit knows the file: from decide-destination,
        // where the bytes go to a staging file, or (WebKitGTK 2.54 picks
        // the Downloads folder itself before this handler runs) from
        // created-destination with WebKit's own file as the staging file.
        let started = Rc::new(Cell::new(false));
        let start = {
            let (p, started) = (push.clone(), started.clone());
            Rc::new(move |download: &webkit2gtk::Download, staged: PathBuf| {
                if started.replace(true) {
                    return;
                }
                let suggested = download.response().and_then(|r| r.suggested_filename()).map(|n| n.to_string());
                let name =
                    crate::safe_name(&suggested.unwrap_or_else(|| staged.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()));
                p(crate::DownloadChange::Started { url: url.clone(), name, staged });
                p(crate::DownloadChange::Context(request_context(download)));
            })
        };
        let d = downloads.clone();
        download.connect_decide_destination(move |download, suggested| {
            let dir = d.folder();
            let staged = crate::download_staging(&dir, &crate::safe_name(suggested), n);
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::remove_file(&staged);
            match gtk::glib::filename_to_uri(&staged, None) {
                Ok(uri) => download.set_destination(&uri),
                Err(_) => download.cancel(),
            }
            true
        });
        let s = start.clone();
        download.connect_created_destination(move |download, destination| {
            if let Some(path) = destination_path(destination) {
                s(download, path);
            }
        });
        let last: Rc<Cell<Option<Instant>>> = Rc::default();
        let total = |download: &webkit2gtk::Download| download.response().map(|r| r.content_length()).filter(|n| *n > 0);
        let p = push.clone();
        let s = start.clone();
        download.connect_received_data(move |download, _| {
            if let Some(path) = download.destination().and_then(|d| destination_path(&d)) {
                s(download, path);
            }
            if last.get().is_none_or(|at| at.elapsed() >= PROGRESS_EVERY) {
                last.set(Some(Instant::now()));
                p(crate::DownloadChange::Progress { received: download.received_data_length(), total: total(download) });
            }
        });
        let failed = Rc::new(Cell::new(false));
        let (f, p, d) = (failed.clone(), push.clone(), downloads.clone());
        download.connect_failed(move |_, error| {
            f.set(true);
            d.live.borrow_mut().remove(&n);
            p(crate::DownloadChange::Failed(error.message().to_string()));
        });
        let (p, d) = (push.clone(), downloads.clone());
        download.connect_finished(move |download| {
            d.live.borrow_mut().remove(&n);
            if !failed.get() {
                let received = download.received_data_length();
                p(crate::DownloadChange::Progress { received, total: total(download).or(Some(received)) });
                p(crate::DownloadChange::Finished);
            }
        });
    });
}

/// Report page signals for `id` into `queue` and route shell shortcuts.
pub(crate) fn watch(view: &webkit2gtk::WebView, id: ViewId, queue: &Queue, shortcuts: &Rc<RefCell<HashSet<String>>>) {
    let q = queue.clone();
    view.connect_uri_notify(move |v| {
        if let Some(uri) = v.uri() {
            q.borrow_mut().push((id, Event::UrlChanged(uri.to_string())));
        }
    });
    let q = queue.clone();
    view.connect_title_notify(move |v| {
        let title = v.title().map(|t| t.to_string()).unwrap_or_default();
        q.borrow_mut().push((id, Event::TitleChanged(title)));
    });
    let q = queue.clone();
    view.connect_load_changed(move |v, load| {
        let event = match load {
            LoadEvent::Started => Event::LoadStarted,
            LoadEvent::Finished => Event::LoadFinished,
            LoadEvent::Committed => Event::History { can_back: v.can_go_back(), can_forward: v.can_go_forward() },
            _ => return,
        };
        q.borrow_mut().push((id, event));
    });
    let q = queue.clone();
    view.connect_web_process_terminated(move |_, _| {
        q.borrow_mut().push((id, Event::Crashed));
    });
    let q = queue.clone();
    view.connect_load_failed(move |_, _, uri, error| {
        let domain = error.domain().as_str().to_string();
        let raw: *const gtk::glib::ffi::GError = error.to_glib_none().0;
        // SAFETY: `raw` points at the live error the signal passed in.
        let code = unsafe { (*raw).code };
        if errors::shown(&domain, code) {
            let kind = errors::kind(&domain, code, false);
            q.borrow_mut().push((id, Event::LoadFailed(LoadError { url: uri.to_string(), kind, message: error.message().to_string() })));
        }
        // Morph draws its own error page; keep the engine's off the screen.
        true
    });
    let q = queue.clone();
    view.connect_load_failed_with_tls_errors(move |_, uri, _, flags| {
        let message = errors::tls_reason(flags.bits()).to_string();
        q.borrow_mut().push((id, Event::LoadFailed(LoadError { url: uri.to_string(), kind: crate::ErrorKind::Certificate, message })));
        true
    });
    let q = queue.clone();
    view.connect_is_web_process_responsive_notify(move |v| {
        q.borrow_mut().push((id, Event::Unresponsive(!v.is_web_process_responsive())));
    });
    if let Some(find) = view.find_controller() {
        let q = queue.clone();
        find.connect_found_text(move |_, matches| {
            q.borrow_mut().push((id, Event::FindResult { matches }));
        });
        let q = queue.clone();
        find.connect_failed_to_find_text(move |_| {
            q.borrow_mut().push((id, Event::FindResult { matches: 0 }));
        });
    }
    let q = queue.clone();
    view.connect_focus_in_event(move |_, _| {
        q.borrow_mut().push((id, Event::Focused));
        Propagation::Proceed
    });
    let q = queue.clone();
    let keys = shortcuts.clone();
    view.connect_key_press_event(move |_, event| match keystroke(event) {
        Some(key) if keys.borrow().contains(&key) => {
            q.borrow_mut().push((id, Event::Shortcut(key)));
            Propagation::Stop
        }
        _ => Propagation::Proceed,
    });
}

/// Maps the bridge's `window.morphRust.postMessage` onto a WebKit script
/// message handler of Morph's own. (wry's IPC drops messages from pages whose
/// URL is not a valid `http::Uri`, such as `file://` pages.)
const BRIDGE_SHIM: &str = r#"(() => {
  if (window.morphRust && typeof window.morphRust.postMessage === "function") return;
  const handler = window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.morphBridge;
  if (!handler) return;
  window.morphRust = Object.freeze({ postMessage: (payload) => handler.postMessage(String(payload)) });
})();"#;

/// Inject the page bridge's scripts (if any).
pub(crate) fn with_bridge<'a>(builder: WebViewBuilder<'a>, bridge: &Option<PageBridge>) -> WebViewBuilder<'a> {
    match bridge {
        Some(bridge) => builder.with_initialization_script(BRIDGE_SHIM).with_initialization_script(&*bridge.script),
        None => builder,
    }
}

/// Answer the bridge's messages from `engine`'s pages in the page that sent
/// them, with `view`'s context. With `host`, also run the bridge's host
/// scripts in Morph's own script world ([`bridge::HOST_WORLD`], main frame
/// only) and answer their messages there: page scripts can neither see that
/// world's `MorphHost` nor post on its message handler.
pub(crate) fn attach_bridge(engine: &webkit2gtk::WebView, bridge: &Option<PageBridge>, view: &ViewBridge, host: bool) {
    let Some(bridge) = bridge.clone() else {
        return;
    };
    let Some(manager) = engine.user_content_manager() else {
        return;
    };
    let target = engine.downgrade();
    let (page_bridge, page_view) = (bridge.clone(), view.clone());
    manager.connect_script_message_received(Some(bridge::PAGE_HANDLER), move |_, message| {
        let Some(body) = message.js_value().map(|v| v.to_str().to_string()) else {
            return;
        };
        let Some(engine) = target.upgrade() else {
            return;
        };
        let url = engine.uri().map(|u| u.to_string()).unwrap_or_default();
        if let Some(reply) = page_bridge.answer_page(&page_view, &url, &body) {
            engine.run_javascript(&deliver_script(&reply), None::<&webkit2gtk::gio::Cancellable>, |_| {});
        }
    });
    manager.register_script_message_handler(bridge::PAGE_HANDLER);
    if !host || bridge.host_scripts.is_empty() {
        return;
    }
    let script = bridge::host_script(view, HostTransport::WebKitWorld, &bridge.host_scripts);
    manager.add_script(&UserScript::for_world(
        &script,
        UserContentInjectedFrames::TopFrame,
        UserScriptInjectionTime::Start,
        bridge::HOST_WORLD,
        &[],
        &[],
    ));
    let target = engine.downgrade();
    let view = view.clone();
    manager.connect_script_message_received(Some(bridge::HOST_HANDLER), move |_, message| {
        let Some(body) = message.js_value().map(|v| v.to_str().to_string()) else {
            return;
        };
        let Some(engine) = target.upgrade() else {
            return;
        };
        let url = engine.uri().map(|u| u.to_string()).unwrap_or_default();
        if let Some(reply) = bridge.answer_host(&view, &url, None, &body) {
            engine.run_javascript_in_world(
                &bridge::host_deliver_script(&view, &reply),
                bridge::HOST_WORLD,
                None::<&webkit2gtk::gio::Cancellable>,
                |_| {},
            );
        }
    });
    manager.register_script_message_handler_in_world(bridge::HOST_HANDLER, bridge::HOST_WORLD);
}

/// A throwaway-storage view ([`crate::Storage::Ephemeral`]) saves nothing:
/// its context (its own) cancels every download it starts.
pub(crate) fn refuse_downloads(engine: &webkit2gtk::WebView) {
    use webkit2gtk::{DownloadExt, WebContextExt};
    if let Some(context) = engine.context() {
        context.connect_download_started(|_, download| download.cancel());
    }
}

/// [`WebView::evaluate_isolated`] on WebKitGTK: `script` runs in the main
/// frame in [`bridge::HOST_WORLD`]; its string result is handed over as it is.
pub(crate) fn evaluate_in_host_world(engine: &webkit2gtk::WebView, script: &str, done: crate::ScriptDone) -> bool {
    engine.run_javascript_in_world(script, bridge::HOST_WORLD, None::<&webkit2gtk::gio::Cancellable>, move |result| {
        done(result.ok().and_then(|r| r.js_value()).map(|v| v.to_str().to_string()));
    });
    true
}

/// Handles `window.open` from a page of tab `tab`: Morph makes the popup
/// itself, a GTK window holding a web view related to the opener (same
/// process and storage, so `window.opener` and `postMessage` work). wry's
/// default response would panic for a child web view.
pub(crate) fn popup_handler(
    tab: ViewId,
    queue: Queue,
    popups: Popups,
    bridge: Option<PageBridge>,
    view_bridge: ViewBridge,
) -> impl Fn(String, NewWindowFeatures) -> NewWindowResponse + 'static {
    let view_bridge = view_bridge.for_popup();
    move |url, features| {
        // A page no one sees opens no windows.
        if view_bridge.background {
            return NewWindowResponse::Deny;
        }
        let window = gtk::Window::new(gtk::WindowType::Toplevel);
        let asked = features.size.map(|s| (s.width as i32, s.height as i32));
        // WebKit gives a window opened with no size its opener's window
        // size (WebCore's createWindow), so that size is not a request.
        let opener_size = features.opener.webview.toplevel().and_then(|w| w.downcast::<gtk::Window>().ok()).map(|w| w.size());
        let (w, h) = asked.unwrap_or(POPUP_SIZE);
        window.set_default_size(w.max(200), h.max(150));
        window.set_title("Morph");
        let vbox = gtk::Box::new(gtk::Orientation::Vertical, 0);
        window.add(&vbox);
        let builder = WebViewBuilder::new()
            .with_related_view(features.opener.webview.clone())
            .with_initialization_script(UNDO_REDO_SCRIPT)
            .with_initialization_script(CONTROL_SCHEME_SCRIPT)
            .with_new_window_req_handler(popup_handler(tab, queue.clone(), popups.clone(), bridge.clone(), view_bridge.clone()));
        let built = with_bridge(builder, &bridge).build_gtk(&vbox);
        let view = match built {
            Ok(view) => view,
            Err(_) => {
                // SAFETY: the window was never shown or shared.
                unsafe { window.destroy() };
                return NewWindowResponse::Deny;
            }
        };
        let engine = view.webview();
        attach_bridge(&engine, &bridge, &view_bridge, false);
        // Shown once WebKit has the page's window features (`ready-to-show`):
        // a window opened with none becomes a tab (issue #2).
        let state: Rc<Cell<PopupState>> = Rc::new(Cell::new(PopupState::Pending));
        let title_window = window.clone();
        let q = queue.clone();
        engine.connect_title_notify(move |v| {
            if let Some(title) = v.title() {
                title_window.set_title(&title);
                q.borrow_mut().push((tab, Event::PopupTitleChanged(title.to_string())));
            }
        });
        // A popup is a plain window with no shell around it: F5 and Ctrl+R
        // reload it, Ctrl+W closes it, every other key goes to its page.
        let key_window = window.clone();
        engine.connect_key_press_event(move |v, event| match keystroke(event).as_deref() {
            Some("f5" | "ctrl-r") => {
                v.reload();
                Propagation::Stop
            }
            Some("ctrl-w") => {
                // SAFETY: GTK owns the window; destroying it runs `destroy` below.
                unsafe { key_window.destroy() };
                Propagation::Stop
            }
            _ => Propagation::Proceed,
        });
        // `window.close()` in the popup closes its window. wry answers
        // WebKit's `close` signal by destroying the web view, which also
        // drops every other handler of that signal, so the window follows
        // the web view's `destroy` instead (the popup stayed open, empty,
        // after a sign-in page closed itself).
        let closing = window.clone();
        engine.connect_destroy(move |_| {
            // SAFETY: GTK owns the window; destroying it runs `destroy`
            // below (a second destroy, from Ctrl+W, is a no-op).
            unsafe { closing.destroy() };
        });
        let q = queue.clone();
        let list = popups.clone();
        let key = window.clone();
        let st = state.clone();
        window.connect_destroy(move |_| {
            if let Some(popups) = list.borrow_mut().get_mut(&tab) {
                popups.retain(|p| p.window != key);
            }
            if st.get() == PopupState::Shown {
                q.borrow_mut().push((tab, Event::PopupClosed));
            }
        });
        let show: Rc<dyn Fn()> = Rc::new({
            let (window, state, queue, url) = (window.clone(), state.clone(), queue.clone(), url.clone());
            move || {
                if state.get() == PopupState::Pending {
                    state.set(PopupState::Shown);
                    window.show_all();
                    queue.borrow_mut().push((tab, Event::PopupOpened { url: url.clone() }));
                }
            }
        });
        let to_tab: Rc<dyn Fn(String)> = Rc::new({
            let (window, state, queue) = (window.clone(), state.clone(), queue.clone());
            move |address| {
                if state.get() != PopupState::Pending {
                    return;
                }
                state.set(PopupState::Tab);
                queue.borrow_mut().push((tab, Event::OpenLink { url: address, target: crate::LinkTarget::NewTab }));
                // Not inside the engine's own signal.
                let window = window.clone();
                gtk::glib::idle_add_local_once(move || {
                    // SAFETY: GTK owns the window; it was never shown.
                    unsafe { window.destroy() };
                });
            }
        });
        let (s, t) = (show.clone(), to_tab.clone());
        let first_url = url.clone();
        let own = window.clone();
        engine.connect_ready_to_show(move |engine| {
            // With no size asked, WebKit reports this window's own size (the
            // default, or what the screen left of it) or its opener's: none
            // of them is a request.
            let look = popup_look(engine).map(|l| {
                let size = (l.width, l.height);
                // WebCore also fits the window into the screen's work area.
                let screen = gtk::gdk::Display::default().and_then(|d| d.monitor(0)).map(|m| m.workarea()).map(|r| (r.width(), r.height()));
                let fit = |(w, h): (i32, i32)| screen.map_or((w, h), |(sw, sh)| (w.min(sw), h.min(sh)));
                let unasked = [Some(POPUP_SIZE), Some(own.size()), opener_size].into_iter().flatten().any(|c| size == c || size == fit(c));
                if asked.is_none() && unasked { crate::PopupLook { width: 0, height: 0, ..l } } else { l }
            });
            if std::env::var_os("MORPH_LOG_EVENTS").is_some_and(|v| v == "1") {
                println!("morph-event popup look {look:?} opener {opener_size:?}");
            }
            if !look.is_some_and(|look| look.opens_as_tab()) {
                return s();
            }
            if let Some(address) = crate::tab_address(&first_url) {
                engine.stop_loading();
                return t(address.to_string());
            }
            // A blank window the page navigates next (`w = window.open();
            // w.location = …`): the tab takes that address. One that only
            // gets written into stays a window.
            let (s, t) = (s.clone(), t.clone());
            engine.connect_decide_policy(move |_, decision, kind| {
                use webkit2gtk::{NavigationPolicyDecision, NavigationPolicyDecisionExt, PolicyDecisionExt, PolicyDecisionType, URIRequestExt};
                if kind != PolicyDecisionType::NavigationAction {
                    return false;
                }
                let address = decision
                    .dynamic_cast_ref::<NavigationPolicyDecision>()
                    .and_then(|d| d.navigation_action())
                    .and_then(|a| a.request())
                    .and_then(|r| r.uri())
                    .map(|u| u.to_string());
                match address.as_deref().and_then(crate::tab_address) {
                    Some(address) => {
                        t(address.to_string());
                        decision.ignore();
                        true
                    }
                    None => false,
                }
            });
            let s = s.clone();
            gtk::glib::timeout_add_local_once(BLANK_POPUP_WAIT, move || s());
        });
        // Should WebKit never say it is ready, the window shows anyway.
        gtk::glib::timeout_add_local_once(POPUP_SHOW_WAIT, move || show());
        popups.borrow_mut().entry(tab).or_default().push(Popup { window, _view: view });
        NewWindowResponse::Create { webview: engine }
    }
}

impl Backend for WryBackend {
    fn ephemeral_storage(&self) -> bool {
        true
    }
    fn create(&mut self, spec: Spec) -> Result<Box<dyn WebView>> {
        self.next += 1;
        let id = ViewId(self.next);
        crate::check_storage(&spec, true)?;
        let view_bridge = ViewBridge::new(id, spec.visible, spec.background);
        let url = if spec.url.is_empty() { "about:blank".to_string() } else { spec.url.clone() };
        let ephemeral = spec.storage == crate::Storage::Ephemeral;
        let builder = if ephemeral {
            // wry makes the view a WebKitWebContext of its own with an
            // ephemeral WebsiteDataManager: nothing on disk, nothing shared.
            WebViewBuilder::new().with_incognito(true)
        } else {
            WebViewBuilder::new_with_web_context(self.contexts.entry(spec.data_dir.clone()).or_insert_with(|| WebContext::new(spec.data_dir.clone())))
        };
        // A page moved from another window starts from its history instead.
        let builder = if spec.session.is_some() { builder } else { builder.with_url(url.clone()) };
        let builder = builder
            .with_bounds(wry_rect(spec.bounds))
            .with_initialization_script(UNDO_REDO_SCRIPT)
            .with_initialization_script(CONTROL_SCHEME_SCRIPT)
            .with_initialization_script(crate::icons::ICON_SCRIPT)
            .with_initialization_script(crate::clipboard::WRITE_SCRIPT)
            .with_visible(spec.visible && !spec.background)
            .with_new_window_req_handler(popup_handler(id, self.queue.clone(), self.popups.clone(), self.bridge.clone(), view_bridge.clone()));
        let view = with_bridge(builder, &self.bridge).build_as_child(&self.parent).map_err(backend_err)?;
        let engine = view.webview();
        if ephemeral {
            refuse_downloads(&engine);
        } else {
            hook_downloads(&engine, id, &mut self.hooked, &spec.data_dir, &self.downloads, &self.queue);
        }
        attach_bridge(&engine, &self.bridge, &view_bridge, true);
        watch(&engine, id, &self.queue, &self.shortcuts);
        watch_links(&engine, id, &self.queue);
        link_menu_entries(&engine, id, &self.queue);
        if let Some(session) = &spec.session
            && !restore_session(&engine, session)
        {
            engine.load_uri(&url);
        }
        let chooser: Chooser = Rc::default();
        watch_more(&engine, id, &self.queue, &chooser);
        apply_zoom(&engine, self.scale);
        self.engines.retain(|e| e.upgrade().is_some());
        self.engines.push(engine.downgrade());
        let keys = self.keys.clone();
        engine.connect_button_press_event(move |engine, _| {
            keys.focus_page(page_window(engine));
            Propagation::Proceed
        });
        // Runs before WebKit's own key handling: note what the web view takes in.
        let keys = self.keys.clone();
        engine.connect_key_press_event(move |_, e| {
            if shortcut_modifier(e) {
                return Propagation::Stop;
            }
            keys.saw(e, true);
            Propagation::Proceed
        });
        let keys = self.keys.clone();
        engine.connect_key_release_event(move |_, e| {
            if shortcut_modifier(e) {
                return Propagation::Stop;
            }
            keys.saw(e, false);
            Propagation::Proceed
        });
        if let Some(top) = engine.toplevel() {
            let keys = self.keys.clone();
            top.connect_key_press_event(move |_, e| if keys.forward(e, true) { Propagation::Stop } else { Propagation::Proceed });
            let keys = self.keys.clone();
            top.connect_key_release_event(move |_, e| if keys.forward(e, false) { Propagation::Stop } else { Propagation::Proceed });
        }
        Ok(Box::new(WryView {
            id,
            view,
            popups: self.popups.clone(),
            keys: self.keys.clone(),
            bounds: Cell::new(spec.bounds),
            chooser,
            bridge: view_bridge,
        }))
    }

    fn poll(&mut self) -> Vec<(ViewId, Event)> {
        while gtk::events_pending() {
            gtk::main_iteration_do(false);
        }
        self.keys.retry_focus();
        std::mem::take(&mut self.queue.borrow_mut())
    }

    fn focus_host(&self) {
        self.keys.focus_host();
    }

    fn set_shortcuts(&mut self, keystrokes: &[String]) {
        *self.shortcuts.borrow_mut() = keystrokes.iter().cloned().collect();
    }

    fn set_page_bridge(&mut self, bridge: PageBridge) {
        self.bridge = Some(bridge);
    }

    fn set_downloads_dir(&mut self, dir: Option<PathBuf>) {
        *self.downloads.dir.borrow_mut() = dir;
    }

    fn cancel_download(&mut self, id: u64) {
        self.downloads.cancel(id);
    }

    fn request_cookies(&mut self, download: u64, url: &str) -> bool {
        request_cookies(&self.downloads, &self.queue, download, url)
    }

    fn set_scale(&mut self, scale: f64) {
        if (self.scale - scale).abs() < 1e-9 {
            return;
        }
        self.scale = scale;
        for engine in self.engines.iter().filter_map(|e| e.upgrade()) {
            apply_zoom(&engine, scale);
        }
    }
}

struct WryView {
    id: ViewId,
    view: wry::WebView,
    popups: Popups,
    keys: HostKeys,
    bounds: Cell<Rect>,
    chooser: Chooser,
    bridge: ViewBridge,
}

impl WebView for WryView {
    fn evaluate(&self, script: &str, done: crate::ScriptDone) -> bool {
        crate::wry_evaluate(&self.view, script, done)
    }
    fn isolation(&self) -> crate::Isolation {
        crate::Isolation::ScriptWorld
    }
    fn evaluate_isolated(&self, script: &str, done: crate::ScriptDone) -> bool {
        evaluate_in_host_world(&self.view.webview(), script, done)
    }
    fn engine_url(&self) -> Option<String> {
        self.view.webview().uri().map(|u| u.to_string())
    }

    fn id(&self) -> ViewId {
        self.id
    }
    fn choose_files(&self, paths: Option<Vec<PathBuf>>) {
        answer_chooser(&self.chooser, paths);
    }
    fn clear_data(&self) -> Result<()> {
        self.view.clear_all_browsing_data().map_err(backend_err)
    }
    fn session_state(&self) -> Option<Vec<u8>> {
        session_bytes(&self.view.webview())
    }
    fn load_url(&self, url: &str) -> Result<()> {
        self.view.load_url(url).map_err(backend_err)
    }
    fn back(&self) -> Result<()> {
        self.view.webview().go_back();
        Ok(())
    }
    fn forward(&self) -> Result<()> {
        self.view.webview().go_forward();
        Ok(())
    }
    fn reload(&self) -> Result<()> {
        self.view.webview().reload();
        Ok(())
    }
    fn stop(&self) -> Result<()> {
        self.view.webview().stop_loading();
        Ok(())
    }
    fn set_bounds(&self, bounds: Rect) -> Result<()> {
        self.bounds.set(bounds);
        self.view.set_bounds(wry_rect(bounds)).map_err(backend_err)
    }
    fn snapshot(&self) -> Option<crate::Frame> {
        use webkit2gtk::{SnapshotOptions, SnapshotRegion};
        let slot: Rc<RefCell<Option<Option<gtk::cairo::Surface>>>> = Rc::new(RefCell::new(None));
        let out = slot.clone();
        self.view.webview().snapshot(SnapshotRegion::Visible, SnapshotOptions::NONE, gtk::gio::Cancellable::NONE, move |r| {
            *out.borrow_mut() = Some(r.ok());
        });
        // WebKit answers from its own process: run the main loop for the
        // answer, but never hold the shell up for long.
        let until = Instant::now() + Duration::from_millis(300);
        while slot.borrow().is_none() && Instant::now() < until {
            gtk::main_iteration_do(false);
            std::thread::sleep(Duration::from_millis(1));
        }
        let surface = slot.borrow_mut().take()??;
        let image = gtk::cairo::ImageSurface::try_from(surface).ok()?;
        let (width, height, stride) = (image.width().max(0) as usize, image.height().max(0) as usize, image.stride().max(0) as usize);
        if width == 0 || height == 0 {
            return None;
        }
        let mut pixels = Vec::with_capacity(width * height * 4);
        let mut image = image;
        let data = image.data().ok()?;
        for row in 0..height {
            let start = row * stride;
            pixels.extend_from_slice(&data[start..start + width * 4]);
        }
        Some(crate::Frame { width: width as u32, height: height as u32, pixels })
    }
    fn set_visible(&self, visible: bool) -> Result<()> {
        // A background view is never shown.
        let visible = visible && !self.bridge.background;
        self.bridge.set_visible(visible);
        self.view.set_visible(visible).map_err(backend_err)?;
        if visible {
            // Showing the GTK window again sizes it to its default (1x1).
            self.view.set_bounds(wry_rect(self.bounds.get())).map_err(backend_err)?;
        }
        Ok(())
    }
    fn focus(&self) -> Result<()> {
        self.keys.focus_page(page_window(&self.view.webview()));
        self.view.focus().map_err(backend_err)
    }
    fn find(&self, query: &str) -> Result<()> {
        if let Some(find) = self.view.webview().find_controller() {
            let options = FindOptions::CASE_INSENSITIVE | FindOptions::WRAP_AROUND;
            find.search(query, options.bits(), FIND_MAX_MATCHES);
        }
        Ok(())
    }
    fn find_next(&self, forward: bool) -> Result<()> {
        if let Some(find) = self.view.webview().find_controller() {
            if forward {
                find.search_next();
            } else {
                find.search_previous();
            }
        }
        Ok(())
    }
    fn find_clear(&self) -> Result<()> {
        if let Some(find) = self.view.webview().find_controller() {
            find.search_finish();
        }
        Ok(())
    }
    fn terminate(&self) -> Result<()> {
        self.view.webview().terminate_web_process();
        Ok(())
    }
}

pub(crate) use crate::FIND_MAX_MATCHES;

impl Drop for WryView {
    fn drop(&mut self) {
        let _ = self.view.set_visible(false);
        let popups = self.popups.borrow_mut().remove(&self.id).unwrap_or_default();
        for popup in popups {
            // SAFETY: the popup window belongs to this tab, which is closing.
            unsafe { popup.window.destroy() };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SEEN_KEYS, SeenKeys};

    #[test]
    fn a_resent_key_is_recognised_once() {
        let mut seen = SeenKeys::default();
        seen.saw((100, 37, true));
        assert!(!seen.take((100, 37, false)), "the release is another event");
        assert!(!seen.take((101, 37, true)), "a later press is a real key");
        assert!(seen.take((100, 37, true)), "WebKit sending the press back");
        assert!(!seen.take((100, 37, true)), "only once");
    }

    #[test]
    fn only_recent_keys_are_remembered() {
        let mut seen = SeenKeys::default();
        for t in 0..(SEEN_KEYS as u32 + 10) {
            seen.saw((t, 38, true));
        }
        assert!(!seen.take((0, 38, true)));
        assert!(seen.take((SEEN_KEYS as u32 + 9, 38, true)));
    }
}
