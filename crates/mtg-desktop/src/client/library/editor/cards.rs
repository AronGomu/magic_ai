use super::{
    checks::Checks,
    search::Search,
    view::{Group, Layout, OwnedProjection, PAGE, Sort, View},
};
use crate::{
    card_detail,
    deck_document::{
        CardIndex, DeckDocument,
        edits::{Edit, History, Section},
    },
};
use eframe::egui::{self, Color32, RichText, Sense, Ui};
use std::sync::{
    Arc,
    mpsc::{Receiver, TryRecvError},
};

#[derive(Clone, Copy, PartialEq, Eq)]
struct ProjectionKey {
    doc_rev: u64,
    sort: Sort,
    group: Group,
    expanded: bool,
    index_ready: bool,
    catalog_rev: u64,
}

#[derive(Default)]
pub(super) struct Cards {
    history: History,
    search: Search,
    checks: Checks,
    index: Option<Arc<CardIndex>>,
    task: Option<Receiver<Arc<CardIndex>>>,
    view: View,
    doc_rev: u64,
    projections: [Option<(ProjectionKey, Arc<OwnedProjection>)>; 2],
    totals_cache: Option<(u64, [u64; 2])>,
    scale: u16,
    pinned: Option<String>,
    reveal_pin: bool,
    printing: String,
    jump: Option<(Section, String)>,
    error: Option<String>,
}

#[derive(Clone)]
struct Drag(Section, String);

impl Cards {
    pub fn doc_rev(&self) -> u64 {
        self.doc_rev
    }

    pub fn totals(&mut self, doc: &DeckDocument) -> [u64; 2] {
        if let Some((rev, totals)) = self.totals_cache
            && rev == self.doc_rev
        {
            return totals;
        }
        let totals = doc.totals();
        self.totals_cache = Some((self.doc_rev, totals));
        totals
    }

    pub fn escape(&mut self) -> bool {
        if !self.search.text.is_empty() {
            self.search.clear();
            return true;
        }
        self.pinned.take().is_some()
    }

    pub fn edit(&mut self, doc: &mut DeckDocument, edit: Edit) {
        self.error = self.history.edit(doc, edit).err().map(|e| e.to_string());
        self.doc_rev = self.doc_rev.wrapping_add(1);
        self.view.page = [0; 2];
        if self.pinned.as_ref().is_some_and(|name| {
            !doc.deck.main.contains_key(name) && !doc.deck.sideboard.contains_key(name)
        }) {
            self.pinned = None;
        }
    }

    fn poll_index(&mut self, ui: &Ui) {
        if self.index.is_none() && self.task.is_none() {
            let ctx = ui.ctx().clone();
            match CardIndex::spawn(move || ctx.request_repaint()) {
                Ok(rx) => self.task = Some(rx),
                Err(err) => self.error = Some(err.to_string()),
            }
        }
        if let Some(rx) = &self.task {
            match rx.try_recv() {
                Ok(index) => {
                    self.index = Some(index);
                    self.task = None;
                }
                Err(TryRecvError::Disconnected) => {
                    self.task = None;
                    self.error = Some("Card index stopped.".into());
                }
                Err(TryRecvError::Empty) => (),
            }
        }
    }

    pub fn undo(&mut self, ui: &mut Ui, doc: &mut DeckDocument) {
        if ui
            .add_enabled(self.history.can_undo(), egui::Button::new("Undo list edit"))
            .clicked()
        {
            self.history.undo(doc);
            self.doc_rev = self.doc_rev.wrapping_add(1);
            self.view.page = [0; 2];
            self.error = None;
            self.pinned = None;
        }
    }

