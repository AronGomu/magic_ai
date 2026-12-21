//! Zone panels borrow only the current projection. Retained state describes a
//! view (seat, zone, sort, filter and size), never the cards it used to contain.
use super::{
    ACCENT, Board, BoardState, Definitions, Detail, Drawer, Id, Player, PublicObject, Search,
    Target, Ui, Zone, egui, player, region, scroll,
};
use std::cmp::Reverse;

#[derive(Default)]
pub(super) struct Options {
    sort: Sort,
    size: i8,
    tools: bool,
    search: Search,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Sort {
    #[default]
    Original,
    Recent,
    Name,
    Mana,
    Type,
}

pub(super) struct Pin {
    seat: Player,
    zone: Zone,
    options: Options,
    pub(super) opener: Option<Id>,
}

impl Board<'_> {
    fn zone_cards(&self, seat: Player, zone: Zone) -> (usize, Vec<&PublicObject>) {
        let state = &self.view.state;
        let in_zone = |c: &&PublicObject| c.owner == seat && c.zone == zone;
        match zone {
            // A public top-card reveal is a past event, not an ordered library.
            Zone::Library => (state.library_sizes[seat.index()], Vec::new()),
            Zone::Hand => {
                let cards = if state.actor == seat {
                    &state.own_hand[..]
                } else {
                    self.inspected.unwrap_or(&self.view.revealed_hand)
                };
                (
                    state.hand_sizes[seat.index()],
                    cards.iter().filter(in_zone).collect(),
                )
            }
            _ => {
                let cards: Vec<_> = state.public_objects.iter().filter(in_zone).collect();
                (cards.len(), cards)
            }
        }
    }

    pub(super) fn zone_buttons(&self, ui: &mut Ui, seat: Player, state: &mut BoardState) {
        let directory = state.drawer == Some(Drawer::Zones);
        for (zone, title) in [
            (Zone::Graveyard, "graveyard"),
            (Zone::Exile, "exile"),
            (Zone::Hand, "hand"),
            (Zone::Library, "library"),
        ] {
            if !directory && matches!(zone, Zone::Library | Zone::Hand) {
                continue;
            }
            let (total, cards) = self.zone_cards(seat, zone);
            let name = format!("{} {title} ({total})", player(seat));
            let button = if directory {
                ui.horizontal_wrapped(|ui| {
                    let button = ui.button(name);
                    ui.weak(format!("{total} total · {} visible", cards.len()));
                    button
                })
                .inner
            } else {
                ui.small_button(name)
            };
            state.toggle(&button, Drawer::Zone(seat, zone), false);
        }
    }

    pub(super) fn zone_panel(
        &self,
        ui: &mut Ui,
        seat: Player,
        zone: Zone,
        state: &mut BoardState,
        defs: &Definitions,
    ) {
        let mut options = std::mem::take(&mut state.zone);
        let mut pin = false;
        ui.horizontal_wrapped(|ui| {
            ui.strong(format!("{} · {zone:?}", player(seat)));
            pin = ui
                .button(if state.pin.is_some() {
                    "Replace pin"
                } else {
                    "Pin zone"
                })
                .clicked();
            if ui.button("All zones").clicked() {
                state.drawer = Some(Drawer::Zones);
            }
        });
        if pin {
            state.pin = Some(Pin {
                seat,
                zone,
                options,
                opener: state.opener.take(),
            });
            state.drawer = None;
            ui.ctx().request_repaint();
            return;
        }
        self.zone_list(ui, (seat, zone), &mut options, state, defs);
        if state.drawer == Some(Drawer::Zone(seat, zone)) {
            state.zone = options;
        }
    }

