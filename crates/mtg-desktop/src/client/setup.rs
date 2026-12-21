//! Match setup owns drafts and the single transition to an admitted snapshot.
use super::{ClientApp, Mode, Prepared, Route, field, shell};
use eframe::egui::{self, Color32, RichText, Ui};
use mtg_cards::Deck;
use mtg_core::Player;
use sha2::{Digest, Sha256};

impl ClientApp {
    pub(super) fn selector(&mut self, root: &mut Ui, mut reveal: bool) -> bool {
        egui::CentralPanel::default()
            .show(root, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("setup-inputs")
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.heading("Magic AI — Choose a match");
                        self.inputs(ui);
                        if matches!(self.shell.route, Route::Library | Route::Editor) {
                            return false;
                        }
                        ui.horizontal_wrapped(|ui| {
                            let check = egui::Button::new("Load and validate");
                            if ui.add_enabled(self.pending.is_none(), check).clicked() {
                                self.load(ui.ctx());
                                reveal = self.error.is_some();
                            }
                            if self.pending.is_some() {
                                ui.spinner();
                                ui.label("Loading and checking match inputs…");
                                if ui.button("Cancel check").clicked() {
                                    self.invalidate();
                                }
                            }
                        });
                        if reveal && (self.error.is_some() || self.prepared.is_some()) {
                            ui.scroll_to_cursor_animation(
                                Some(egui::Align::Min),
                                egui::style::ScrollAnimation::none(),
                            );
                        }
                        if let Some(message) = &self.error {
                            ui.separator();
                            ui.colored_label(Color32::LIGHT_RED, "Match not admitted");
                            shell::issues(ui, message);
                        }
                        let start = self
                            .prepared
                            .as_ref()
                            .is_some_and(|p| review(ui, p, self.original.is_some()));
                        shell::follow_focus(ui);
                        start
                    })
                    .inner
            })
            .inner
    }

    fn inputs(&mut self, ui: &mut Ui) {
        if let Some(original) = &self.original {
            let previous = original.config.setup.seed;
            ui.heading("Review a rematch");
            ui.label(format!(
                "Player {} · Previous seed {previous}",
                original.human.index() + 1
            ));
            ui.label("Use the original decks, seat and bot plan. Between-game edits stay in the previous match.");
            if self.mode == Mode::Development {
                ui.colored_label(
                    Color32::GOLD,
                    "Development fixture · Separate from catalog admission.",
                );
            }
            let mut changed = field(
                ui,
                "Rematch seed",
                &mut self.seed,
                "Choose a seed or reuse the previous one",
            );
            ui.horizontal_wrapped(|ui| {
                if ui.button("Use previous seed").clicked() {
                    self.seed = previous.to_string();
                    changed = true;
                }
                if ui.button("Choose new inputs").clicked() {
                    self.original = None;
                    self.seed = previous.to_string();
                    changed = true;
                }
            });
            if changed {
                self.invalidate();
            }
            return;
        }
        let previous = self.mode;
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.mode, Mode::Decks, "Validated decks");
            ui.selectable_value(&mut self.mode, Mode::Development, "Development fixture");
        });
        let seat = self.human;
        ui.horizontal_wrapped(|ui| {
            ui.label("Your seat");
            ui.radio_value(&mut self.human, Player::One, "Player 1");
            ui.radio_value(&mut self.human, Player::Two, "Player 2");
        });
        if seat != self.human || self.mode != previous {
            self.invalidate();
        }
        let edited = match self.mode {
            Mode::Decks => self.deck_setup(ui),
            Mode::Development => {
                ui.colored_label(Color32::GOLD,
                    "Development fixtures do not establish deck legality or complete card qualification.");
                ui.label("The fixture supplies both lists, the seed, first choice, bot plans and work limits.");
                field(
                    ui,
                    "Match fixture file",
                    &mut self.fixture,
                    "/path/to/match.json",
                )
            }
        };
        if edited {
            self.invalidate();
        }
    }

    fn deck_setup(&mut self, ui: &mut Ui) -> bool {
        ui.label(
            RichText::new("LEGACY     /     FIRST TO TWO WINS     /     UNTIMED")
                .color(Color32::from_rgb(240, 198, 128))
                .strong(),
        );
        let mut changed = self.seat_cards(ui);
        changed |= field(ui, "Seed", &mut self.seed, "1");
        egui::CollapsingHeader::new("Advanced inputs")
            .default_open(true)
            .show(ui, |ui| {
                ui.weak("Use MTGO or Goldfish lists. A library choice takes precedence over that seat’s file.");
                for (choice, role, path) in [
                    (&self.library.choices[0], "Your deck file", &mut self.yours),
                    (&self.library.choices[1], "Opponent deck file", &mut self.opponent),
                ] {
                    if choice.is_none() {
                        changed |= field(ui, role, path, "/path/to/deck.txt");
                    }
                }
                changed |= field(ui, "Card catalog", &mut self.catalog, "/path/to/catalog.json");
                if self.catalog.trim().is_empty() {
                    ui.weak("Choose a play catalog to check legality and implementation. No qualified catalog ships with this build.");
                }
                changed |= field(ui, "Bot sideboard plan (optional)", &mut self.plan, "/path/to/plan.json");
                ui.weak("The default Generalist plan keeps the registered deck between games and chooses to play first.");
            });
        changed
    }
}