    pub fn show(&mut self, ui: &mut Ui, doc: &mut DeckDocument) {
        self.poll_index(ui);
        let mut action = None;
        if let Some((section, name)) = self.checks.show(ui, doc, self.doc_rev) {
            self.jump = Some((section, name));
            self.search.destination = section;
        }
        if let Some(error) = &self.error {
            ui.colored_label(Color32::LIGHT_RED, error);
        }
        egui::Frame::new()
            .fill(Color32::from_rgb(18, 30, 34))
            .inner_margin(12)
            .corner_radius(10)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.strong("Add or drop cards into");
                    for section in [Section::Main, Section::Sideboard] {
                        let button = ui.selectable_value(
                            &mut self.search.destination,
                            section,
                            section.title(),
                        );
                        if let Some(payload) = button.dnd_release_payload::<Drag>()
                            && payload.0 != section
                        {
                            action = Some(Edit::Move(payload.0, payload.1.clone(), 1));
                        }
                    }
                });
                if let Some(add) = self.search.show(ui, self.index.as_deref()) {
                    action = Some(add);
                }
                self.controls(ui);
            });
        if let Some(name) = self.pinned.clone() {
            let panel = egui::Frame::new()
                .fill(Color32::from_rgb(25, 49, 46))
                .corner_radius(10)
                .inner_margin(16)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if ui.button("Unpin details").clicked() {
                        self.pinned = None;
                    }
                    let lookup = self
                        .index
                        .as_ref()
                        .map(|i| i.lookup(&name, self.checks.catalog.as_ref()));
                    card_detail::show(ui, &name, lookup.as_ref().and_then(|v| v.metadata));
                    if let Some(lookup) = lookup {
                        ui.label(if lookup.defined {
                            "Runtime definition present"
                        } else {
                            "No deck runtime definition"
                        });
                        if let Some(card) = lookup.verdict {
                            ui.label(format!(
                                "Catalog implementation · {:?}",
                                card.implementation
                            ));
                        }
                    }
                    ui.collapsing("Local printing label", |ui| {
                        super::field(
                            ui,
                            "Printing label",
                            &mut self.printing,
                            "Local description",
                        );
                        ui.label("Applies to all copies of this name. Leave blank to clear.");
                        if ui.button("Apply label").clicked() {
                            action = Some(Edit::Printing(name.clone(), self.printing.clone()));
                        }
                    });
                });
            if std::mem::take(&mut self.reveal_pin) {
                panel.response.scroll_to_me_animation(
                    Some(egui::Align::Min),
                    egui::style::ScrollAnimation::none(),
                );
            }
        }
        let available = ui.available_width();
        if available >= 1080. {
            let room = available - ui.spacing().item_spacing.x;
            ui.horizontal_top(|ui| {
                for (zone, width) in [
                    (Section::Main, room * 0.65),
                    (Section::Sideboard, room * 0.35),
                ] {
                    ui.vertical(|ui| {
                        ui.set_width(width.floor());
                        if let Some(edit) = self.section(ui, zone, doc) {
                            action = Some(edit);
                        }
                    });
                }
            });
        } else if let Some(edit) = self.section(ui, self.search.destination, doc) {
            action = Some(edit);
        }
        if let Some(edit) = action {
            self.edit(doc, edit);
            ui.ctx().request_repaint();
        }
    }

    fn controls(&mut self, ui: &mut Ui) {
        if self.scale == 0 {
            self.scale = 128;
        }
        ui.horizontal_wrapped(|ui| {
            for (layout, label) in [
                (Layout::List, "List"),
                (Layout::Stacks, "Stacks"),
                (Layout::Gallery, "Gallery"),
            ] {
                ui.selectable_value(&mut self.view.layout, layout, label);
            }
            ui.separator();
            if ui.checkbox(&mut self.view.expanded, "Each copy").changed() {
                self.view.page = [0; 2];
            }
            ui.add(egui::Slider::new(&mut self.scale, 64..=240).text("Card size"));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Order");
            for (sort, label) in [
                (Sort::Name, "Name"),
                (Sort::Quantity, "Quantity"),
                (Sort::Custom, "Custom"),
            ] {
                ui.selectable_value(&mut self.view.sort, sort, label);
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Group");
            for (group, label) in [
                (Group::None, "None"),
                (Group::Mana, "Mana"),
                (Group::Type, "Type"),
                (Group::Color, "Color"),
                (Group::Rarity, "Rarity"),
            ] {
                let available = self.index.is_some() || group == Group::None;
                let option = egui::Button::selectable(self.view.group == group, label);
                if ui.add_enabled(available, option).clicked() {
                    self.view.group = group;
                }
            }
        });
    }

    fn projection(&mut self, zone: Section, doc: &DeckDocument) -> Arc<OwnedProjection> {
        let key = ProjectionKey {
            doc_rev: self.doc_rev,
            sort: self.view.sort,
            group: self.view.group,
            expanded: self.view.expanded,
            index_ready: self.index.is_some(),
            catalog_rev: self.checks.catalog_rev(),
        };
        if let Some((cached_key, proj)) = &self.projections[zone as usize]
            && *cached_key == key
        {
            return Arc::clone(proj);
        }
        let proj = Arc::new(self.view.project_owned(
            doc,
            zone,
            self.index.as_deref(),
            self.checks.catalog.as_ref(),
        ));
        self.projections[zone as usize] = Some((key, Arc::clone(&proj)));
        proj
    }

    fn section(&mut self, ui: &mut Ui, zone: Section, doc: &DeckDocument) -> Option<Edit> {
        let projection = self.projection(zone, doc);
        let totals = self.totals(doc);
        let page = &mut self.view.page[zone as usize];
        let last = projection.len.saturating_sub(1) / PAGE;
        *page = (*page).min(last);
        let accent = if zone == Section::Main {
            Color32::from_rgb(157, 219, 192)
        } else {
            Color32::from_rgb(241, 203, 139)
        };
        let heading = ui.heading(
            RichText::new(format!("{} · {}", zone.title(), totals[zone as usize])).color(accent),
        );
        if let Some((section, name)) = &self.jump
            && *section == zone
        {
            if let Some(row) = projection
                .groups
                .iter()
                .flat_map(|(_, rows)| rows)
                .find(|r| r.name == *name)
            {
                *page = row.first / PAGE;
            } else {
                *page = 0;
                heading.scroll_to_me(None);
                self.jump = None;
            }
        }
        if last > 0 {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(*page > 0, egui::Button::new("Previous page"))
                    .clicked()
                {
                    *page -= 1;
                }
                ui.label(format!("Page {} of {}", *page + 1, last + 1));
                if ui
                    .add_enabled(*page < last, egui::Button::new("Next page"))
                    .clicked()
                {
                    *page += 1;
                }
            });
        }
        let start = PAGE * *page;
        let end = start + PAGE;
        if projection.len == 0 {
            ui.weak("No cards in this section.");
        }
        let expanded = self.view.expanded;
        let mut action = None;
        for (group, rows) in &projection.groups {
            let row_len = |r: &super::view::OwnedRow| if expanded { u64::from(r.count) } else { 1 };
            let first_idx = rows.partition_point(|r| r.first + row_len(r) <= start);
            if first_idx >= rows.len() || rows[first_idx].first >= end {
                continue;
            }
            let mut visible = Vec::with_capacity(PAGE as usize);
            for r in &rows[first_idx..] {
                if r.first >= end {
                    break;
                }
                let len = row_len(r);
                for cell in start.max(r.first)..end.min(r.first + len) {
                    visible.push((r, cell - r.first));
                }
            }
            if visible.is_empty() {
                continue;
            }
            if !group.is_empty() {
                ui.strong(group);
            }
            let columns = if self.view.layout == Layout::List {
                1
            } else {
                let gap = ui.spacing().item_spacing.x;
                ((ui.available_width() + gap) / (f32::from(self.scale) + 128. + gap))
                    .floor()
                    .max(1.) as usize
            };
            for cells in visible.chunks(columns) {
                ui.columns(columns, |cols| {
                    for (ui, &(row, copy)) in cols.iter_mut().zip(cells) {
                        let response = ui
                            .push_id((zone, row.name.as_str(), copy), |ui| {
                                if let Some(edit) =
                                    self.row(ui, zone, doc, &row.name, row.count, copy)
                                {
                                    action = Some(edit);
                                }
                            })
                            .response;
                        if self
                            .jump
                            .as_ref()
                            .is_some_and(|(z, n)| *z == zone && n == &row.name)
                        {
                            response.scroll_to_me_animation(
                                Some(egui::Align::Center),
                                egui::style::ScrollAnimation::none(),
                            );
                            self.jump = None;
                        }
                    }
                });
            }
        }
        action
    }

    fn row(
        &mut self,
        ui: &mut Ui,
        zone: Section,
        doc: &DeckDocument,
        name: &str,
        count: u32,
        copy: u64,
    ) -> Option<Edit> {
        let metadata = self
            .index
            .as_ref()
            .and_then(|i| i.lookup(name, self.checks.catalog.as_ref()).metadata);
        let layout = self.view.layout;
        let width = ui.available_width();
        let shown = if self.view.expanded {
            format!("{} / {count}", copy + 1)
        } else {
            format!("{count}×")
        };
        let mut action = None;
        let tint = match metadata
            .and_then(|m| m.colors.as_ref())
            .and_then(|colors| colors.first())
            .map(String::as_str)
        {
            Some("R") => Color32::from_rgb(204, 107, 79),
            Some("G") => Color32::from_rgb(87, 164, 119),
            Some("W") => Color32::from_rgb(240, 209, 147),
            Some("U") => Color32::from_rgb(92, 162, 200),
            Some("B") => Color32::from_rgb(176, 143, 195),
            _ => Color32::from_rgb(133, 160, 156),
        };
        let mut draw = |ui: &mut Ui| {
            let mut title = |ui: &mut Ui| {
                ui.colored_label(tint, RichText::new(&shown).strong());
                let b = ui.add(
                    egui::Button::new(RichText::new(name).strong())
                        .min_size(egui::vec2(0., f32::from(self.scale) / 4.))
                        .wrap()
                        .sense(Sense::click_and_drag()),
                );
                b.dnd_set_drag_payload(Drag(zone, name.to_owned()));
                if b.clicked() {
                    self.pinned = Some(name.into());
                    self.printing = doc
                        .printings
                        .get(name)
                        .and_then(|m| m.keys().next())
                        .cloned()
                        .unwrap_or_default();
                    self.reveal_pin = true;
                }
                let detail = |ui: &mut Ui| {
                    ui.set_max_width(360.);
                    card_detail::show(ui, name, metadata);
                };
                if b.has_focus() && !b.clicked() {
                    egui::Tooltip::for_widget(&b).show(detail);
                } else {
                    b.on_hover_ui(detail);
                }
                if let Some(cost) = metadata
                    .and_then(|m| m.mana_cost.as_deref())
                    .filter(|s| !s.is_empty())
                {
                    ui.monospace(cost);
                }
                if let Some(labels) = doc.printings.get(name) {
                    for (id, qty) in labels {
                        ui.weak(format!("{qty} · {id}"));
                    }
                }
            };
            let mut buttons = |ui: &mut Ui| {
                if ui.button("+").clicked() {
                    action = Some(Edit::Add(zone, name.into(), 1));
                }
                if ui.button("−").clicked() {
                    action = Some(Edit::Remove(zone, name.into(), 1));
                }
                if ui.button(format!("To {}", zone.other().title())).clicked() {
                    action = Some(Edit::Move(zone, name.into(), 1));
                }
                if count > 1 && ui.button("Move all").clicked() {
                    action = Some(Edit::Move(zone, name.into(), count));
                }
                if self.view.sort == Sort::Custom && self.view.group == Group::None {
                    if ui.button("Earlier").clicked() {
                        action = Some(Edit::Earlier(zone, name.into()));
                    }
                    if ui.button("Later").clicked() {
                        action = Some(Edit::Later(zone, name.into()));
                    }
                }
            };
            if layout == Layout::List {
                ui.horizontal_wrapped(|ui| {
                    title(ui);
                    buttons(ui);
                });
                ui.separator();
            } else {
                ui.set_width((width - 22.).max(60.));
                ui.horizontal_wrapped(title);
                if layout == Layout::Gallery {
                    ui.separator();
                    ui.strong(
                        metadata
                            .and_then(|info| info.type_line.as_deref())
                            .unwrap_or("Type unavailable"),
                    );
                    let text = metadata.and_then(|info| {
                        info.oracle_text
                            .as_deref()
                            .or_else(|| info.card_faces.first()?.oracle_text.as_deref())
                    });
                    ui.label(text.unwrap_or("Open for details."));
                } else if count > 1 && !self.view.expanded {
                    for _ in 1..count.min(4) {
                        let (rect, _) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), 3.),
                            Sense::hover(),
                        );
                        ui.painter().rect_filled(rect, 1., tint.gamma_multiply(0.7));
                    }
                }
                ui.horizontal_wrapped(buttons);
            }
        };
        if layout == Layout::List {
            draw(ui);
        } else {
            egui::Frame::new()
                .fill(Color32::from_rgb(23, 40, 41))
                .corner_radius(8)
                .stroke(egui::Stroke::new(1.5, tint))
                .inner_margin(9)
                .show(ui, draw);
        }
        action
    }
}
