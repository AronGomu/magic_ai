//! A library row is identified by its saved ID and revision. Labels, sort
//! positions and format hints never identify a deck or authorize play.
use super::{ClientApp, Route, field, shell::primary};
use crate::deck_document::{DeckDocument, DeckStore, Error, Id, Library};
use eframe::egui::{self, Color32, Response, RichText, Ui};
use std::time::{SystemTime, UNIX_EPOCH};

mod editor;
use editor::Draft;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Sort {
    #[default]
    Recent,
    Title,
    Format,
    Manual,
}

#[derive(Clone, Copy)]
enum Seat {
    Human = 0,
    Bot = 1,
}

impl Seat {
    fn label(self) -> &'static str {
        match self {
            Self::Human => "Your deck",
            Self::Bot => "Opponent deck",
        }
    }
}

#[derive(Default)]
pub(super) struct Browser {
    store: Option<DeckStore>,
    listing: Option<Library>,
    order: Vec<Id>,
    search: String,
    sort: Sort,
    folders: bool,
    trash: bool,
    show_all: bool,
    picker: Option<Seat>,
    pub(super) choices: [Option<DeckDocument>; 2],
    deleting: Option<DeckDocument>,
    draft: Option<Draft>,
    saving: Option<editor::Saving>,
    error: Option<String>,
}

impl Browser {
    fn store(&mut self) -> Result<&DeckStore, Error> {
        if self.store.is_none() {
            self.store = Some(DeckStore::local()?);
        }
        Ok(self.store.as_ref().unwrap())
    }

    fn refresh(&mut self) {
        self.listing = Some(match self.store().and_then(DeckStore::scan) {
            Ok(mut listing) => {
                match self.store().and_then(DeckStore::order) {
                    Ok(order) => self.order = order,
                    Err(error) => listing
                        .errors
                        .push(format!("Manual order unavailable. {error}")),
                }
                listing
            }
            Err(error) => Library {
                errors: vec![format!("Library unavailable. {error}")],
                ..Default::default()
            },
        });
    }

    pub(super) fn close(&mut self) {
        self.listing = None;
        self.picker = None;
        self.deleting = None;
        self.trash = false;
        self.error = None;
    }

    fn rows(&self) -> Vec<&DeckDocument> {
        let term = self.search.trim().to_lowercase();
        let mut rows: Vec<_> = self
            .listing
            .iter()
            .flat_map(|l| &l.documents)
            .filter(|d| d.trashed == self.trash)
            .filter(|d| self.picker.is_none() || self.show_all || matches_format(d))
            .filter(|d| {
                term.is_empty()
                    || [&d.title, &d.format_hint]
                        .into_iter()
                        .chain(d.folder.iter().map(|f| &f.name))
                        .chain(d.deck.main.keys())
                        .chain(d.deck.sideboard.keys())
                        .any(|s| s.to_lowercase().contains(&term))
            })
            .collect();
        rows.sort_by_cached_key(|d| {
            let group = self.folders.then(|| {
                d.folder
                    .as_ref()
                    .map(|f| (f.name.to_lowercase(), f.id.clone()))
            });
            let rank = match self.sort {
                Sort::Recent => u64::MAX - d.modified_ms,
                Sort::Manual => self
                    .order
                    .iter()
                    .position(|k| k == &d.id)
                    .map_or(u64::MAX, |i| i as u64),
                _ => 0,
            };
            let format = (self.sort == Sort::Format).then(|| d.format_hint.to_lowercase());
            (group, rank, format, d.title.to_lowercase())
        });
        rows
    }

    fn reorder(&mut self, id: &Id, up: bool) -> Result<(), Error> {
        let mut ids: Vec<_> = self.rows().into_iter().map(|d| d.id.clone()).collect();
        let Some(i) = ids.iter().position(|k| k == id) else {
            return Err(Error::Conflict);
        };
        let other = if up {
            i.saturating_sub(1)
        } else {
            (i + 1).min(ids.len() - 1)
        };
        ids.swap(i, other);
        self.store()?.set_order(&ids)?;
        self.order = ids;
        Ok(())
    }
}

fn matches_format(deck: &DeckDocument) -> bool {
    let hint = deck.format_hint.trim();
    hint.is_empty() || hint.eq_ignore_ascii_case("Legacy")
}

enum Action {
    Create(bool),
    Edit,
    Duplicate,
    Select,
    Remove,
    Restore,
    Move(bool),
}

impl ClientApp {
    /// Allow a separate storage root for embedded clients and isolated tests.
    pub fn with_deck_store(store: DeckStore) -> Self {
        let mut app = Self::default();
        app.library.store = Some(store);
        app
    }

    pub(super) fn invalidate(&mut self) {
        self.pending = None;
        self.prepared = None;
        self.error = None;
    }

