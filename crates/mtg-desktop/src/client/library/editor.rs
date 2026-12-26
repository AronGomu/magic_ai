use super::{Browser, ClientApp, DeckDocument, Error, Route, field, primary};
use crate::deck_document::{EXPORT_WARNING, Folder, Id, parse_import};
use eframe::egui::{self, Color32, Ui};
use std::{fs::OpenOptions, io, os::unix::fs::OpenOptionsExt, path::Path};

use crate::{client::shell::Exit, deck_document::edits::Edit};
use std::sync::mpsc::{self, Receiver, TryRecvError};

mod cards;
mod checks;
mod search;
mod view;

pub(super) struct Saving {
    result: Receiver<Result<DeckDocument, Error>>,
    exit: Exit,
}

pub(super) struct Draft {
    cards: cards::Cards,
    saved: DeckDocument,
    value: DeckDocument,
    folder: String,
    transfer: Option<Transfer>,
    from_import: bool,
    conflict: bool,
    content_dirty: std::cell::Cell<(u64, bool)>,
    list_ready_cache: std::cell::Cell<Option<(u64, bool)>>,
}

enum ImportPreview {
    Valid {
        main: u64,
        side: u64,
    },
    Invalid {
        message: String,
        line_text: Option<String>,
    },
}

enum Transfer {
    Import {
        path: String,
        raw: String,
        error: Option<String>,
        preview: Option<ImportPreview>,
    },
    Export(String),
}

impl Draft {
    pub(super) fn open(doc: DeckDocument, from_import: bool) -> Self {
        Self {
            folder: doc
                .folder
                .as_ref()
                .map(|f| f.name.clone())
                .unwrap_or_default(),
            value: doc.clone(),
            saved: doc,
            transfer: from_import.then(|| Transfer::import(String::new())),
            from_import,
            conflict: false,
            cards: Default::default(),
            content_dirty: std::cell::Cell::new((0, false)),
            list_ready_cache: std::cell::Cell::new(None),
        }
    }

    pub(super) fn file_import(doc: DeckDocument, path: String) -> Self {
        let mut draft = Self::open(doc, true);
        draft.transfer = Some(Transfer::Import {
            path,
            raw: String::new(),
            error: None,
            preview: None,
        });
        draft
    }

    fn content_changed(&self) -> bool {
        let rev = self.cards.doc_rev();
        let (cached_rev, cached_dirty) = self.content_dirty.get();
        if cached_rev == rev {
            return cached_dirty;
        }
        let changed = self.value.deck != self.saved.deck
            || self.value.order != self.saved.order
            || self.value.printings != self.saved.printings
            || self.value.unresolved != self.saved.unresolved;
        self.content_dirty.set((rev, changed));
        changed
    }

    fn list_ready(&self) -> bool {
        let rev = self.cards.doc_rev();
        if let Some((cached_rev, ready)) = self.list_ready_cache.get()
            && cached_rev == rev
        {
            return ready;
        }
        let ready = self.value.list().is_ok();
        self.list_ready_cache.set(Some((rev, ready)));
        ready
    }

    fn dirty(&self) -> bool {
        self.value.title != self.saved.title
            || self.value.format_hint != self.saved.format_hint
            || self.value.folder != self.saved.folder
            || self.value.trashed != self.saved.trashed
            || self.value.revision != self.saved.revision
            || self.value.version != self.saved.version
            || self.value.id != self.saved.id
            || self.value.modified_ms != self.saved.modified_ms
            || self.folder != self.saved.folder.as_ref().map_or("", |f| &f.name)
            || matches!(&self.transfer, Some(Transfer::Import { raw, .. }) if !raw.is_empty())
            || self.content_changed()
    }

    fn document(&self, browser: &Browser) -> Result<DeckDocument, Error> {
        if matches!(self.transfer, Some(Transfer::Import { .. })) {
            return Err(Error::Invalid(
                "Apply or cancel the import preview before saving.",
            ));
        }
        let mut next = self.value.clone();
        if next.title.trim().is_empty() {
            return Err(Error::Invalid("Enter a deck title before saving."));
        }
        let name = self.folder.trim();
        next.folder = if name.is_empty() {
            None
        } else if let Some(folder) = browser
            .listing
            .iter()
            .flat_map(|l| &l.documents)
            .filter_map(|d| d.folder.as_ref())
            .find(|f| f.name == name)
        {
            Some(folder.clone())
        } else {
            Some(Folder {
                id: Id::new()?,
                name: name.into(),
            })
        };
        Ok(next)
    }
}

impl Browser {
    pub(in crate::client) fn dirty(&self) -> bool {
        self.draft.as_ref().is_some_and(Draft::dirty)
    }

    pub(in crate::client) fn discard(&mut self) {
        self.draft = None;
        if self.editing.take().is_some() {
            self.close();
        }
        self.error = None;
    }
}

