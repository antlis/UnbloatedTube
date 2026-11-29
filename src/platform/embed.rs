//! X11 child window inside unbloatedtube's own window that mpv renders into (`mpv --wid`).
//! gpui doesn't expose its X11 window id, so we find it via the WM's _NET_CLIENT_LIST + _NET_WM_PID.
//! On Windows mpv has its own window; the embed is a no-op there.

#[cfg(target_os = "linux")]
use x11rb::connection::Connection;
#[cfg(target_os = "linux")]
use x11rb::protocol::xproto::{
    AtomEnum, ConfigureWindowAux, ConnectionExt, CreateWindowAux, EventMask, WindowClass,
};
#[cfg(target_os = "linux")]
use x11rb::rust_connection::RustConnection;

#[cfg(target_os = "linux")]
pub struct X11Video {
    conn: RustConnection,
    child: u32,
    mapped: bool,
    /// What `set_visible` last asked for; the window is shown only if it also has room.
    wanted: bool,
    /// The video area is too small to show anything (the player pane was dragged away).
    collapsed: bool,
    rect: (i32, i32, u32, u32),
}

#[cfg(target_os = "linux")]
impl X11Video {
    /// None on Wayland or if our top-level window can't be found yet.
    fn new() -> Option<Self> {
        let (conn, screen) = x11rb::connect(None).ok()?;
        let scr = &conn.setup().roots[screen];
        let (root, depth, visual, colormap) = (scr.root, scr.root_depth, scr.root_visual, scr.default_colormap);
        let parent = find_own_window(&conn, root)?;
        let child = conn.generate_id().ok()?;
        conn.create_window(
            // gpui's window is 32-bit ARGB; mpv draws black into such a child, so use the plain screen visual.
            depth,
            child,
            parent,
            0,
            0,
            16,
            9,
            0,
            WindowClass::INPUT_OUTPUT,
            visual,
            &CreateWindowAux::new().background_pixel(0).border_pixel(0).colormap(colormap).event_mask(EventMask::NO_EVENT),
        )
        .ok()?
        .check()
        .map_err(|e| eprintln!("unbloatedtube: creating video window failed: {e}"))
        .ok()?;
        Some(Self { conn, child, mapped: false, wanted: false, collapsed: false, rect: (0, 0, 16, 9) })
    }

    fn id(&self) -> u32 {
        self.child
    }

    /// Position in device pixels relative to unbloatedtube's window.
    fn place(&mut self, x: i32, y: i32, w: u32, h: u32) {
        let collapsed = w < 40 || h < 40;
        if collapsed != self.collapsed {
            self.collapsed = collapsed;
            self.apply();
        }
        if self.rect == (x, y, w, h) || collapsed {
            return;
        }
        self.rect = (x, y, w, h);
        let aux = ConfigureWindowAux::new().x(x).y(y).width(w).height(h);
        let _ = self.conn.configure_window(self.child, &aux);
        let _ = self.conn.flush();
    }

    /// Where the video area starts, in device pixels relative to the app's window.
    fn origin(&self) -> (i32, i32) {
        (self.rect.0, self.rect.1)
    }

    fn set_visible(&mut self, visible: bool) {
        self.wanted = visible;
        self.apply();
    }

    fn apply(&mut self) {
        let show = self.wanted && !self.collapsed;
        if self.mapped == show {
            return;
        }
        self.mapped = show;
        let _ = if show { self.conn.map_window(self.child) } else { self.conn.unmap_window(self.child) };
        let _ = self.conn.flush();
    }
}

#[cfg(target_os = "linux")]
fn find_own_window(conn: &RustConnection, root: u32) -> Option<u32> {
    let atom = |name: &[u8]| Some(conn.intern_atom(false, name).ok()?.reply().ok()?.atom);
    let (client_list, pid_atom) = (atom(b"_NET_CLIENT_LIST")?, atom(b"_NET_WM_PID")?);
    let clients = conn.get_property(false, root, client_list, AtomEnum::WINDOW, 0, 4096).ok()?.reply().ok()?;
    let pid = std::process::id();
    clients.value32()?.find(|&w| {
        conn.get_property(false, w, pid_atom, AtomEnum::CARDINAL, 0, 1)
            .ok()
            .and_then(|c| c.reply().ok())
            .and_then(|r| r.value32()?.next())
            == Some(pid)
    })
}

/// Where the video goes: an X11 child window under Linux, a Wayland subsurface there when
/// available, or mpv's own window on systems without an embed.
pub enum Embed {
    #[cfg(target_os = "linux")]
    X11(X11Video),
    #[cfg(target_os = "linux")]
    Wayland(crate::platform::embed_wayland::WaylandVideo),
    #[cfg(not(target_os = "linux"))]
    OwnWindow,
}

/// The app's own window, for the Wayland video surface (see `embed_wayland`): the `wl_display` and
/// `wl_surface` pointers, as numbers. Set once, when the window exists.
#[cfg(target_os = "linux")]
static WAYLAND_WINDOW: std::sync::OnceLock<(usize, usize)> = std::sync::OnceLock::new();

