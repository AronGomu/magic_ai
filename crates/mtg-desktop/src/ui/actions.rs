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
        self.offers
            .is_some_and(|(_, o)| o.choices.iter().any(|c| c.on == at))
    }

    pub(super) fn menu(&self, ui: &mut Ui, state: &mut BoardState, at: Target) {
        let Some((scope, offers)) = self.offers else {
            return;
        };
        let object = match at {
            Target::Object(id) => ("object", id.0),
            Target::Player(p) => ("player", p.index() as u64),
        };
        for (i, c) in offers
            .choices
            .iter()
            .enumerate()
            .filter(|(_, c)| c.on == at)
        {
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

    pub(super) fn overlay(&self, ui: &Ui, state: &BoardState) {
        let Some((_, offers)) = self.offers else {
            return;
        };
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
                if offers
                    .links
                    .iter()
                    .filter(|l| l.to == link.to)
                    .nth(1)
                    .is_some()
                {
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
