//! X11 child window inside gputube's own window that mpv renders into (`mpv --wid`).
//! gpui doesn't expose its X11 window id, so we find it via the WM's _NET_CLIENT_LIST + _NET_WM_PID.
//! On Windows mpv draws into a child HWND of gpui's window (`mpv --wid`).

#[cfg(target_os = "linux")]
use x11rb::connection::Connection;
#[cfg(target_os = "linux")]
use x11rb::protocol::xproto::{
    AtomEnum, ConfigureWindowAux, ConnectionExt, CreateWindowAux, EventMask, WindowClass,
};
#[cfg(target_os = "linux")]
use x11rb::rust_connection::RustConnection;

#[cfg(windows)]
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    System::LibraryLoader::GetModuleHandleW,
    UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, HWND_TOP, RegisterClassExW, SetWindowPos,
        ShowWindow, WNDCLASSEXW, SW_HIDE, SW_SHOWNA, SWP_NOACTIVATE, SWP_NOZORDER,
        WM_ERASEBKGND, WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS,
    },
};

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
        .map_err(|e| eprintln!("gputube: creating video window failed: {e}"))
        .ok()?;
        Some(Self { conn, child, mapped: false, wanted: false, collapsed: false, rect: (0, 0, 16, 9) })
    }

    fn id(&self) -> u32 {
        self.child
    }

    /// Position in device pixels relative to gputube's window.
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

#[cfg(windows)]
const VIDEO_CLASS: &[u16] = &[71, 80, 85, 84, 117, 98, 101, 86, 105, 100, 101, 111, 0]; // "GPUTubeVideo\0"
#[cfg(windows)]
static PARENT_HWND: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
#[cfg(windows)]
static CLASS_OK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

#[cfg(windows)]
unsafe extern "system" fn video_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_ERASEBKGND {
        1
    } else {
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }
}

/// A Win32 child window over the player pane; mpv draws into it through `--wid`.
#[cfg(windows)]
pub struct Win32Video {
    child: usize,
    shown: bool,
    wanted: bool,
    placed: bool,
    collapsed: bool,
    rect: (i32, i32, u32, u32),
}

#[cfg(windows)]
impl Win32Video {
    fn new() -> Option<Self> {
        let parent = *PARENT_HWND.get()?;
        let ok = *CLASS_OK.get_or_init(|| unsafe {
            let module = GetModuleHandleW(std::ptr::null());
            if module.is_null() {
                return false;
            }
            let mut class: WNDCLASSEXW = std::mem::zeroed();
            class.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
            class.lpfnWndProc = Some(video_proc);
            class.hInstance = module;
            class.lpszClassName = VIDEO_CLASS.as_ptr();
            RegisterClassExW(&class) != 0
        });
        if !ok {
            return None;
        }
        let child = unsafe {
            CreateWindowExW(
                0,
                VIDEO_CLASS.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_CLIPSIBLINGS | WS_CLIPCHILDREN,
                0,
                0,
                16,
                9,
                parent as HWND,
                std::ptr::null_mut(),
                GetModuleHandleW(std::ptr::null()),
                std::ptr::null(),
            )
        };
        if child.is_null() {
            return None;
        }
        Some(Self { child: child as usize, shown: false, wanted: false, placed: false, collapsed: false, rect: (0, 0, 16, 9) })
    }

    fn hwnd(&self) -> HWND {
        self.child as HWND
    }

    // shortcut: mpv's --wid takes a uint32_t HWND; Windows user handles fit today,
    // upgrade to libmpv's render API if a handle ever needs all 64 bits.
    fn id(&self) -> u32 {
        self.child as u32
    }

    fn place(&mut self, x: i32, y: i32, w: u32, h: u32) {
        let collapsed = w < 40 || h < 40;
        if !collapsed && !self.placed {
            self.placed = true;
            self.apply();
        }
        if collapsed != self.collapsed {
            self.collapsed = collapsed;
            self.apply();
        }
        if self.rect == (x, y, w, h) || collapsed {
            return;
        }
        self.rect = (x, y, w, h);
        unsafe {
            SetWindowPos(self.hwnd(), HWND_TOP, x, y, w as i32, h as i32, SWP_NOACTIVATE | SWP_NOZORDER);
        }
    }

