//! A bounded journal of observations. It never accepts a worker Update, an
//! inspection frame or a recording. It cannot fill in coalesced decisions.
use super::{
    ACCENT, Board, Frame, MINT, Mode, Player, Position, RichText, Ui, View, Zone, action_label,
    phase, player,
};
use crate::replay::Replay;
use mtg_core::ObjectId;
use std::collections::{HashMap, VecDeque};

const LIMIT: usize = 96;

#[derive(Default)]
pub(crate) struct History {
    scope: Option<(u32, Player)>,
    last: Option<u64>,
    entries: VecDeque<Entry>,
    truncated: bool,
    missed: bool,
    // Keep only currently visible ids. Equal timestamps retain observation order.
    seen: HashMap<u64, (Zone, u64)>,
    scratch: HashMap<u64, (Zone, u64)>,
}

#[derive(Debug, PartialEq, Eq)]
struct Entry {
    at: u64,
    turn: Option<u32>,
    kind: Kind,
    text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Turn,
    Reveal,
    Change,
    Decision,
    Gap,
}

#[derive(Default)]
pub(super) struct Filter {
    search: super::Search,
    scope: Scope,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Scope {
    #[default]
    Game,
    Turn,
    Reveals,
}

impl History {
    /// Returns whether a pinned zone still belongs to this viewer and game.
    pub(crate) fn live(
        &mut self,
        human: Player,
        before: Option<&Frame>,
        after: Option<&Frame>,
        skipped: bool,
    ) -> bool {
        let Some((frame, view)) = after
            .and_then(|f| f.game.as_ref().map(|v| (f, v)))
            .filter(|(f, v)| f.match_view.actor == human && v.state.actor == human)
        else {
            *self = Self::default();
            return false;
        };
        let scope = (frame.match_view.completed_games + 1, human);
        let same = self.scope == Some(scope);
        if !same {
            self.scope = Some(scope);
            self.last = None;
            self.entries.clear();
            self.truncated = false;
            self.missed = false;
            self.seen.clear();
            self.scratch.clear();
        }
        let rev = frame.revision;
        if skipped {
            self.missed = true;
        }
        if self.last.is_none_or(|last| rev > last) {
            if let Some(last) = self.last
                && rev > last.saturating_add(1)
            {
                self.missed = true;
                self.add(
                    view,
                    rev,
                    Kind::Gap,
                    match rev - last - 1 {
                        1 => "Gap · 1 unseen revision".into(),
                        n => format!("Gap · {n} unseen revisions"),
                    },
                );
            }
            let previous = before.filter(|_| same).and_then(|f| f.game.as_ref());
            self.observe(previous, view, rev, 0);
        }
        same
    }

    pub(crate) fn rebuild(&mut self, replay: &Replay, position: Position, viewer: Player) {
        let Position::Game { number, checkpoint } = position else {
            return;
        };
        let scope = Some((number, viewer));
        if self.scope == scope && self.last == Some(checkpoint as u64) {
            return;
        }
        let window_start = (checkpoint + 1).saturating_sub(LIMIT);
        if self.scope == scope && checkpoint > 0 && self.last == Some((checkpoint - 1) as u64) {
            let mut step = replay.recent_observations(2);
            if let (Some((prev_i, prev_view, _)), Some((curr_i, curr_view, decision))) =
                (step.next(), step.next())
                && prev_i == checkpoint - 1
                && curr_i == checkpoint
            {
                if checkpoint >= LIMIT {
                    self.truncated = true;
                }
                if let Some(d) = decision {
                    self.add(
                        curr_view,
                        curr_i as u64,
                        Kind::Decision,
                        format!(
                            "{} · {}",
                            player(d.actor),
                            d.action.map(action_label).unwrap_or("private choice")
                        ),
                    );
                }
                self.observe(
                    Some(prev_view),
                    curr_view,
                    curr_i as u64,
                    window_start as u64,
                );
                if window_start == 0
                    || self
                        .entries
                        .front()
                        .is_none_or(|e| e.at > window_start as u64)
                {
                    return;
                }
            }
        }
        self.rebuild_full(replay, scope, checkpoint, window_start);
    }

