//! Local deck documents, verified replay and live-session presentation, independent of engine rules.
// Live integration fixtures also compile selection.rs in an external test crate.
extern crate self as mtg_desktop;
#[cfg(feature = "gui")]
mod card_detail;
#[cfg(feature = "gui")]
pub mod client;
#[cfg(feature = "gui")]
pub mod decisions;
pub mod deck_document;
pub mod live;
#[cfg(feature = "gui")]
pub mod play;
pub mod replay;
mod screen_contracts;
pub mod selection;
#[cfg(feature = "gui")]
pub mod ui;
pub mod worker_process;

/// Identity probe shared by desktop entry points, before creating windows or IPC.
pub fn print_version() {
    println!(
        "Magic AI {} (source {}, worker {})",
        env!("CARGO_PKG_VERSION"),
        worker_process::PACKAGE_SOURCE,
        worker_process::protocol_identity()
    );
}

pub fn version_requested() -> bool {
    std::env::args_os().skip(1).eq(["--version"])
}
use mtg_core::{Observation, Player, State};
use mtg_replay::{Recording, playback};
pub struct ReplayModel {
    states: Vec<State>,
    cursor: usize,
}
impl ReplayModel {
    pub fn load(recording: &Recording) -> Result<Self, String> {
        Ok(Self {
            states: playback(recording)?,
            cursor: 0,
        })
    }
    pub fn seek(&mut self, index: usize) -> Result<(), String> {
        if index >= self.states.len() {
            return Err("checkpoint out of bounds".into());
        }
        self.cursor = index;
        Ok(())
    }
    pub fn observation(&self, actor: Player) -> Observation {
        self.states[self.cursor].observe(actor)
    }
    pub fn inspector(&self) -> &State {
        &self.states[self.cursor]
    }
    pub fn checkpoint_count(&self) -> usize {
        self.states.len()
    }
}
