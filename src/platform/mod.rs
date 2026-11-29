//! The operating system's side of the app: the video surface mpv draws into, media keys, local
//! sockets, process control, files only the user can read, opening links, the default browser.
//!
//! Linux has the full implementation (X11/Wayland embed, D-Bus media keys). Windows uses mpv's own
//! window, named pipes for its IPC and no media-key bus; everything outside this module stays the
//! same.

pub(crate) mod desktop;
pub(crate) mod embed;
#[cfg(target_os = "linux")]
pub(crate) mod embed_wayland;
pub(crate) mod fs;
pub(crate) mod ipc;
#[cfg(target_os = "linux")]
pub(crate) mod libmpv;
#[cfg(target_os = "linux")]
pub(crate) mod mpris;
#[cfg(not(target_os = "linux"))]
pub(crate) mod mpris_windows;
#[cfg(not(target_os = "linux"))]
pub(crate) use mpris_windows as mpris;
#[cfg(not(target_os = "linux"))]
pub(crate) mod stubs;
pub(crate) mod paths;
pub(crate) mod process;

#[cfg(target_os = "linux")]
pub(crate) use embed_wayland::Host;
#[cfg(not(target_os = "linux"))]
pub(crate) use stubs::Host;
#[cfg(target_os = "linux")]
pub(crate) use libmpv::Inline;
#[cfg(not(target_os = "linux"))]
pub(crate) use stubs::Inline;
