use super::{Layout, Motion, preferences};
use crate::{
    client::sample,
    ui::board::{Board, BoardState, Regions},
};
use eframe::egui::{self, Key, Ui};
use mtg_core::{
    Player,
    game::{Definitions, View},
};

pub(super) struct Sample {
    view: View,
    board: BoardState,
    question: bool,
    choices: [bool; 3],
}

impl Default for Sample {
    fn default() -> Self {
        Self {
            view: sample::board(Player::One),
            board: BoardState::default(),
            question: false,
            choices: [false; 3],
        }
    }
}

impl Sample {
    pub fn dismiss(&mut self) -> bool {
        self.board.dismiss()
    }
    pub fn show(&mut self, root: &mut Ui, layout: Layout, motion: Motion, replay: bool) -> bool {
        let mut back = false;
        preferences::motion(root.style_mut(), motion);
        egui::Panel::top("sample").show(root, |ui| {
            ui.horizontal_wrapped(|ui| {
                back = ui.button("Edit settings").clicked();
                ui.strong(if replay {
                    "Replay preview"
                } else {
                    "Live preview"
                });
                ui.selectable_value(&mut self.question, false, "Priority");
                ui.selectable_value(&mut self.question, true, "Two choices");
                ui.weak("Sample only · No match running");
            });
        });
        egui::CentralPanel::default().show(root, |ui| {
            let regions = Regions::with_layout(ui, layout);
            regions.decision(ui, |ui| {
                if !self.question {
                    ui.strong("You have priority");
                    ui.label("Play a land, cast a spell or pass.");
                    ui.weak("This sample cannot send a move.");
                    return;
                }
                ui.strong("Choose two effects");
                ui.label("Toggle an effect or press 1, 2 or 3.");
                for (i, (key, label)) in [
                    (Key::Num1, "Draw a card"),
                    (Key::Num2, "Scry 2"),
                    (Key::Num3, "Gain 3 life"),
                ]
                .into_iter()
                .enumerate()
                {
                    let available = self.choices[i] || self.count() < 2;
                    if available
                        && !self.board.drawer_open()
                        && preferences::take_key(ui.ctx(), key)
                    {
                        self.choices[i] = !self.choices[i];
                    }
                    ui.add_enabled(
                        available,
                        egui::Checkbox::new(&mut self.choices[i], format!("{} · {label}", i + 1)),
                    );
                }
                ui.label(format!("{} of 2 chosen", self.count()));
                if self.count() == 2 {
                    ui.weak("Ready. Clear a choice to try another pair.");
                }
                if ui.button("Clear sample").clicked() {
                    self.choices = [false; 3];
                }
            });
            Board::preview(&self.view, Player::One).show(
                ui,
                &regions,
                &mut self.board,
                &Definitions::default(),
            );
        });
        back
    }
    fn count(&self) -> usize {
        self.choices.iter().filter(|&&b| b).count()
    }
}