    pub(super) fn deck_inputs(&mut self, ui: &mut Ui) -> bool {
        let mut changed = false;
        for seat in [Seat::Human, Seat::Bot] {
            let role = seat.label();
            let slot = &mut self.library.choices[seat as usize];
            if let Some(deck) = slot {
                ui.label(format!(
                    "{role} · {} · revision {}",
                    deck.title, deck.revision
                ));
                if ui
                    .button(format!("Use file for {}", role.to_lowercase()))
                    .clicked()
                {
                    *slot = None;
                    changed = true;
                }
            } else {
                let path = match seat {
                    Seat::Human => &mut self.yours,
                    Seat::Bot => &mut self.opponent,
                };
                changed |= field(ui, &format!("{role} file"), path, "/path/to/deck.txt");
            }
            let choose = ui.button(format!("Choose {}", role.to_lowercase()));
            if choose.clicked() {
                self.library.picker = Some(seat);
                self.library.show_all = false;
                self.library.search.clear();
                // Shell stores this button's ID as the return/focus token.
                self.shell.open(Route::Library, &choose);
            }
        }
        changed
    }

    pub(super) fn library(&mut self, ui: &mut Ui) {
        if self.library.listing.is_none() {
            self.library.refresh();
        }
        if let Some(doc) = &self.library.deleting {
            ui.heading(format!("Move {} to Trash?", doc.title));
            ui.label("You can restore this deck and its folder later.");
            for (slot, choice) in self.library.choices.iter().enumerate() {
                if choice.as_ref().is_some_and(|d| d.id == doc.id) {
                    ui.label(format!(
                        "{} will be cleared.",
                        ["Your deck", "Opponent deck"][slot]
                    ));
                }
            }
            if let Some(error) = &self.library.error {
                ui.colored_label(Color32::LIGHT_RED, error);
            }
            if ui.button("Move to Trash").clicked() {
                let mut deck = doc.clone();
                deck.trashed = true;
                match self.write(&mut deck) {
                    Ok(()) => self.library.deleting = None,
                    Err(e) => self.library.error = Some(e.to_string()),
                }
            }
            if ui.button("Cancel").clicked() {
                self.library.deleting = None;
            }
            return;
        }
        if let Some((action, response, document)) = self.library.show(ui) {
            self.library.error = None;
            if let Err(e) = self.library_action(action, &response, document) {
                self.library.error = Some(e.to_string());
                self.library.refresh();
            }
            ui.ctx().request_repaint();
        }
    }

    fn write(&mut self, doc: &mut DeckDocument) -> Result<(), Error> {
        self.library.store()?.save(doc)?;
        self.written(doc);
        Ok(())
    }

    fn written(&mut self, doc: &DeckDocument) {
        for choice in &mut self.library.choices {
            if choice.as_ref().is_some_and(|d| d.id == doc.id) {
                *choice = None;
            }
        }
        self.invalidate();
        self.library.refresh();
    }

    fn library_action(
        &mut self,
        action: Action,
        button: &Response,
        row: Option<DeckDocument>,
    ) -> Result<(), Error> {
        let mut deck = if let Some(row) = row {
            let current = self.library.store()?.load(&row.id)?;
            if current != row {
                return Err(Error::Conflict);
            }
            row
        } else {
            DeckDocument::new("Untitled deck")?
        };
        match action {
            Action::Create(_) | Action::Edit => {
                self.library.draft =
                    Some(Draft::open(deck, matches!(action, Action::Create(true))));
                self.shell.open(Route::Editor, button);
            }
            Action::Duplicate => self.write(&mut deck.copy()?)?,
            Action::Remove => self.library.deleting = Some(deck),
            Action::Restore => {
                deck.trashed = false;
                self.write(&mut deck)?;
            }
            Action::Select => {
                let seat = self.library.picker.expect("picker owns the seat");
                self.library.choices[seat as usize] = Some(deck);
                self.invalidate();
                self.library.close();
                self.shell.back();
            }
            Action::Move(up) => self.library.reorder(&deck.id, up)?,
        }
        Ok(())
    }
}

