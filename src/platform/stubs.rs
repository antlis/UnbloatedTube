//! Types the player mentions on every platform. Only Linux in-process playback fills these in;
//! Windows embeds an external mpv through a child HWND, and other platforms use its own window.

pub struct Host;

impl Host {
    pub fn alive(&self) -> bool {
        false
    }

    pub fn command(&self, _: Vec<String>) {}

    pub fn start(&self, _: Vec<(String, String)>, _: String) -> Result<(), String> {
        Err("mpv can only run in its own window here".into())
    }

    pub fn stop(&self) {}
}

pub struct Inline;

impl Inline {
    pub fn start(_: Vec<(String, String)>, _: &str) -> Result<Self, String> {
        Err("mpv can only run in its own window here".into())
    }
}
