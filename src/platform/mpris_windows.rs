//! Media keys have no cross-platform equivalent here yet; Windows keeps the same shape so the
//! player loop needs no special case.

use crate::backend::cli::Command;

#[derive(Clone, Default, PartialEq)]
pub struct Snapshot {
    pub status: &'static str,
    pub id: String,
    pub title: String,
    pub channel: String,
    pub url: String,
    pub art: String,
    pub duration: f64,
}

pub struct Mpris;

impl Mpris {
    pub fn start() -> Self {
        Self
    }

    pub fn update(&self, _: Snapshot, _: f64) {}

    pub fn commands(&self) -> Vec<Command> {
        Vec::new()
    }
}