    fn set_visible(&mut self, visible: bool) {
        self.wanted = visible;
        self.apply();
    }

    fn apply(&mut self) {
        let show = self.wanted && self.placed && !self.collapsed;
        if self.shown == show {
            return;
        }
        self.shown = show;
        unsafe {
            ShowWindow(self.hwnd(), if show { SW_SHOWNA } else { SW_HIDE });
        }
    }

    fn origin(&self) -> (i32, i32) {
        (self.rect.0, self.rect.1)
    }
}

#[cfg(windows)]
impl Drop for Win32Video {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd());
        }
    }
}

/// Where the video goes: an X11 child window under Linux, a Wayland subsurface there when
/// available, a Win32 child window on Windows, or mpv's own window elsewhere.
pub enum Embed {
    #[cfg(target_os = "linux")]
    X11(X11Video),
    #[cfg(target_os = "linux")]
    Wayland(crate::platform::embed_wayland::WaylandVideo),
    #[cfg(windows)]
    Win32(Win32Video),
    #[cfg(not(any(target_os = "linux", windows)))]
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

#[cfg(windows)]
pub fn set_window(window: &gpui::Window) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    if let Ok(handle) = HasWindowHandle::window_handle(window) {
        if let RawWindowHandle::Win32(h) = handle.as_raw() {
            let _ = PARENT_HWND.set(h.hwnd.get() as usize);
        }
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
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
                .map_err(|e| eprintln!("gputube: the video can't play inside the window under Wayland ({e}); mpv opens its own window"))
                .ok()
                .and_then(|_| crate::platform::embed_wayland::WaylandVideo::new(display, surface));
            if video.is_none() {
                FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            video.map(Self::Wayland)
        }
        #[cfg(windows)]
        {
            return Win32Video::new().map(Self::Win32);
        }
        #[cfg(not(any(target_os = "linux", windows)))]
        Some(Self::OwnWindow)
    }

    /// The window for `mpv --wid`; None when mpv has its own window.
    pub fn id(&self) -> Option<u32> {
        match self {
            #[cfg(target_os = "linux")]
            Self::X11(x) => Some(x.id()),
            #[cfg(target_os = "linux")]
            Self::Wayland(_) => None,
            #[cfg(windows)]
            Self::Win32(v) => Some(v.id()),
            #[cfg(not(any(target_os = "linux", windows)))]
            Self::OwnWindow => None,
        }
    }

    /// Where to start mpv in this process (Wayland); None when mpv draws into a child window.
    pub fn host(&self) -> Option<std::sync::Arc<crate::platform::Host>> {
        match self {
            #[cfg(target_os = "linux")]
            Self::X11(_) => None,
            #[cfg(target_os = "linux")]
            Self::Wayland(v) => Some(v.host()),
            #[cfg(windows)]
            Self::Win32(_) => None,
            #[cfg(not(any(target_os = "linux", windows)))]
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
            #[cfg(windows)]
            Self::Win32(v) => v.place(x, y, w, h),
            #[cfg(not(any(target_os = "linux", windows)))]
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
            #[cfg(windows)]
            Self::Win32(v) => ((x * scale).round() as i32 - v.origin().0, (y * scale).round() as i32 - v.origin().1),
            #[cfg(not(any(target_os = "linux", windows)))]
            Self::OwnWindow => (0, 0),
        }
    }

    pub fn origin(&self) -> (i32, i32) {
        match self {
            #[cfg(target_os = "linux")]
            Self::X11(v) => v.origin(),
            #[cfg(target_os = "linux")]
            Self::Wayland(v) => v.origin(),
            #[cfg(windows)]
            Self::Win32(v) => v.origin(),
            #[cfg(not(any(target_os = "linux", windows)))]
            Self::OwnWindow => (0, 0),
        }
    }

    pub fn set_visible(&mut self, visible: bool) {
        match self {
            #[cfg(target_os = "linux")]
            Self::X11(v) => v.set_visible(visible),
            #[cfg(target_os = "linux")]
            Self::Wayland(v) => v.set_visible(visible),
            #[cfg(windows)]
            Self::Win32(v) => v.set_visible(visible),
            #[cfg(not(any(target_os = "linux", windows)))]
            Self::OwnWindow => {}
        }
    }
}
