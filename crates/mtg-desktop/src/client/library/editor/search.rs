use crate::{
    card_detail,
    deck_document::{
        CardIndex,
        edits::{Edit, Section},
    },
};
use eframe::egui::{self, Color32, Key, Modifiers, Ui};

#[derive(Default)]
pub(super) struct Search {
    pub text: String,
    pub destination: Section,
    selected: Option<usize>,
    cached_term: String,
    cached_index_ptr: usize,
    cached_choices: Vec<String>,
    cached_exact_match: Option<usize>,
    #[cfg(test)]
    suggestion_recomputes: usize,
}

fn parts(query: &str) -> Result<(u32, &str), &'static str> {
    if let Some((qty, term)) = query.trim().split_once(char::is_whitespace)
        && qty.bytes().all(|c| c.is_ascii_digit())
    {
        let n = qty
            .parse::<u32>()
            .ok()
            .filter(|n| *n > 0)
            .ok_or("Use a positive quantity up to 4294967295.")?;
        return Ok((n, term.trim()));
    }
    Ok((1, query.trim()))
}

impl Search {
    pub fn clear(&mut self) {
        self.text.clear();
        self.selected = None;
        self.cached_term.clear();
        self.cached_index_ptr = 0;
        self.cached_choices.clear();
        self.cached_exact_match = None;
    }

    fn refresh_choices(&mut self, index: &CardIndex, term: &str) {
        let index_ptr = std::ptr::from_ref(index) as usize;
        if self.cached_index_ptr == index_ptr && self.cached_term == term {
            return;
        }
        self.cached_term.clear();
        self.cached_term.push_str(term);
        self.cached_index_ptr = index_ptr;
        self.cached_choices.clear();
        self.cached_choices
            .extend(index.suggestions(term, 8).into_iter().map(str::to_owned));
        let term_lower = term.to_lowercase();
        self.cached_exact_match = self
            .cached_choices
            .iter()
            .position(|name| name.to_lowercase() == term_lower);
        #[cfg(test)]
        {
            self.suggestion_recomputes += 1;
        }
    }