#[cfg(target_os = "linux")]
pub fn set_window(window: &gpui::Window) {
    use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};
    // gpui 0.2.2 doesn't implement HasWindowHandle for X11 (panics with "not implemented").
    // Use catch_unwind to handle the panic gracefully; on X11 we use a different approach
    // (finding the window via _NET_CLIENT_LIST in X11Video::new).
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        (HasWindowHandle::window_handle(window), HasDisplayHandle::display_handle(window))
    }));
    let (w, d) = match result {
        Ok((Ok(w), Ok(d))) => (w, d),
        _ => return,
    };
    if let (RawWindowHandle::Wayland(w), RawDisplayHandle::Wayland(d)) = (w.as_raw(), d.as_raw()) {
        let _ = WAYLAND_WINDOW.set((d.display.as_ptr() as usize, w.surface.as_ptr() as usize));
    }
}

#[cfg(not(target_os = "linux"))]
pub fn set_window(_: &gpui::Window) {}

#[cfg_attr(not(target_os = "linux"), allow(unused_variables))]
impl Embed {
    /// None if there is no window to put the video in yet (X11: not in the window manager's list).
    pub fn new() -> Option<Self> {
        #[cfg(target_os = "linux")]
        {
            if let Some(x) = X11Video::new() {
                return Some(Self::X11(x));
            }
            // Under Wayland the app plays the video itself, with libmpv, into a subsurface (see
            // `embed_wayland`). Without libmpv or EGL it says so once and mpv opens its own window.
            static FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            let &(display, surface) = WAYLAND_WINDOW.get()?;
            if FAILED.load(std::sync::atomic::Ordering::Relaxed) {
                return None;
            }
            let video = crate::platform::libmpv::LibMpv::load()
                .map_err(|e| eprintln!("unbloatedtube: the video can't play inside the window under Wayland ({e}); mpv opens its own window"))
                .ok()
                .and_then(|_| crate::platform::embed_wayland::WaylandVideo::new(display, surface));
            if video.is_none() {
                FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            video.map(Self::Wayland)
        }
        #[cfg(not(target_os = "linux"))]
        Some(Self::OwnWindow)
    }

    /// The X11 window for `mpv --wid`; None when mpv has its own window.
    pub fn id(&self) -> Option<u32> {
        match self {
            #[cfg(target_os = "linux")]
            Self::X11(x) => Some(x.id()),
            #[cfg(target_os = "linux")]
            Self::Wayland(_) => None,
            #[cfg(not(target_os = "linux"))]
            Self::OwnWindow => None,
        }
    }

    /// Where to start mpv in this process (Wayland); None when mpv draws into an X11 window.
    pub fn host(&self) -> Option<std::sync::Arc<crate::platform::Host>> {
        match self {
            #[cfg(target_os = "linux")]
            Self::X11(_) => None,
            #[cfg(target_os = "linux")]
            Self::Wayland(v) => Some(v.host()),
            #[cfg(not(target_os = "linux"))]
            Self::OwnWindow => None,
        }
    }

    /// Position in device pixels relative to the app's window; `scale` is the window's scale factor.
    pub fn place(&mut self, x: i32, y: i32, w: u32, h: u32, scale: f32) {
        match self {
            #[cfg(target_os = "linux")]
            Self::X11(v) => v.place(x, y, w, h),
            #[cfg(target_os = "linux")]
            Self::Wayland(v) => v.place(x, y, w, h, scale),
            #[cfg(not(target_os = "linux"))]
            Self::OwnWindow => {}
        }
    }

    /// A pointer position in the window (logical pixels) as a position in the video: what the
    /// player passes to an mpv without a window of its own.
    pub fn video_point(&self, x: f32, y: f32, scale: f32) -> (i32, i32) {
        match self {
            #[cfg(target_os = "linux")]
            Self::X11(v) => ((x * scale).round() as i32 - v.origin().0, (y * scale).round() as i32 - v.origin().1),
            #[cfg(target_os = "linux")]
            Self::Wayland(v) => v.video_point(x, y, scale),
            #[cfg(not(target_os = "linux"))]
            Self::OwnWindow => (0, 0),
        }
    }

    pub fn origin(&self) -> (i32, i32) {
        match self {
            #[cfg(target_os = "linux")]
            Self::X11(v) => v.origin(),
            #[cfg(target_os = "linux")]
            Self::Wayland(v) => v.origin(),
            #[cfg(not(target_os = "linux"))]
            Self::OwnWindow => (0, 0),
        }
    }

    pub fn set_visible(&mut self, visible: bool) {
        match self {
            #[cfg(target_os = "linux")]
            Self::X11(v) => v.set_visible(visible),
            #[cfg(target_os = "linux")]
            Self::Wayland(v) => v.set_visible(visible),
            #[cfg(not(target_os = "linux"))]
            Self::OwnWindow => {}
        }
    }
}
