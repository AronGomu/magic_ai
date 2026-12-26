//! A library row is identified by its saved ID and revision. Labels, sort
//! positions and format hints never identify a deck or authorize play.
use super::{ClientApp, Route, field, shell::primary};
use crate::deck_document::{DeckDocument, DeckStore, Error, Id, Library};
use eframe::egui::{self, Color32, Response, RichText, Ui};
use std::{
    collections::HashMap,
    time::{SystemTime, UNIX_EPOCH},
};

mod editor;
use editor::Draft;

const PAGE: usize = 24;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Sort {
    #[default]
    Recent,
    Title,
    Format,
    Manual,
}

struct FoldedDeck {
    title_lower: String,
    format_lower: String,
    folder_lower: Option<String>,
    search_haystack: String,
}

impl FoldedDeck {
    fn from_doc(doc: &DeckDocument) -> Self {
        let title_lower = doc.title.to_lowercase();
        let format_lower = doc.format_hint.to_lowercase();
        let folder_lower = doc.folder.as_ref().map(|f| f.name.to_lowercase());
        let cap = title_lower.len()
            + format_lower.len()
            + folder_lower.as_ref().map_or(0, String::len)
            + (doc.deck.main.len() + doc.deck.sideboard.len()) * 16
            + 8;
        let mut search_haystack = String::with_capacity(cap);
        search_haystack.push_str(&title_lower);
        search_haystack.push('\0');
        search_haystack.push_str(&format_lower);
        search_haystack.push('\0');
        if let Some(folder) = &folder_lower {
            search_haystack.push_str(folder);
            search_haystack.push('\0');
        }
        for name in doc.deck.main.keys().chain(doc.deck.sideboard.keys()) {
            search_haystack.push_str(&name.to_lowercase());
            search_haystack.push('\0');
        }
        Self {
            title_lower,
            format_lower,
            folder_lower,
            search_haystack,
        }
    }

    fn matches(&self, doc: &DeckDocument, term: &str) -> bool {
        if term.is_empty() {
            return true;
        }
        if !term.contains('\0') {
            return self.search_haystack.contains(term);
        }
        [&doc.title, &doc.format_hint]
            .into_iter()
            .chain(doc.folder.iter().map(|f| &f.name))
            .chain(doc.deck.main.keys())
            .chain(doc.deck.sideboard.keys())
            .any(|s| s.to_lowercase().contains(term))
    }
}

#[derive(Clone, PartialEq, Eq)]
struct RowQuery {
    generation: u64,
    search: String,
    sort: Sort,
    folders: bool,
    trash: bool,
    show_all: bool,
    picker: bool,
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
    folded: Vec<FoldedDeck>,
    order: Vec<Id>,
    order_ranks: HashMap<Id, usize>,
    generation: u64,
    cached_query: Option<RowQuery>,
    cached_rows: Vec<usize>,
    page: usize,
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
    editing: Option<Seat>,
    previews: [Option<Preview>; 2],
    error: Option<String>,
}

impl Browser {
    pub(super) fn clear_previews(&mut self) {
        self.previews = [None, None];
    }

    fn store(&mut self) -> Result<&DeckStore, Error> {
        if self.store.is_none() {
            self.store = Some(DeckStore::local()?);
        }
        Ok(self.store.as_ref().unwrap())
    }

    fn rebuild_order_ranks(&mut self) {
        self.order_ranks.clear();
        self.order_ranks.reserve(self.order.len());
        for (i, id) in self.order.iter().enumerate() {
            self.order_ranks.entry(id.clone()).or_insert(i);
        }
    }