fn review(ui: &mut Ui, ready: &Prepared, rematch: bool) -> bool {
    ui.separator();
    ui.heading(if ready.is_development() {
        "Development fixture ready"
    } else {
        "Decks passed catalog admission"
    });
    let setup = &ready.config().setup;
    ui.label(format!(
        "Seed {} · You play as Player {} · First choice goes to Player {}",
        setup.seed,
        ready.human().index() + 1,
        setup.first_chooser.index() + 1
    ));
    let plan = &ready.config().plans[ready.human().opponent().index()];
    let source = if ready.is_development() {
        "fixture"
    } else if ready.files().iter().any(|f| f.role == "Bot sideboard plan") {
        "file"
    } else {
        "default"
    };
    ui.label(format!(
        "Generalist · {source} plan · {} sideboard rules · chooses to {}",
        plan.rules.len(),
        if plan.play_first { "play" } else { "draw" }
    ));
    if rematch {
        ui.label("Start uses the original registration and the seed shown above.");
    } else {
        ui.label("Start uses the exact reviewed inputs. Load again or reselect a saved revision to include later changes.");
    }
    for (role, player) in [
        ("Your deck", ready.human()),
        ("Opponent deck", ready.human().opponent()),
    ] {
        let deck = &setup.decks[player.index()];
        let [main, side] =
            [&deck.main, &deck.sideboard].map(|s| s.values().copied().map(u64::from).sum::<u64>());
        ui.collapsing(format!("{role} · {main} main / {side} sideboard"), |ui| {
            show_list(ui, deck, Some(ready));
            ui.label("Canonical list SHA-256");
            ui.monospace(format!("{:x}", Sha256::digest(deck.text())));
        });
    }
    ui.collapsing("Loaded files and revisions", |ui| {
        for file in ready.files() {
            ui.label(format!("{} · {}", file.role, file.path.display()));
            ui.monospace(&file.sha256);
        }
        for doc in ready.documents() {
            ui.label(format!(
                "{} · {} · revision {}",
                doc.role, doc.title, doc.revision
            ));
            ui.monospace(doc.id.to_string());
            ui.monospace(&doc.sha256);
        }
    });
    shell::primary(
        ui,
        if ready.is_development() {
            "Start development match"
        } else {
            "Start match"
        },
    )
    .clicked()
}

pub(super) fn show_list(ui: &mut Ui, deck: &Deck, ready: Option<&Prepared>) {
    for (title, rows) in [("Main", &deck.main), ("Sideboard", &deck.sideboard)] {
        ui.strong(title);
        if rows.is_empty() {
            ui.weak("Empty");
        }
        for (name, n) in rows {
            ui.label(format!("{n} {name}"));
            if let Some(identity) = ready.and_then(|r| r.oracle_id(name)) {
                ui.monospace(identity);
            }
        }
    }
}
