//! Only presentation comes back from the board. The play host resolves
//! the index against the decisions it offered on this very paint.
use super::{ACCENT, BG, Board, BoardState, MINT, Rect, Ui, egui};
use mtg_core::game::Target;

impl BoardState {
    pub(crate) fn take_choice(&mut self) -> Option<usize> {
        self.chosen.take()
    }

    pub(super) fn anchor(&mut self, ui: &Ui, at: Target, rect: Rect) {
        let visible = rect.intersect(ui.clip_rect());
        if visible.width() >= 18. && visible.height() >= 18. {
            self.anchors.insert(at, visible);
        }
    }
}

impl Board<'_> {
    pub(super) fn actionable(&self, at: Target) -> bool {
        self.offers.is_some_and(|(_, o)| o.has_choices(at))
    }

    pub(super) fn menu(&self, ui: &mut Ui, state: &mut BoardState, at: Target) {
        let Some((scope, offers)) = self.offers else {
            return;
        };
        let object = match at {
            Target::Object(id) => ("object", id.0),
            Target::Player(p) => ("player", p.index() as u64),
        };
        for (i, c) in offers.choices_for(at) {
            let b = ui
                .push_id((scope, object, i, &c.label), |ui| {
                    ui.button(egui::RichText::new(format!("› {}", c.label)).color(MINT))
                })
                .inner;
            if b.clicked() {
                state.chosen = Some(i);
                ui.ctx().request_repaint();
            }
        }
    }

    pub(super) fn overlay(&self, ui: &mut Ui, state: &BoardState) {
        let Some((_, offers)) = self.offers else {
            return;
        };
        let target_key = |t: Target| match t {
            Target::Object(id) => (0u8, id.0),
            Target::Player(p) => (1u8, p.index() as u64),
        };
        let to_counts = (offers.links.len() > 8).then(|| {
            let mut counts = std::collections::HashMap::with_capacity(offers.links.len());
            for link in &offers.links {
                *counts.entry(target_key(link.to)).or_insert(0u32) += 1;
            }
            counts
        });
        for (i, link) in offers.links.iter().enumerate() {
            let Some(to) = state.anchors.get(&link.to) else {
                continue;
            };
            let end = to.right_top() + egui::vec2(-10., 10.);
            let mut marker = end;
            let painter = ui.painter();
            if let Some(from) = state.anchors.get(&link.from)
                && from != to
            {
                // Multiple blockers or attackers can share a destination. Number
                // the origins instead of painting several badges atop one another.
                let shared_destination = match &to_counts {
                    Some(counts) => counts.get(&target_key(link.to)).copied().unwrap_or(0) > 1,
                    None => offers
                        .links
                        .iter()
                        .filter(|l| l.to == link.to)
                        .nth(1)
                        .is_some(),
                };
                if shared_destination {
                    marker = from.right_top() + egui::vec2(-10., 10.);
                }
                let start = from.center_top();
                let direction = (end - start).normalized();
                let stroke = egui::Stroke::new(1.6, MINT.gamma_multiply(0.85));
                if start.distance(end) > 42. {
                    let head = end - direction * 42.;
                    painter.line_segment([start, head], stroke);
                    painter.arrow(head, direction * 32., stroke);
                } else {
                    painter.line_segment([start, end], stroke);
                }
            }
            painter.circle_filled(marker, 10., ACCENT);
            painter.text(
                marker,
                egui::Align2::CENTER_CENTER,
                (i + 1).to_string(),
                egui::FontId::proportional(14.),
                BG,
            );
        }
    }
}