impl ClientApp {
    pub(in crate::client) fn cancel_transfer(&mut self) -> bool {
        if self.library.deleting.take().is_some() {
            return true;
        }
        if let Some(draft) = &mut self.library.draft
            && draft.transfer.take().is_some()
        {
            self.library.error = None;
            if draft.from_import {
                self.library.discard();
                self.shell.back();
            }
            return true;
        }
        self.library
            .draft
            .as_mut()
            .is_some_and(|d| d.cards.escape())
    }

    pub fn is_saving(&self) -> bool {
        self.library.saving.is_some()
    }

    pub(in crate::client) fn save_draft(&mut self, copy: bool, exit: Exit, ctx: &egui::Context) {
        let mut start = || -> Result<Saving, Error> {
            let draft = self.library.draft.as_ref().expect("editor owns a draft");
            let mut doc = draft.document(&self.library)?;
            if copy {
                doc = doc.copy()?;
            }
            let store = self.library.store()?.clone();
            let (tx, result) = mpsc::channel();
            let ctx = ctx.clone();
            std::thread::Builder::new()
                .name("save-deck".into())
                .spawn(move || {
                    let saved = store.save(&mut doc).map(|()| doc);
                    let _ = tx.send(saved);
                    ctx.request_repaint();
                })?;
            Ok(Saving { result, exit })
        };
        match start() {
            Ok(job) => self.library.saving = Some(job),
            Err(error) => self.library.error = Some(error.to_string()),
        }
        ctx.request_repaint();
    }

    pub(in crate::client) fn finish_save(&mut self, closing: bool) -> Option<Exit> {
        let job = self.library.saving.as_mut()?;
        if closing {
            job.exit = Exit::Close;
        }
        let result = match job.result.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err(Error::Invalid(
                "The save stopped. Check the disk and retry.",
            )),
        };
        let exit = job.exit;
        self.library.saving = None;
        match result {
            Ok(doc) => {
                let had_conflict = self.library.draft.as_ref().is_some_and(|d| d.conflict);
                self.written(&doc);
                if had_conflict {
                    self.library.refresh();
                }
                Some(exit)
            }
            Err(error) => {
                self.library.draft.as_mut().unwrap().conflict = true;
                self.library.error = Some(error.to_string());
                None
            }
        }
    }

    pub(in crate::client) fn editor(&mut self, ui: &mut Ui) {
        debug_assert_eq!(self.shell.route, Route::Editor);
        if let Some(error) = &self.library.error {
            ui.colored_label(Color32::LIGHT_RED, error);
        }
        let draft = self.library.draft.as_mut().unwrap();
        if let Some(transfer) = &mut draft.transfer {
            match transfer.show(ui, &mut draft.value) {
                Ok(TransferAction::Stay) => (),
                Ok(TransferAction::Apply(raw)) => {
                    draft.cards.edit(&mut draft.value, Edit::Import(raw));
                    draft.transfer = None;
                    draft.from_import = false;
                    self.library.error = None;
                }
                Ok(TransferAction::Cancel) => {
                    self.cancel_transfer();
                }
                Ok(TransferAction::Done) => {
                    draft.transfer = None;
                    draft.from_import = false;
                    self.library.error = None;
                }
                Err(err) => self.library.error = Some(err.to_string()),
            }
            return;
        }

        let mut save = false;
        let mut copy = false;
        let mut reload = false;
        egui::Frame::new()
            .fill(Color32::from_rgb(23, 51, 46))
            .inner_margin(14)
            .corner_radius(10)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.heading("Deck editor");
                    if draft.dirty() || draft.value.revision == 0 {
                        ui.colored_label(Color32::GOLD, "Unsaved");
                    } else {
                        ui.label(format!("Saved · revision {}", draft.value.revision));
                    }
                    save = primary(ui, "Save").clicked();
                    draft.cards.undo(ui, &mut draft.value);
                    if draft.conflict {
                        reload = ui.button("Reload saved deck").clicked();
                        copy = ui.button("Save a copy").clicked();
                    }
                });
                let doc = &mut draft.value;
                ui.columns(3, |columns| {
                    field(
                        &mut columns[0],
                        "Deck title",
                        &mut doc.title,
                        "Name your deck",
                    );
                    field(&mut columns[1], "Folder", &mut draft.folder, "Unfiled");
                    field(
                        &mut columns[2],
                        "Format tag",
                        &mut doc.format_hint,
                        "Legacy",
                    );
                });
                let [main, side] = draft.cards.totals(&draft.value);
                let can_export = draft.list_ready();
                let doc = &mut draft.value;
                ui.horizontal_wrapped(|ui| {
                    ui.strong(format!("{main} main · {side} sideboard"));
                    if doc.unresolved.is_some() {
                        ui.colored_label(
                            Color32::GOLD,
                            "Unresolved import. Counts reflect the last parsed list.",
                        );
                    }
                    if ui.button("Import or edit text").clicked() {
                        let text = doc.unresolved.clone().unwrap_or_else(|| {
                            if doc.deck.main.is_empty() && doc.deck.sideboard.is_empty() {
                                String::new()
                            } else {
                                doc.deck.text()
                            }
                        });
                        draft.transfer = Some(Transfer::import(text));
                    }
                    if ui
                        .add_enabled(can_export, egui::Button::new("Export text"))
                        .clicked()
                    {
                        draft.transfer = Some(Transfer::Export(String::new()));
                    }
                });
            });
        let doc = &mut draft.value;
        draft.cards.show(ui, doc);
        if reload {
            let id = doc.id.clone();
            match self.library.store().and_then(|store| store.load(&id)) {
                Ok(current) if !current.trashed => {
                    self.library.draft = Some(Draft::open(current, false));
                    self.library.error = None;
                }
                _ => {
                    self.library.error =
                        Some("Deck unavailable. Save your changes as a copy.".into())
                }
            }
        } else if save || copy {
            self.save_draft(copy, Exit::Back, ui.ctx());
        }
    }
}