    fn rebuild_full(
        &mut self,
        replay: &Replay,
        scope: Option<(u32, Player)>,
        checkpoint: usize,
        window_start: usize,
    ) {
        self.scope = scope;
        self.last = None;
        self.entries.clear();
        self.truncated = checkpoint >= LIMIT;
        self.missed = false;
        self.seen.clear();
        self.scratch.clear();
        let mut previous = None;
        for (i, view, decision) in replay.recent_observations(LIMIT) {
            if let Some(d) = decision {
                self.add(
                    view,
                    i as u64,
                    Kind::Decision,
                    format!(
                        "{} · {}",
                        player(d.actor),
                        d.action.map(action_label).unwrap_or("private choice")
                    ),
                );
            }
            self.observe(previous, view, i as u64, window_start as u64);
            previous = Some(view);
        }
    }

    fn add(&mut self, view: &View, at: u64, kind: Kind, text: String) {
        if self.entries.len() == LIMIT {
            self.entries.pop_front();
            self.truncated = true;
        }
        self.entries.push_back(Entry {
            at,
            turn: view.turn.as_ref().map(|t| t.number),
            kind,
            text,
        });
    }

    pub(super) fn seen(&self, id: ObjectId) -> Option<u64> {
        self.seen.get(&id.0).map(|(_, at)| *at)
    }