    fn refresh(&mut self) {
        let listing = match self.store().and_then(DeckStore::scan) {
            Ok(mut listing) => {
                match self.store().and_then(DeckStore::order) {
                    Ok(order) => {
                        self.order = order;
                        self.rebuild_order_ranks();
                    }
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
        };
        self.folded = listing
            .documents
            .iter()
            .map(FoldedDeck::from_doc)
            .collect();
        self.listing = Some(listing);
        self.generation = self.generation.wrapping_add(1);
        self.cached_query = None;
    }

    fn patch(&mut self, doc: &DeckDocument) {
        let Some(listing) = &mut self.listing else {
            return;
        };
        let folded = FoldedDeck::from_doc(doc);
        match listing.documents.binary_search_by(|d| d.id.cmp(&doc.id)) {
            Ok(idx) => {
                listing.documents[idx] = doc.clone();
                self.folded[idx] = folded;
            }
            Err(idx) => {
                listing.documents.insert(idx, doc.clone());
                self.folded.insert(idx, folded);
            }
        }
        self.generation = self.generation.wrapping_add(1);
        self.cached_query = None;
    }

    pub(super) fn close(&mut self) {
        self.picker = None;
        self.deleting = None;
        self.trash = false;
        self.error = None;
        self.page = 0;
    }

    fn current_query(&self) -> RowQuery {
        RowQuery {
            generation: self.generation,
            search: self.search.trim().to_lowercase(),
            sort: self.sort,
            folders: self.folders,
            trash: self.trash,
            show_all: self.show_all,
            picker: self.picker.is_some(),
        }
    }

    fn ensure_rows(&mut self) {
        let query = self.current_query();
        if self.cached_query.as_ref() == Some(&query) {
            return;
        }
        if let Some(prev) = &self.cached_query
            && (prev.search != query.search
                || prev.sort != query.sort
                || prev.folders != query.folders
                || prev.trash != query.trash
                || prev.show_all != query.show_all
                || prev.picker != query.picker)
        {
            self.page = 0;
        }
        self.cached_rows.clear();
        let Some(listing) = &self.listing else {
            self.cached_query = Some(query);
            return;
        };
        let docs = &listing.documents;
        let folded = &self.folded;
        let term = query.search.as_str();
        for (idx, (d, f)) in docs.iter().zip(folded.iter()).enumerate() {
            if d.trashed != query.trash {
                continue;
            }
            if query.picker && !query.show_all && !matches_format(d) {
                continue;
            }
            if !f.matches(d, term) {
                continue;
            }
            self.cached_rows.push(idx);
        }
        let folders = query.folders;
        let sort = query.sort;
        let order_ranks = &self.order_ranks;
        self.cached_rows.sort_by(|&a, &b| {
            let da = &docs[a];
            let db = &docs[b];
            let fa = &folded[a];
            let fb = &folded[b];
            if folders {
                let ga = da
                    .folder
                    .as_ref()
                    .map(|f| (fa.folder_lower.as_deref().unwrap_or(""), &f.id));
                let gb = db
                    .folder
                    .as_ref()
                    .map(|f| (fb.folder_lower.as_deref().unwrap_or(""), &f.id));
                let ord = ga.cmp(&gb);
                if ord != std::cmp::Ordering::Equal {
                    return ord;
                }
            }
            let ra = match sort {
                Sort::Recent => u64::MAX - da.modified_ms,
                Sort::Manual => order_ranks.get(&da.id).map_or(u64::MAX, |&i| i as u64),
                _ => 0,
            };
            let rb = match sort {
                Sort::Recent => u64::MAX - db.modified_ms,
                Sort::Manual => order_ranks.get(&db.id).map_or(u64::MAX, |&i| i as u64),
                _ => 0,
            };
            let ord = ra.cmp(&rb);
            if ord != std::cmp::Ordering::Equal {
                return ord;
            }
            if sort == Sort::Format {
                let ord = fa.format_lower.cmp(&fb.format_lower);
                if ord != std::cmp::Ordering::Equal {
                    return ord;
                }
            }
            fa.title_lower.cmp(&fb.title_lower)
        });
        self.cached_query = Some(query);
    }

    fn reorder(&mut self, id: &Id, up: bool) -> Result<(), Error> {
        self.ensure_rows();
        let Some(listing) = &self.listing else {
            return Err(Error::Conflict);
        };
        let mut ids: Vec<_> = self
            .cached_rows
            .iter()
            .map(|&idx| listing.documents[idx].id.clone())
            .collect();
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
        self.rebuild_order_ranks();
        self.generation = self.generation.wrapping_add(1);
        self.cached_query = None;
        self.page = other / PAGE;
        Ok(())
    }
}

fn matches_format(deck: &DeckDocument) -> bool {
    let hint = deck.format_hint.trim();
    hint.is_empty() || hint.eq_ignore_ascii_case("Legacy")
}

enum Preview {
    Reading(std::sync::mpsc::Receiver<Result<mtg_cards::Deck, String>>),
    Ready(Result<mtg_cards::Deck, String>),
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

    pub(super) fn seat_cards(&mut self, ui: &mut Ui) -> bool {
        if ui.available_width() >= 940. {
            ui.columns(2, |cols| {
                self.seat_card(&mut cols[0], Seat::Human) | self.seat_card(&mut cols[1], Seat::Bot)
            })
        } else {
            self.seat_card(ui, Seat::Human) | self.seat_card(ui, Seat::Bot)
        }
    }

    fn seat_card(&mut self, ui: &mut Ui, seat: Seat) -> bool {
        let index = seat as usize;
        let role = seat.label();
        let lower = role.to_lowercase();
        let player = match seat {
            Seat::Human => self.human,
            Seat::Bot => self.human.opponent(),
        };
        let path = match seat {
            Seat::Human => &self.yours,
            Seat::Bot => &self.opponent,
        };
        let slot = &self.library.choices[index];
        let reviewed = self
            .prepared
            .as_ref()
            .filter(|p| !p.is_development())
            .map(|p| &p.config().setup.decks[player.index()]);
        let mut changed = false;
        let mut edit = None;
        egui::Frame::new()
            .fill(if index == 0 {
                Color32::from_rgb(25, 54, 49)
            } else {
                Color32::from_rgb(35, 42, 55)
            })
            .inner_margin(14)
            .corner_radius(10)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let controller = if index == 0 {
                    "You · first choice"
                } else {
                    "Generalist · bot"
                };
                ui.strong(format!("Player {} · {controller}", player.index() + 1));
                if let Some(doc) = slot {
                    ui.label(format!(
                        "{role} · {} · revision {}",
                        doc.title, doc.revision
                    ));
                    let [main, side] = doc.totals();
                    ui.label(format!("{main} main · {side} sideboard"));
                    if doc.unresolved.is_some() {
                        ui.colored_label(Color32::GOLD, "Resolve the draft import.");
                    }
                } else if path.trim().is_empty() {
                    ui.label(format!("{role} · No deck selected"));
                } else {
                    ui.label(format!("{role} · {path}"));
                }
                ui.horizontal_wrapped(|ui| {
                    let choose = ui.button(format!("Choose {lower}"));
                    if choose.clicked() {
                        self.library.picker = Some(seat);
                        self.library.show_all = false;
                        self.library.search.clear();
                        self.shell.open(Route::Library, &choose);
                    }
                    let preview = &mut self.library.previews[index];
                    let inspect = ui.button(if preview.is_some() {
                        format!("Hide {lower}")
                    } else {
                        format!("Inspect {lower}")
                    });
                    if inspect.clicked() {
                        *preview = if preview.is_some() {
                            None
                        } else if let Some(list) =
                            reviewed.or_else(|| slot.as_ref().map(|d| &d.deck))
                        {
                            Some(Preview::Ready(Ok(list.clone())))
                        } else if path.trim().is_empty() {
                            Some(Preview::Ready(Err(
                                "Choose a deck or enter a file path first.".into(),
                            )))
                        } else {
                            let path = path.clone();
                            let (tx, rx) = std::sync::mpsc::channel();
                            let ctx = ui.ctx().clone();
                            std::thread::spawn(move || {
                                let _ = tx.send(crate::selection::inspect_file(
                                    std::path::Path::new(&path),
                                    role,
                                ));
                                ctx.request_repaint();
                            });
                            Some(Preview::Reading(rx))
                        };
                    }
                    let editor = ui.button(format!("Edit {lower}"));
                    if editor.clicked() {
                        let draft = match slot {
                            Some(doc) => Ok(Draft::open(doc.clone(), false)),
                            None => DeckDocument::new(format!("{role} copy")).map(|mut doc| {
                                if let Some(deck) = reviewed {
                                    doc.deck = deck.clone();
                                } else if let Some(Preview::Ready(Ok(list))) = preview {
                                    doc.deck = list.clone();
                                } else if !path.trim().is_empty() {
                                    return Draft::file_import(doc, path.clone());
                                }
                                Draft::open(doc, false)
                            }),
                        };
                        edit = Some((draft, editor));
                    }
                    if slot.is_some() && ui.button(format!("Use file for {lower}")).clicked() {
                        changed = true;
                    }
                });
                let preview = &mut self.library.previews[index];
                if let Some(Preview::Reading(rx)) = preview {
                    match rx.try_recv() {
                        Ok(value) => *preview = Some(Preview::Ready(value)),
                        Err(std::sync::mpsc::TryRecvError::Empty) => {
                            crate::ui::progress(ui, "Reading deck…");
                        }
                        Err(_) => {
                            *preview = Some(Preview::Ready(Err("Deck reader stopped.".into())))
                        }
                    }
                }
                if let Some(Preview::Ready(value)) = preview {
                    match value {
                        Ok(list) => super::setup::show_list(ui, list, None),
                        Err(error) => {
                            ui.colored_label(Color32::LIGHT_RED, error.as_str());
                        }
                    }
                }
            });
        if changed {
            self.library.choices[index] = None;
        }
        if let Some((draft, button)) = edit {
            match draft {
                Ok(draft) => {
                    self.invalidate();
                    if self.library.listing.is_none() {
                        self.library.refresh();
                    }
                    self.library.editing = Some(seat);
                    self.library.draft = Some(draft);
                    self.shell.open(Route::Editor, &button);
                }
                Err(error) => self.error = Some(error.to_string()),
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
        if let Some(seat) = self.library.editing {
            // The other role may intentionally keep an older revision of the same list.
            self.library.choices[seat as usize] = Some(doc.clone());
        } else {
            for choice in &mut self.library.choices {
                if choice.as_ref().is_some_and(|d| d.id == doc.id) {
                    *choice = None;
                }
            }
        }
        self.invalidate();
        self.library.patch(doc);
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
        self.ensure_rows();
        let total = self.cached_rows.len();
        if total == 0 {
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
        let pages = total.div_ceil(PAGE).max(1);
        self.page = self.page.min(pages - 1);
        if pages > 1 {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(self.page > 0, egui::Button::new("Previous page"))
                    .clicked()
                {
                    self.page -= 1;
                }
                ui.label(format!(
                    "{total} decks · Page {} / {pages}",
                    self.page + 1
                ));
                if ui
                    .add_enabled(self.page + 1 < pages, egui::Button::new("Next page"))
                    .clicked()
                {
                    self.page += 1;
                }
            });
        }
        let start = self.page * PAGE;
        let end = (start + PAGE).min(total);
        let now_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let docs = self.listing.as_ref().map(|l| l.documents.as_slice()).unwrap_or(&[]);
        let mut group = None;
        for (offset, &doc_idx) in self.cached_rows[start..end].iter().enumerate() {
            let i = start + offset;
            let d = &docs[doc_idx];
            if self.folders && (offset == 0 || d.folder.as_ref() != group) {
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
                                modified(d.modified_ms, now_secs)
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
                                    button("Move down", i + 1 < total, Action::Move(false));
                                }
                            }
                        });
                    });
            });
        }
        action
    }
}