impl Browser {
    fn show(&mut self, ui: &mut Ui) -> Option<(Action, Response, Option<DeckDocument>)> {
        ui.add_space(6.);
        if let Some(seat) = self.picker {
            ui.heading(format!("Choose {}", seat.label().to_lowercase()));
            ui.label("Legacy · A matching tag is a filter. Both decks still need validation.");
            ui.checkbox(&mut self.show_all, "Show all formats");
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.heading("Decks");
                ui.separator();
                ui.selectable_value(&mut self.trash, false, "Library");
                ui.selectable_value(&mut self.trash, true, "Trash");
            });
        }
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            if !self.trash && self.picker.is_none() {
                let new = primary(ui, "New deck");
                if new.clicked() {
                    action = Some((Action::Create(false), new, None));
                }
                let import = ui.button("Import deck");
                if import.clicked() {
                    action = Some((Action::Create(true), import, None));
                }
            }
            if ui.button("Refresh").clicked() {
                self.error = None;
                self.refresh();
            }
        });
        ui.add_space(3.);
        egui::Frame::new()
            .fill(Color32::from_rgb(18, 30, 34))
            .inner_margin(12)
            .corner_radius(10)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    field(
                        ui,
                        "Search decks",
                        &mut self.search,
                        "Title, folder, format or card name",
                    );
                    if !self.search.is_empty() && ui.button("Clear").clicked() {
                        self.search.clear();
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.folders, false, "Flat list");
                    ui.selectable_value(&mut self.folders, true, "Folders");
                    ui.separator();
                    ui.label("Sort");
                    for (sort, name) in [
                        (Sort::Recent, "Last edit"),
                        (Sort::Title, "Name"),
                        (Sort::Format, "Format"),
                        (Sort::Manual, "Manual"),
                    ] {
                        ui.selectable_value(&mut self.sort, sort, name);
                    }
                });
            });
        for error in self
            .error
            .iter()
            .chain(self.listing.iter().flat_map(|l| &l.errors))
        {
            ui.colored_label(Color32::LIGHT_RED, error);
        }
        let rows = self.rows();
        if rows.is_empty() {
            let empty = self
                .listing
                .iter()
                .flat_map(|l| &l.documents)
                .all(|d| d.trashed != self.trash);
            ui.add_space(20.);
            ui.heading(match (empty, self.trash) {
                (true, true) => "Trash is empty",
                (true, false) => "No saved decks yet",
                _ => "No matching decks",
            });
            if empty && !self.trash {
                ui.label("Create a deck or import a text list from Decks.");
            }
        }
        let ordering = self.sort == Sort::Manual && !self.trash && self.picker.is_none();
        let movable = ordering && !self.folders && self.search.trim().is_empty();
        if ordering && !movable {
            ui.label("Clear search and choose Flat list to change the manual order.");
        }
        let mut group = None;
        for (i, d) in rows.iter().copied().enumerate() {
            if self.folders && (i == 0 || d.folder.as_ref() != group) {
                group = d.folder.as_ref();
                ui.add_space(5.);
                ui.label(
                    RichText::new(group.map_or("Unfiled", |g| &g.name))
                        .strong()
                        .size(17.)
                        .color(Color32::from_rgb(165, 211, 197)),
                );
            }
            ui.push_id(&d.id, |ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgb(23, 42, 42))
                    .stroke(egui::Stroke::new(1., Color32::from_rgb(43, 72, 65)))
                    .corner_radius(10)
                    .inner_margin(14)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let [main, side] = d.totals();
                        let tag = if d.format_hint.trim().is_empty() {
                            "Untagged"
                        } else {
                            &d.format_hint
                        };
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(&d.title).strong().size(19.));
                            ui.colored_label(Color32::from_rgb(240, 198, 128), tag);
                            if !self.folders
                                && let Some(folder) = &d.folder
                            {
                                ui.label(&folder.name);
                            }
                            ui.weak(format!(
                                "{} · r{} · {}",
                                &d.id.to_string()[..8],
                                d.revision,
                                modified(d.modified_ms)
                            ));
                        });
                        let status = if d.unresolved.is_some() {
                            "Import needs attention"
                        } else if main == 0 {
                            "Empty draft"
                        } else {
                            "Awaiting admission"
                        };
                        ui.label(format!("{main} main  ·  {side} sideboard  ·  {status}"));
                        if self.picker.is_some() && !matches_format(d) {
                            ui.colored_label(
                                Color32::GOLD,
                                format!("Tagged {tag}. Match format is Legacy."),
                            );
                        }
                        ui.horizontal_wrapped(|ui| {
                            let mut button = |label: &str, enabled, cmd| {
                                let b = ui.add_enabled(enabled, egui::Button::new(label));
                                if b.clicked() {
                                    action = Some((cmd, b, Some(d.clone())));
                                }
                            };
                            if self.trash {
                                button("Restore", true, Action::Restore);
                            } else if self.picker.is_some() {
                                button(&format!("Use {}", d.title), true, Action::Select);
                            } else {
                                button(&format!("Edit {}", d.title), true, Action::Edit);
                                button("Duplicate", true, Action::Duplicate);
                                button("Delete", true, Action::Remove);
                                if movable {
                                    button("Move up", i > 0, Action::Move(true));
                                    button("Move down", i + 1 < rows.len(), Action::Move(false));
                                }
                            }
                        });
                    });
            });
        }
        action
    }
}

fn modified(ms: u64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let age = now.saturating_sub(ms / 1000);
    match age {
        0..60 => "Edited just now".into(),
        60..3600 => format!("Edited {} min ago", age / 60),
        3600..86400 => format!("Edited {} h ago", age / 3600),
        _ => format!("Edited {} d ago", age / 86400),
    }
}