    fn observe(&mut self, previous: Option<&View>, view: &View, at: u64, min_stamp: u64) {
        self.last = Some(at);
        let state = &view.state;
        self.scratch.clear();
        let needed = state.public_objects.len() + state.own_hand.len() + view.revealed_hand.len();
        if self.scratch.capacity() < needed {
            self.scratch.reserve(needed - self.scratch.capacity());
        }
        for object in state
            .public_objects
            .iter()
            .chain(&state.own_hand)
            .chain(&view.revealed_hand)
        {
            let since = self
                .seen
                .get(&object.id.0)
                .filter(|(zone, _)| *zone == object.zone)
                .map_or(at, |(_, stamp)| (*stamp).max(min_stamp));
            self.scratch.insert(object.id.0, (object.zone, since));
        }
        std::mem::swap(&mut self.seen, &mut self.scratch);
        let step = |v: &View| v.turn.as_ref().map(|t| (t.number, t.active, t.step));
        if previous.is_none_or(|old| step(old) != step(view)) {
            let title = step(view).map_or_else(
                || "Opening hands".to_owned(),
                |(n, seat, s)| format!("Turn {n} · {} · {}", player(seat), phase(s)),
            );
            self.add(view, at, Kind::Turn, title);
        }
        if let Some(old) = previous {
            for p in [Player::One, Player::Two] {
                let i = p.index();
                let a = &old.state;
                for (field, was, now) in [
                    ("life", i64::from(a.life[i]), i64::from(state.life[i])),
                    ("hand", a.hand_sizes[i] as i64, state.hand_sizes[i] as i64),
                    (
                        "library",
                        a.library_sizes[i] as i64,
                        state.library_sizes[i] as i64,
                    ),
                ] {
                    if was != now {
                        self.add(
                            view,
                            at,
                            Kind::Change,
                            format!("{} · {field} {was} to {now}", player(p)),
                        );
                    }
                }
            }
            if old.stack.len() != view.stack.len() {
                self.add(
                    view,
                    at,
                    Kind::Change,
                    format!("Stack depth · {} to {}", old.stack.len(), view.stack.len()),
                );
            }
            // These are past sightings in public zones. Don't attempt to match
            // departures to appearances or look up a historical id in a new view.
            for c in &state.public_objects {
                let place = match c.zone {
                    Zone::Stack => "on the stack",
                    Zone::Battlefield => "on the battlefield",
                    Zone::Graveyard => "in a graveyard",
                    Zone::Exile => "in exile",
                    Zone::Hand | Zone::Library => continue,
                };
                if self.seen(c.id) == Some(at) {
                    self.add(view, at, Kind::Change, format!("Seen {place} · {}", c.card));
                }
            }
        }
        if let Some(name) = &view.named_card {
            self.add(view, at, Kind::Change, format!("Named · {name}"));
        }
        for card in &view.revealed_cards {
            self.add(view, at, Kind::Reveal, format!("Revealed · {card}"));
        }
        if !view.revealed_hand.is_empty()
            && previous.is_none_or(|v| v.revealed_hand != view.revealed_hand)
        {
            self.add(
                view,
                at,
                Kind::Reveal,
                format!("Hand reveal · {} visible", view.revealed_hand.len()),
            );
        }
    }
}

impl Board<'_> {
    pub(super) fn activity(&self, ui: &mut Ui, filter: Option<&mut Filter>) {
        let live = matches!(self.mode, Mode::Live { .. });
        let Some(history) = self
            .history
            .filter(|h| h.scope == Some((self.number, self.view.state.actor)))
        else {
            ui.small("Recent visible changes");
            if let Some(actor) = self.actor {
                let title = match self.mode {
                    Mode::Live { title, .. } => title,
                    Mode::Replay(..) => "Recorded choice",
                    Mode::Preview => "Preview",
                };
                ui.label(format!("{title} · {}", player(actor)));
            }
            ui.weak("No visible changes yet.");
            return;
        };
        ui.label(
            RichText::new("Recent visible changes")
                .color(ACCENT)
                .strong(),
        );
        if history.missed {
            ui.colored_label(ACCENT, "Some live updates were skipped.");
        }
        if let Some(filter) = filter {
            ui.small(format!(
                "Game {} · {} · Newest first",
                self.number,
                player(self.view.state.actor)
            ));
            if live && !history.missed {
                ui.weak("Live updates may be combined. This log can have gaps.");
            }
            ui.weak("Reveals describe past sightings only.");
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut filter.scope, Scope::Game, "Game");
                ui.selectable_value(&mut filter.scope, Scope::Turn, "This turn");
                ui.selectable_value(&mut filter.scope, Scope::Reveals, "Reveals");
            });
            filter.search.show(ui, "Search log");
            super::page(ui);
            let query = filter.search.query();
            ui.separator();
            let turn = self.view.turn.as_ref().map(|t| t.number);
            let mut shown = 0;
            for entry in history.entries.iter().rev().filter(|e| {
                (match filter.scope {
                    Scope::Game => true,
                    Scope::Turn => e.turn == turn,
                    Scope::Reveals => e.kind == Kind::Reveal,
                }) && e.text.to_lowercase().contains(&query)
            }) {
                let unit = if live { "Revision" } else { "Checkpoint" };
                ui.horizontal_wrapped(|ui| {
                    ui.weak(format!("{unit} {}", entry.at));
                    if matches!(entry.kind, Kind::Turn | Kind::Gap) {
                        ui.colored_label(MINT, &entry.text);
                    } else {
                        ui.label(&entry.text);
                    }
                });
                shown += 1;
            }
            if shown == 0 {
                ui.weak("No visible changes match these filters.");
            }
            if history.truncated {
                ui.weak("Older events are outside the recent history.");
            }
        } else {
            for entry in history.entries.iter().rev().take(2) {
                ui.label(&entry.text);
            }
            if let Mode::Live { title, .. } = self.mode
                && let Some(actor) = self.actor
            {
                ui.weak(format!("{title} · {}", player(actor)));
            }
            ui.weak(format!("{} waiting on the stack", self.view.stack.len()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mtg_core::game::{Action, Game, Progress, Setup, SetupObject, TurnPrompt};
    use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

    fn multi_turn_replay(min_checkpoints: usize) -> Replay {
        let defs = mtg_cards::turn_scenario_definitions();
        let mut objects = Vec::new();
        for i in 0..8 {
            objects.push(SetupObject {
                card: "Grizzly Bears".into(),
                owner: if i % 2 == 0 { Player::One } else { Player::Two },
                zone: Zone::Battlefield,
            });
            objects.push(SetupObject {
                card: "Forest".into(),
                owner: if i % 2 == 0 { Player::One } else { Player::Two },
                zone: Zone::Battlefield,
            });
        }
        for _ in 0..30 {
            objects.push(SetupObject {
                card: "Forest".into(),
                owner: Player::One,
                zone: Zone::Library,
            });
            objects.push(SetupObject {
                card: "Forest".into(),
                owner: Player::Two,
                zone: Zone::Library,
            });
        }
        let setup = Setup {
            active: Player::One,
            life: [20, 20],
            objects,
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let mut decisions = Vec::with_capacity(min_checkpoints);
        while decisions.len() < min_checkpoints {
            let mut chosen = None;
            for p in [Player::One, Player::Two] {
                if let Ok(Some(tp)) = game.turn_prompt(p) {
                    let action = match tp {
                        TurnPrompt::Attackers(_) => {
                            Action::DeclareAttackers { attackers: vec![] }
                        }
                        TurnPrompt::Blockers(_) => Action::DeclareBlockers { blocks: vec![] },
                        TurnPrompt::Discard(d) => Action::Discard {
                            cards: d.candidates[..d.count].to_vec(),
                        },
                        TurnPrompt::CombatDamage(_) => unreachable!(),
                    };
                    chosen = Some((p, action));
                    break;
                }
            }
            let (actor, action) = chosen.unwrap_or_else(|| {
                for p in [Player::One, Player::Two] {
                    if game.priority_prompt(p).is_ok() {
                        return (p, Action::Pass);
                    }
                }
                unreachable!()
            });
            game.act(actor, &action).unwrap();
            decisions.push(Decision { actor, action });
        }
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: "history_equivalence".into(),
            source: Source {
                engine: "test".into(),
                revision: "0".into(),
                file: "test".into(),
                method: "test".into(),
                license: "MIT".into(),
            },
            setup: Some(setup),
            opening: None,
            random_outcomes: vec![],
            decisions,
            assertions: vec![Expected {
                checkpoint: 0,
                life: [20, 20],
                stack_size: 0,
                progress: Progress::Active,
                step: None,
                creatures: None,
                hand_sizes: None,
                library_sizes: None,
            }],
        };
        let rec = rules::execute(&case, &defs).unwrap();
        Replay::game(rec, &defs).unwrap()
    }

    #[test]
    fn incremental_forward_step_matches_full_rebuild_across_120_steps_and_seeks() {
        let mut replay = multi_turn_replay(130);
        let assert_eq_history = |inc: &History, full: &History, label: &str| {
            assert_eq!(inc.scope, full.scope, "scope mismatch at {label}");
            assert_eq!(inc.last, full.last, "last mismatch at {label}");
            assert_eq!(
                inc.truncated, full.truncated,
                "truncated mismatch at {label}"
            );
            assert_eq!(inc.entries, full.entries, "entries mismatch at {label}");
            assert_eq!(inc.seen, full.seen, "seen mismatch at {label}");
        };

        let mut inc = History::default();
        for c in 0..replay.frame_count() {
            replay.seek(c).unwrap();
            let pos = replay.frame().position;
            inc.rebuild(&replay, pos, Player::One);
            let mut full = History::default();
            full.rebuild(&replay, pos, Player::One);
            assert_eq_history(&inc, &full, &format!("seq P1 checkpoint {c}"));
        }

        // Scope switches and backward/random seeks followed by +1 steps must also match.
        let jumps = [
            (Player::Two, 120),
            (Player::Two, 121),
            (Player::Two, 40),
            (Player::Two, 41),
            (Player::One, 95),
            (Player::One, 96),
            (Player::One, 97),
            (Player::One, 0),
            (Player::One, 1),
        ];
        for (viewer, c) in jumps {
            replay.set_perspective(viewer);
            replay.seek(c).unwrap();
            let pos = replay.frame().position;
            inc.rebuild(&replay, pos, viewer);
            let mut full = History::default();
            full.rebuild(&replay, pos, viewer);
            assert_eq_history(&inc, &full, &format!("jump {viewer:?} checkpoint {c}"));
        }
    }
}