fn modified(ms: u64, now: u64) -> String {
    let age = now.saturating_sub(ms / 1000);
    match age {
        0..60 => "Edited just now".into(),
        60..3600 => format!("Edited {} min ago", age / 60),
        3600..86400 => format!("Edited {} h ago", age / 3600),
        _ => format!("Edited {} d ago", age / 86400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deck_document::Folder;

    fn reference_rows(browser: &Browser) -> Vec<Id> {
        let term = browser.search.trim().to_lowercase();
        let mut rows: Vec<_> = browser
            .listing
            .iter()
            .flat_map(|l| &l.documents)
            .filter(|d| d.trashed == browser.trash)
            .filter(|d| browser.picker.is_none() || browser.show_all || matches_format(d))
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
            let group = browser.folders.then(|| {
                d.folder
                    .as_ref()
                    .map(|f| (f.name.to_lowercase(), f.id.clone()))
            });
            let rank = match browser.sort {
                Sort::Recent => u64::MAX - d.modified_ms,
                Sort::Manual => browser
                    .order
                    .iter()
                    .position(|k| k == &d.id)
                    .map_or(u64::MAX, |i| i as u64),
                _ => 0,
            };
            let format = (browser.sort == Sort::Format).then(|| d.format_hint.to_lowercase());
            (group, rank, format, d.title.to_lowercase())
        });
        rows.into_iter().map(|d| d.id.clone()).collect()
    }

    #[test]
    fn cached_rows_and_manual_rank_map_match_reference_and_paginate() {
        let dir = tempfile::tempdir().unwrap();
        let store = DeckStore::open(dir.path().join("decks")).unwrap();
        let folders = [
            Folder {
                id: Id::new().unwrap(),
                name: "Control".into(),
            },
            Folder {
                id: Id::new().unwrap(),
                name: "Tempo".into(),
            },
        ];
        let mut ids = Vec::new();
        for i in 0..60 {
            let mut doc = DeckDocument::new(format!("Deck {:02}", 60 - i)).unwrap();
            if i % 3 != 0 {
                doc.folder = Some(folders[i % 2].clone());
            }
            doc.format_hint = match i % 4 {
                0 => "Legacy",
                1 => "Modern",
                2 => "",
                _ => "Vintage",
            }
            .into();
            doc.deck.main.insert(
                if i % 5 == 0 {
                    "Lightning Bolt".into()
                } else {
                    "Island".into()
                },
                4,
            );
            doc.trashed = i >= 55;
            store.save(&mut doc).unwrap();
            ids.push(doc.id);
        }
        // Include a duplicate ID and leave some IDs unranked to test exact position() semantics.
        let mut order: Vec<Id> = ids.iter().take(40).rev().cloned().collect();
        order.push(ids[39].clone());
        store.set_order(&order).unwrap();

        let mut browser = Browser {
            store: Some(store.clone()),
            ..Default::default()
        };
        browser.refresh();

        for sort in [Sort::Recent, Sort::Title, Sort::Format, Sort::Manual] {
            for folders_on in [false, true] {
                for trash in [false, true] {
                    for picker in [None, Some(Seat::Human)] {
                        for show_all in [false, true] {
                            for search in ["", "bolt", "TEMPO", "deck 1", "missing"] {
                                browser.sort = sort;
                                browser.folders = folders_on;
                                browser.trash = trash;
                                browser.picker = picker;
                                browser.show_all = show_all;
                                browser.search = search.into();
                                browser.ensure_rows();
                                let docs = &browser.listing.as_ref().unwrap().documents;
                                let actual: Vec<Id> = browser
                                    .cached_rows
                                    .iter()
                                    .map(|&idx| docs[idx].id.clone())
                                    .collect();
                                assert_eq!(
                                    actual,
                                    reference_rows(&browser),
                                    "mismatch for folders={folders_on} trash={trash} show_all={show_all} search={search}"
                                );
                            }
                        }
                    }
                }
            }
        }

        // Incremental patch matches full disk refresh.
        let mut edited = store.load(&ids[0]).unwrap();
        edited.title = "Zebra Patched".into();
        store.save(&mut edited).unwrap();
        browser.patch(&edited);
        browser.search.clear();
        browser.trash = false;
        browser.picker = None;
        browser.folders = false;
        browser.sort = Sort::Manual;
        browser.ensure_rows();
        let patched_order: Vec<Id> = browser
            .cached_rows
            .iter()
            .map(|&idx| browser.listing.as_ref().unwrap().documents[idx].id.clone())
            .collect();
        browser.refresh();
        browser.ensure_rows();
        let refreshed_order: Vec<Id> = browser
            .cached_rows
            .iter()
            .map(|&idx| browser.listing.as_ref().unwrap().documents[idx].id.clone())
            .collect();
        assert_eq!(patched_order, refreshed_order);

        // Headless rendering paginates 55 active decks into 3 pages (24/24/7) and preserves reorder.
        let ctx = egui::Context::default();
        let out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1200., 900.),
                )),
                ..Default::default()
            },
            |ui| {
                let _ = browser.show(ui);
            },
        );
        let texts: Vec<String> = out
            .shapes
            .iter()
            .filter_map(|cs| match &cs.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        out.drop_without_applying_deltas();
        assert!(texts.iter().any(|t| t == "55 decks · Page 1 / 3"));
        // Reordering index 23 down crosses to page 1 (2nd page) and updates persisted order.
        let boundary_id = refreshed_order[PAGE - 1].clone();
        browser.reorder(&boundary_id, false).unwrap();
        assert_eq!(browser.page, 1);
        assert_eq!(store.order().unwrap()[PAGE], boundary_id);
    }
}
