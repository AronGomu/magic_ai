use super::{Browser, ClientApp, DeckDocument, Error, Route, field, primary};
use crate::deck_document::{EXPORT_WARNING, Folder, Id, parse_import};
use eframe::egui::{self, Color32, Ui};
use std::{fs::OpenOptions, io, os::unix::fs::OpenOptionsExt, path::Path};

pub(super) struct Draft {
    saved: DeckDocument,
    value: DeckDocument,
    folder: String,
    transfer: Option<Transfer>,
    from_import: bool,
    conflict: bool,
}

enum Transfer {
    Import {
        path: String,
        raw: String,
        error: Option<String>,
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
        }
    }

    fn dirty(&self) -> bool {
        self.value != self.saved
            || self.folder != self.saved.folder.as_ref().map_or("", |f| &f.name)
            || matches!(&self.transfer,Some(Transfer::Import{raw,..}) if !raw.is_empty())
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
        false
    }

    pub(in crate::client) fn save_draft(&mut self) -> bool {
        self.persist_draft(false)
    }

    fn persist_draft(&mut self, copy: bool) -> bool {
        let draft = self.library.draft.as_ref().expect("editor owns a draft");
        let result = draft.document(&self.library).and_then(|mut doc| {
            if copy {
                doc = doc.copy()?;
            }
            self.write(&mut doc)
        });
        match result {
            Ok(()) => {
                self.library.discard();
                true
            }
            Err(error) => {
                if matches!(
                    error,
                    Error::Conflict | Error::Version(_) | Error::Json(_) | Error::Sync(_)
                ) {
                    self.library.draft.as_mut().unwrap().conflict = true;
                }
                self.library.error = Some(error.to_string());
                false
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
        ui.horizontal_wrapped(|ui| {
            ui.heading("Deck editor");
            if draft.dirty() || draft.value.revision == 0 {
                ui.colored_label(Color32::GOLD, "Unsaved");
            } else {
                ui.label(format!("Saved · revision {}", draft.value.revision));
            }
            save = primary(ui, "Save").clicked();
            if draft.conflict {
                reload = ui.button("Reload saved deck").clicked();
                copy = ui.button("Save a copy").clicked();
            }
        });
        let doc = &mut draft.value;
        field(ui, "Deck title", &mut doc.title, "Name your deck");
        field(
            ui,
            "Folder",
            &mut draft.folder,
            "Use a folder name or leave blank for Unfiled",
        );
        field(ui, "Format tag", &mut doc.format_hint, "Legacy");
        let [main, side] = doc.totals();
        ui.strong(format!("{main} main · {side} sideboard"));
        if doc.unresolved.is_some() {
            ui.colored_label(
                Color32::GOLD,
                "Unresolved import. Counts reflect the last parsed list.",
            );
        }
        ui.horizontal_wrapped(|ui| {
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
                .add_enabled(doc.list().is_ok(), egui::Button::new("Export text"))
                .clicked()
            {
                draft.transfer = Some(Transfer::Export(String::new()));
            }
        });
        for (label, section) in [("Main", &doc.deck.main), ("Sideboard", &doc.deck.sideboard)] {
            ui.separator();
            ui.strong(label);
            for (name, count) in section {
                ui.label(format!("{count}  {name}"));
            }
        }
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
        } else if (save || copy) && self.persist_draft(copy) {
            self.shell.back();
        }
    }
}

enum TransferAction {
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
            Self::Import { path, raw, error } => {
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
                        }
                        Err(e) => *error = Some(format!("Cannot read file. {e}")),
                    }
                }
                if let Some(error) = error.as_ref() {
                    ui.colored_label(Color32::LIGHT_RED, error);
                }
                let label = ui.label("List text");
                let changed = egui::ScrollArea::vertical()
                    .id_salt("import-text")
                    .max_height(172.)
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
                }
                if raw.trim().is_empty() || error.is_some() {
                    return Ok(TransferAction::Stay);
                }
                let valid = match parse_import(raw) {
                    Ok(deck) => {
                        let [main, side] = [&deck.main, &deck.sideboard]
                            .map(|s| s.values().map(|n| u64::from(*n)).sum::<u64>());
                        ui.strong(format!("Preview · {main} main · {side} sideboard"));
                        ui.label("Apply replaces this draft’s list, display order and printing choices. Save separately to update the library.");
                        true
                    }
                    Err(e) => {
                        ui.colored_label(Color32::LIGHT_RED, e.to_string());
                        if let mtg_cards::ImportError::Syntax { line, .. } = e
                            && let Some(row) = raw.lines().nth(line - 1)
                        {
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
                    // replace_text retains invalid input alongside the previous list.
                    let _ = doc.replace_text(std::mem::take(raw));
                    return Ok(TransferAction::Done);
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