    pub fn show(&mut self, ui: &mut Ui, index: Option<&CardIndex>) -> Option<Edit> {
        let id = ui.make_persistent_id("find-card");
        let (mut up, mut down, mut enter) = (false, false, false);
        if ui.memory(|m| m.has_focus(id)) && !self.text.trim().is_empty() {
            ui.input_mut(|input| {
                up = input.consume_key(Modifiers::NONE, Key::ArrowUp);
                down = input.consume_key(Modifiers::NONE, Key::ArrowDown);
                enter = input.consume_key(Modifiers::NONE, Key::Enter);
            });
        }
        let label = ui.label("Find a card");
        let edit = ui
            .add(
                egui::TextEdit::singleline(&mut self.text)
                    .id(id)
                    .hint_text("Name or quantity and name, e.g. 4 Lightning Bolt")
                    .desired_width(ui.available_width())
                    .background_color(Color32::from_rgb(25, 35, 40)),
            )
            .labelled_by(label.id);
        if edit.changed() {
            self.selected = None;
        }
        let Some(index) = index else {
            ui.weak("Indexing the offline card list…");
            return None;
        };
        if let Some(error) = &index.metadata_error {
            ui.colored_label(Color32::GOLD, error);
        }
        if self.text.trim().is_empty() {
            return None;
        }
        let (quantity, needs_refresh) = match parts(&self.text) {
            Ok((q, term)) => {
                let index_ptr = std::ptr::from_ref(index) as usize;
                (
                    q,
                    self.cached_index_ptr != index_ptr || self.cached_term != term,
                )
            }
            Err(message) => {
                ui.colored_label(Color32::LIGHT_RED, message);
                return None;
            }
        };
        if needs_refresh {
            let term = parts(&self.text).expect("validated query").1.to_owned();
            self.refresh_choices(index, &term);
        }
        if self.cached_choices.is_empty() {
            ui.label("No suggestions. Try another spelling or use text import.");
            return None;
        }
        let last = self.cached_choices.len() - 1;
        if self.selected.is_none() {
            self.selected = self
                .cached_exact_match
                .or((self.cached_choices.len() == 1).then_some(0));
        }
        if down {
            self.selected = Some(self.selected.map_or(0, |i| (i + 1).min(last)));
        }
        if up {
            self.selected = Some(self.selected.map_or(last, |i| i.saturating_sub(1)));
        }
        if self.selected.is_none() {
            ui.weak("Choose a result, or use the arrow keys and Enter.");
        }
        let mut chosen = None;
        for (i, name) in self.cached_choices.iter().enumerate() {
            let selected = self.selected == Some(i);
            let button = ui.selectable_label(
                selected,
                format!("Add {quantity} {name} to {}", self.destination.title()),
            );
            if selected && (up || down) {
                button.scroll_to_me(None);
            }
            if button.clicked() || (enter && selected) {
                chosen = Some(i);
            }
            button.on_hover_ui(|ui| {
                ui.set_max_width(380.);
                card_detail::show(ui, name, index.info(name));
            });
        }
        chosen.map(|i| {
            let name = self.cached_choices[i].clone();
            self.clear();
            edit.request_focus();
            Edit::Add(self.destination, name, quantity)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_frame(ctx: &egui::Context, search: &mut Search, index: Option<&CardIndex>) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1440.0, 960.0),
            )),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let _ = search.show(ui, index);
            });
        });
        let _ = ctx.tessellate(std::mem::take(&mut output.shapes), output.pixels_per_point);
        output.drop_without_applying_deltas();
    }

    #[test]
    fn only_a_leading_integer_and_separator_change_the_quantity() {
        assert_eq!(parts(" 4  Lightning Bo "), Ok((4, "Lightning Bo")));
        assert_eq!(parts("1996"), Ok((1, "1996")));
        assert_eq!(parts("Fire // Ice"), Ok((1, "Fire // Ice")));
        assert!(parts("0 Island").is_err());
        assert!(parts("4294967296 Island").is_err());
    }

    #[test]
    fn memoized_suggestions_update_on_index_ready_and_query_change_only() {
        let ctx = egui::Context::default();
        let index = CardIndex::spawn(|| {}).unwrap().recv().unwrap();
        let mut search = Search {
            text: "lightning b".into(),
            ..Default::default()
        };

        // Before index is ready, no suggestions are computed.
        run_frame(&ctx, &mut search, None);
        assert_eq!(search.suggestion_recomputes, 0);
        assert!(search.cached_choices.is_empty());

        // Once the index arrives, suggestions compute once and stay cached across steady frames.
        run_frame(&ctx, &mut search, Some(&index));
        assert_eq!(search.suggestion_recomputes, 1);
        assert!(search.cached_choices.iter().any(|c| c == "Lightning Bolt"));

        for _ in 0..5 {
            run_frame(&ctx, &mut search, Some(&index));
        }
        assert_eq!(search.suggestion_recomputes, 1);

        // Changing only the leading quantity keeps the same card term cached.
        search.text = "4 lightning b".into();
        run_frame(&ctx, &mut search, Some(&index));
        assert_eq!(search.suggestion_recomputes, 1);

        // Changing the search term recomputes suggestions once.
        search.text = "fire // ice".into();
        run_frame(&ctx, &mut search, Some(&index));
        assert_eq!(search.suggestion_recomputes, 2);
        assert_eq!(search.cached_choices, ["Fire // Ice"]);
        assert_eq!(search.cached_exact_match, Some(0));

        // Clearing resets cached choices and state.
        search.clear();
        assert!(search.cached_choices.is_empty());
        assert_eq!(search.cached_index_ptr, 0);
    }
}
