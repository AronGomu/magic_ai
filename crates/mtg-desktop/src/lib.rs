//! Verified replay and live-session presentation, independent of engine rules.
#[cfg(feature = "gui")]
pub mod client;
#[cfg(feature = "gui")]
pub mod decisions;
pub mod live;
#[cfg(feature = "gui")]
pub mod play;
pub mod replay;
pub mod selection;
#[cfg(feature = "gui")]
pub mod ui;
pub mod worker_process;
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