    pub(super) fn pinned(&self, ui: &mut Ui, state: &mut BoardState, defs: &Definitions) {
        let Some(mut pin) = state.pin.take() else {
            return;
        };
        let bounds = ui.available_rect_before_wrap();
        let mut tray = bounds;
        let mut field = bounds;
        let body = ui.text_style_height(&egui::TextStyle::Body);
        let share = 0.48 + 0.06 * f32::from(pin.options.size);
        if bounds.width() > body * 32. {
            tray.min.x = bounds.right() - bounds.width() * share;
            field.max.x = tray.left() - 6.;
        } else {
            tray.max.y = bounds.top() + bounds.height() * share;
            field.min.y = tray.bottom() + 6.;
        }
        let mut close = false;
        let mut restore = false;
        let mut panel = region(ui, "pinned-zone", tray);
        scroll(&mut panel, "tray", |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().button_padding = egui::vec2(4., 1.);
                ui.small(format!("P{} · {:?}", pin.seat.index() + 1, pin.zone));
                close = ui.small_button("Close zone").clicked();
                restore = ui.small_button("Unpin zone").clicked();
            });
            self.zone_list(ui, (pin.seat, pin.zone), &mut pin.options, state, defs);
        });
        if close {
            state.restore = pin.opener;
        } else if restore {
            state.drawer = Some(Drawer::Zone(pin.seat, pin.zone));
            state.opener = pin.opener;
            state.zone = pin.options;
        } else {
            state.pin = Some(pin);
        }
        if close || restore {
            ui.ctx().request_repaint();
        }
        self.battlefield(&mut region(ui, "beside-pin", field), state, defs);
    }

    fn zone_list(
        &self,
        ui: &mut Ui,
        (seat, zone): (Player, Zone),
        options: &mut Options,
        state: &mut BoardState,
        defs: &Definitions,
    ) {
        let (total, mut cards) = self.zone_cards(seat, zone);
        let pinned = state.drawer.is_none();
        ui.horizontal_wrapped(|ui| {
            ui.small(format!("{total} total · {} visible", cards.len()));
            if pinned {
                ui.spacing_mut().button_padding = egui::vec2(4., 1.);
                if ui
                    .add_enabled(options.size > -1, egui::Button::new("Smaller").small())
                    .clicked()
                {
                    options.size -= 1;
                }
                if ui
                    .add_enabled(options.size < 2, egui::Button::new("Larger").small())
                    .clicked()
                {
                    options.size += 1;
                }
            }
            if pinned && !cards.is_empty() {
                let filtered = !options.search.text.is_empty() || options.sort != Sort::Original;
                let label = if filtered { "Filter on" } else { "Filters" };
                ui.toggle_value(&mut options.tools, egui::RichText::new(label).small());
            }
            if zone == Zone::Hand && seat != self.view.state.actor && !cards.is_empty() {
                ui.colored_label(
                    ACCENT,
                    if self.inspected.is_some() {
                        "Visible by private inspection"
                    } else {
                        "Currently revealed"
                    },
                );
            }
        });
        if cards.is_empty() {
            ui.weak(if total == 0 {
                "No cards in this zone"
            } else {
                "No cards visible"
            });
            return;
        }
        if !pinned || options.tools {
            options.search.show(ui, "Find card");
            ui.horizontal_wrapped(|ui| {
                ui.weak("Sort");
                for (sort, title) in [
                    (Sort::Original, "Zone order"),
                    (Sort::Recent, "Recent"),
                    (Sort::Name, "Name"),
                    (Sort::Mana, "Mana value"),
                    (Sort::Type, "Type"),
                ] {
                    ui.selectable_value(&mut options.sort, sort, title);
                }
            });
            if options.sort == Sort::Recent {
                ui.weak("Most recently seen first. Ties keep zone order.");
            }
        }
        let query = options.search.query();
        cards.retain(|c| c.card.to_lowercase().contains(&query));
        let types = |c: &PublicObject| {
            self.view
                .characteristics
                .get(&c.id)
                .map(|o| o.types.clone())
                .or_else(|| defs.get(&c.card).map(|d| d.card_types()))
                .map(|types| {
                    types
                        .into_iter()
                        .map(|t| format!("{t:?}"))
                        .collect::<Vec<_>>()
                        .join(" · ")
                })
        };
        let mana = |c: &PublicObject| defs.get(&c.card).map(|d| d.mana_value());
        match options.sort {
            Sort::Original => (),
            Sort::Recent => cards.sort_by_key(|c| Reverse(self.history.and_then(|h| h.seen(c.id)))),
            Sort::Name => cards.sort_by_cached_key(|c| c.card.to_lowercase()),
            Sort::Mana => cards.sort_by_key(|c| mana(c).unwrap_or(u32::MAX)),
            Sort::Type => cards.sort_by_cached_key(|c| {
                let types = types(c);
                (types.is_none(), types)
            }),
        }
        if cards.is_empty() {
            ui.weak("No visible cards match.");
        }
        for card in cards {
            ui.push_id((seat.index(), card.id.0), |ui| {
                let response = ui
                    .horizontal_wrapped(|ui| {
                        let button = ui.button(&card.card);
                        ui.weak(format!("#{}", card.id.0));
                        if let Some(value) = mana(card) {
                            ui.weak(format!("MV {value}"));
                        }
                        if let Some(label) = types(card) {
                            ui.weak(label);
                        }
                        button
                    })
                    .inner;
                let target = Target::Object(card.id);
                state.anchor(ui, target, response.rect);
                self.menu(ui, state, target);
                if response.clicked() {
                    state.selected = Some(card.id);
                    state.drawer = Some(Drawer::Info(Detail::Card));
                    if state.opener.is_none() {
                        state.opener = Some(response.id);
                    }
                    ui.ctx().request_repaint();
                }
            });
        }
    }
}
