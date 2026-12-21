//! Small, versioned presentation values. The saved format has no recursive
//! references, session state, filenames, deck data or card identities.
use super::board::STEPS;
use eframe::egui::{self, Key};
use mtg_core::game::Step;
use serde::{Deserialize, Serialize};
use std::io;

#[path = "preferences/store.rs"]
pub(crate) mod store;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) enum Pane {
    Players,
    Table,
    Phases,
    Opponent,
    Log,
    Decision,
    Viewer,
    Battlefield,
    Hand,
}

use Pane::*;
const COLUMNS: [Pane; 3] = [Players, Table, Phases];
const RAIL: [Pane; 4] = [Opponent, Log, Decision, Viewer];
const ROWS: [Pane; 2] = [Battlefield, Hand];

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Layout {
    pub columns: [Pane; 3],
    pub rail: [Pane; 4],
    pub rows: [Pane; 2],
    // Integer percentages of the available axis. The other panes share the
    // remainder. Physical minimums depend on the viewport and current font.
    pub rail_width: u8,
    pub phase_width: u8,
    pub log_height: u8,
    pub hand_height: u8,
    pub decision_text: u8,
    pub short_phases: bool,
    pub bold_names: bool,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            columns: COLUMNS,
            rail: RAIL,
            rows: ROWS,
            rail_width: 16,
            phase_width: 10,
            log_height: 16,
            hand_height: 17,
            decision_text: 100,
            short_phases: false,
            bold_names: false,
        }
    }
}
impl Layout {
    pub fn compact() -> Self {
        Self {
            short_phases: true,
            log_height: 12,
            hand_height: 13,
            ..Self::default()
        }
    }
    pub fn large() -> Self {
        Self {
            decision_text: 150,
            rail_width: 26,
            bold_names: true,
            hand_height: 24,
            ..Self::default()
        }
    }
    pub fn slots(&self, pane: Pane) -> &[Pane] {
        match pane {
            Players | Table | Phases => &self.columns,
            Opponent | Log | Decision | Viewer => &self.rail,
            Battlefield | Hand => &self.rows,
        }
    }
    pub fn swap(&mut self, pane: Pane, dest: usize) {
        let group: &mut [Pane] = match pane {
            Players | Table | Phases => &mut self.columns,
            Opponent | Log | Decision | Viewer => &mut self.rail,
            Battlefield | Hand => &mut self.rows,
        };
        let source = group.iter().position(|&p| p == pane).unwrap();
        group.swap(source, dest);
    }
    fn validate(&self) -> Result<(), &'static str> {
        // Fixed-length sibling permutations make cycles unrepresentable.
        if !COLUMNS
            .into_iter()
            .chain(RAIL)
            .chain(ROWS)
            .all(|p| self.slots(p).contains(&p))
        {
            return Err("Each board area must occur exactly once in its own group.");
        }
        if !(12..=35).contains(&self.rail_width)
            || !(9..=22).contains(&self.phase_width)
            || !(10..=30).contains(&self.log_height)
            || !(12..=36).contains(&self.hand_height)
            || !matches!(self.decision_text, 100 | 125 | 150)
        {
            return Err("Unsupported board sizes or decision text scale.");
        }
        Ok(())
    }
}

#[derive(Default, Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) enum Motion {
    Off,
    Reduced,
    #[default]
    Normal,
}

/// The v1 arrays follow the fixed phase rail order. No armed state is saved.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Stops {
    pub own: [bool; STEPS.len()],
    pub opponent: [bool; STEPS.len()],
}

impl Stops {
    fn empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn blocks(self, own: bool, step: Step) -> bool {
        STEPS
            .iter()
            .position(|&s| s == step)
            .is_none_or(|i| if own { self.own[i] } else { self.opponent[i] })
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Preferences {
    version: u8,
    pub live: Layout,
    pub replay: Layout,
    pub motion: Motion,
    pub zones: char,
    pub log: char,
    pub decisions: char,
    #[serde(default, skip_serializing_if = "Stops::empty")]
    pub stops: Stops,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            version: 1,
            live: Layout::default(),
            replay: Layout::default(),
            motion: Motion::default(),
            zones: 'Z',
            log: 'L',
            decisions: 'D',
            stops: Stops::default(),
        }
    }
}
impl Preferences {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.version != 1 {
            return Err("Unsupported settings version.");
        }
        self.live.validate()?;
        self.replay.validate()?;
        if ![self.zones, self.log, self.decisions]
            .iter()
            .all(char::is_ascii_uppercase)
        {
            return Err("Use a single letter A–Z. Numbers and navigation keys are reserved.");
        }
        if self.zones == self.log || self.log == self.decisions || self.zones == self.decisions {
            return Err("Shortcut conflict. Choose a different letter for each action.");
        }
        Ok(())
    }

    pub fn decode(bytes: &[u8]) -> io::Result<Self> {
        if bytes.len() > store::LIMIT {
            return Err(io::Error::other("Settings file is too large."));
        }
        let next: Self = serde_json::from_slice(bytes)?;
        next.validate().map_err(io::Error::other)?;
        Ok(next)
    }

    pub fn applied(ctx: &egui::Context) -> Self {
        ctx.data(|d| d.get_temp(egui::Id::unique("desktop-preferences")))
            .unwrap_or_default()
    }

    pub fn install(self, ctx: &egui::Context) {
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique("desktop-preferences"), self));
        ctx.global_style_mut(|s| motion(s, self.motion));
        ctx.request_repaint();
    }
}

pub fn motion(style: &mut egui::Style, level: Motion) {
    let normal = level == Motion::Normal;
    style.animation_time = if normal { 0.12 } else { 0. };
    style.scroll_animation = if normal {
        Default::default()
    } else {
        egui::style::ScrollAnimation::none()
    };
    style.visuals.image_loading_spinners = level != Motion::Off;
}

/// Read-only panel shortcuts never claim a held key or an edit operation.
pub fn shortcut(ctx: &egui::Context, letter: char) -> bool {
    Key::from_name(&letter.to_string()).is_some_and(|key| take_key(ctx, key))
}

pub fn take_key(ctx: &egui::Context, key: Key) -> bool {
    if ctx.text_edit_focused()
        || egui::Popup::is_any_open(ctx)
        || ctx.memory(|m| m.top_modal_layer().is_some())
    {
        return false;
    }
    ctx.input_mut(|input| {
        let fresh = input.events.iter().any(|event| {
            matches!(event,
            egui::Event::Key { key: pressed, pressed: true, repeat: false, modifiers, .. }
                if *pressed == key && modifiers.is_none())
        });
        fresh && input.consume_key(egui::Modifiers::NONE, key)
    })
}
