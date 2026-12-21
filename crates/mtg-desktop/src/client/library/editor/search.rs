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
        let (quantity, term) = match parts(&self.text) {
            Ok(p) => p,
            Err(message) => {
                ui.colored_label(Color32::LIGHT_RED, message);
                return None;
            }
        };
        let choices = index.suggestions(term, 8);
        if choices.is_empty() {
            ui.label("No suggestions. Try another spelling or use text import.");
            return None;
        }
        let last = choices.len() - 1;
        if self.selected.is_none() {
            self.selected = choices
                .iter()
                .position(|name| name.to_lowercase() == term.to_lowercase())
                .or((choices.len() == 1).then_some(0));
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
        for (i, &name) in choices.iter().enumerate() {
            let selected = self.selected == Some(i);
            let button = ui.selectable_label(
                selected,
                format!("Add {quantity} {name} to {}", self.destination.title()),
            );
            if selected && (up || down) {
                button.scroll_to_me(None);
            }
            if button.clicked() || (enter && selected) {
                chosen = Some(name);
            }
            button.on_hover_ui(|ui| {
                ui.set_max_width(380.);
                card_detail::show(ui, name, index.info(name));
            });
        }
        chosen.map(|name| {
            self.clear();
            edit.request_focus();
            Edit::Add(self.destination, name.into(), quantity)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_leading_integer_and_separator_change_the_quantity() {
        assert_eq!(parts(" 4  Lightning Bo "), Ok((4, "Lightning Bo")));
        assert_eq!(parts("1996"), Ok((1, "1996")));
        assert_eq!(parts("Fire // Ice"), Ok((1, "Fire // Ice")));
        assert!(parts("0 Island").is_err());
        assert!(parts("4294967296 Island").is_err());
    }
}