enum TransferAction {
    Apply(String),
    Stay,
    Done,
    Cancel,
}

impl Transfer {
    fn import(raw: String) -> Self {
        Self::Import {
            path: String::new(),
            raw,
            error: None,
            preview: None,
        }
    }

    fn show(&mut self, ui: &mut Ui, doc: &mut DeckDocument) -> Result<TransferAction, Error> {
        if ui.button("Cancel").clicked() {
            return Ok(TransferAction::Cancel);
        }
        match self {
            Self::Export(path) => {
                ui.heading("Export plain text");
                ui.label(EXPORT_WARNING);
                field(ui, "New file path", path, "/path/to/new-list.txt");
                if ui
                    .add_enabled(!path.trim().is_empty(), egui::Button::new("Confirm export"))
                    .clicked()
                {
                    doc.export(Path::new(path), true)?;
                    return Ok(TransferAction::Done);
                }
            }
            Self::Import {
                path,
                raw,
                error,
                preview,
            } => {
                ui.heading("Import preview");
                ui.label("Use MTGO or Goldfish text. Paste one quantity and name per line. Use Sideboard or SB: for reserves.");
                field(ui, "Import file", path, "/path/to/list.txt");
                if ui
                    .add_enabled(!path.trim().is_empty(), egui::Button::new("Read file"))
                    .clicked()
                {
                    match read_list(path) {
                        Ok(text) => {
                            *raw = text;
                            *error = None;
                            *preview = None;
                        }
                        Err(e) => *error = Some(format!("Cannot read file. {e}")),
                    }
                }
                if let Some(error) = error.as_ref() {
                    ui.colored_label(Color32::LIGHT_RED, error);
                }
                let label = ui.label("List text");
                // Fit the seven requested rows plus the input frame at large text sizes.
                let height = (8. * ui.text_style_height(&egui::TextStyle::Body)).max(172.);
                let changed = egui::ScrollArea::vertical()
                    .id_salt("import-text")
                    .min_scrolled_height(height)
                    .max_height(height)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(raw)
                                .background_color(Color32::from_rgb(25, 35, 40))
                                .desired_rows(7)
                                .desired_width(f32::INFINITY),
                        )
                        .labelled_by(label.id)
                        .changed()
                    })
                    .inner;
                if changed {
                    *error = None;
                    *preview = None;
                }
                if raw.trim().is_empty() || error.is_some() {
                    return Ok(TransferAction::Stay);
                }
                let computed = preview.get_or_insert_with(|| match parse_import(raw) {
                    Ok(deck) => {
                        let [main, side] = [&deck.main, &deck.sideboard]
                            .map(|s| s.values().map(|n| u64::from(*n)).sum::<u64>());
                        ImportPreview::Valid { main, side }
                    }
                    Err(e) => {
                        let line_text = match &e {
                            mtg_cards::ImportError::Syntax { line, .. } => {
                                raw.lines().nth(line - 1).map(str::to_owned)
                            }
                            _ => None,
                        };
                        ImportPreview::Invalid {
                            message: e.to_string(),
                            line_text,
                        }
                    }
                });
                let valid = match computed {
                    ImportPreview::Valid { main, side } => {
                        ui.strong(format!("Preview · {main} main · {side} sideboard"));
                        ui.label("Apply replaces this draft’s list, display order and printing choices. Save separately to update the library.");
                        true
                    }
                    ImportPreview::Invalid { message, line_text } => {
                        ui.colored_label(Color32::LIGHT_RED, message.as_str());
                        if let Some(row) = line_text.as_deref() {
                            ui.monospace(row);
                        }
                        ui.label("You can keep this input for correction. The previous list will remain unavailable for play until resolved.");
                        false
                    }
                };
                if primary(
                    ui,
                    if valid {
                        "Apply"
                    } else {
                        "Apply as unresolved draft"
                    },
                )
                .clicked()
                {
                    return Ok(TransferAction::Apply(std::mem::take(raw)));
                }
            }
        }
        Ok(TransferAction::Stay)
    }
}

fn read_list(path: &str) -> io::Result<String> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("Choose a regular text file."));
    }
    io::read_to_string(file)
}
