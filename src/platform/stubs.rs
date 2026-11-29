//! Types the player mentions on every platform, but only Linux fills in. Windows runs mpv in its
//! own process and window, so none of these ever starts.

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
