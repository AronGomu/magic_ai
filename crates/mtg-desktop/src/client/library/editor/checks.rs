//! Optional diagnostics for a working copy. A save never waits for catalog data.
use super::read_list;
use crate::deck_document::{DeckDocument, edits::Section};
use eframe::egui::{self, Color32, Ui};
use mtg_cards::Catalog;
use std::{
    collections::BTreeMap,
    sync::mpsc::{self, Receiver, TryRecvError},
};

#[derive(Default)]
pub(super) struct Checks {
    path: String,
    reading: Option<Receiver<Result<Catalog, String>>>,
    pub catalog: Option<Catalog>,
    error: Option<String>,
}

#[derive(Debug)]
struct Issue {
    text: String,
    links: Vec<(Section, String)>,
}

fn issues(doc: &DeckDocument, catalog: Option<&Catalog>) -> Vec<Issue> {
    let mut result = Vec::new();
    let [main, side] = doc.totals();
    for (count, zone, reason) in [
        (main, Section::Main, "at least 60"),
        (side, Section::Sideboard, "at most 15"),
    ] {
        if (zone == Section::Main && count < 60) || (zone == Section::Sideboard && count > 15) {
            result.push(Issue {
                text: format!("{} has {count} cards. Legacy needs {reason}.", zone.title()),
                links: vec![(zone, String::new())],
            });
        }
    }
    let Some(catalog) = catalog else {
        return result;
    };
    // Group only exact catalog identities. Unknown names do not share a limit.
    let mut identities = BTreeMap::new();
    for section in [Section::Main, Section::Sideboard] {
        for (name, &count) in section.rows(&doc.deck) {
            let Some(card) = catalog.cards.get(name) else {
                continue;
            };
            let Some(id) = card
                .oracle_id
                .as_deref()
                .filter(|s| !s.is_empty() && s.trim() == *s)
            else {
                continue;
            };
            let (total, limit, links) =
                identities
                    .entry(id)
                    .or_insert((0u64, card.copy_limit, Vec::new()));
            *total += u64::from(count);
            links.push((section, name.clone()));
            if *limit != card.copy_limit {
                *limit = None;
            } // The authoritative check reports inconsistent aliases.
        }
    }
    for (count, limit, links) in identities.into_values() {
        if let Some(max) = limit
            && count > u64::from(max)
        {
            result.push(Issue {
                text: format!("{count} copies across both sections. Catalog limit {max}."),
                links,
            });
        }
    }
    result
}

impl Checks {
    fn load(&mut self, ctx: egui::Context) {
        self.catalog = None;
        self.error = None;
        let path = self.path.clone();
        let (tx, rx) = mpsc::channel();
        self.reading = Some(rx);
        std::thread::spawn(move || {
            let data = read_list(&path).map_err(|e| e.to_string()).and_then(|s| {
                serde_json::from_str::<Catalog>(&s)
                    .map_err(|e| format!("Expected a play catalog. {e}"))
            });
            let _ = tx.send(data);
            ctx.request_repaint();
        });
    }

    pub fn show(&mut self, ui: &mut Ui, doc: &DeckDocument) -> Option<(Section, String)> {
        if let Some(rx) = &self.reading {
            let next = match rx.try_recv() {
                Ok(data) => Some(data),
                Err(TryRecvError::Disconnected) => {
                    Some(Err("Catalog reader stopped. Try again.".to_string()))
                }
                Err(TryRecvError::Empty) => None,
            };
            if let Some(data) = next {
                self.reading = None;
                match data {
                    Ok(value) => self.catalog = Some(value),
                    Err(error) => self.error = Some(error),
                }
            }
        }
        let mut jump = None;
        for issue in issues(doc, self.catalog.as_ref()) {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(Color32::GOLD, issue.text);
                for (section, name) in issue.links {
                    let label = format!("Show {} {name}", section.title())
                        .trim_end()
                        .to_owned();
                    if ui.button(label).clicked() {
                        jump = Some((section, name));
                    }
                }
            });
        }
        let verdict = self
            .catalog
            .as_ref()
            .map(|cat| doc.deck.validate_for_play(cat));
        let header = match &verdict {
            _ if self.reading.is_some() => "Reading catalog…",
            _ if self.error.is_some() => "Catalog unavailable",
            None => "Check a local catalog",
            Some(_) if doc.unresolved.is_some() => "Pending import · checking previous list only",
            Some(Ok(_)) => "Catalog checks passed · match review required",
            Some(Err(_)) => "Catalog issues · expand for details",
        };
        egui::CollapsingHeader::new(header)
            .id_salt("catalog-check")
            .show(ui, |ui| {
                if super::field(
                    ui,
                    "Check catalog path",
                    &mut self.path,
                    "Local play catalog JSON",
                ) {
                    self.reading = None;
                    self.catalog = None;
                    self.error = None;
                }
                let ready = !self.path.trim().is_empty() && self.reading.is_none();
                if ui
                    .add_enabled(ready, egui::Button::new("Check deck"))
                    .clicked()
                {
                    self.load(ui.ctx().clone());
                }
                if let Some(Err(e)) = verdict {
                    ui.label(e.to_string());
                }
                if let Some(err) = &self.error {
                    ui.colored_label(Color32::LIGHT_RED, err);
                }
                ui.weak("Match setup verifies both lists and runtime support.");
            });
        jump
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mtg_cards::{Card, Implementation};
    #[test]
    fn exact_sizes_and_identity_errors_link_to_each_section() {
        let mut doc = DeckDocument::new("Limits").unwrap();
        for n in [59, 60, 61] {
            for s in [10, 15, 16] {
                doc.replace_text(format!("{n} Forest\nSB: {s} Island"))
                    .unwrap();
                assert_eq!(
                    issues(&doc, None).len(),
                    usize::from(n < 60) + usize::from(s > 15)
                );
            }
        }
        doc.replace_text("56 Forest\n4 Bolt\nSB: 2 Alias".into())
            .unwrap();
        let card = Card {
            oracle_id: Some("same".into()),
            legacy_legal: Some(true),
            copy_limit: Some(4),
            implementation: Implementation::Validated,
        };
        let catalog = Catalog {
            cards: [("Bolt".into(), card.clone()), ("Alias".into(), card)].into(),
        };
        let result = issues(&doc, Some(&catalog));
        assert_eq!(result.len(), 1);
        assert!(result[0].text.contains("6 copies"));
        assert_eq!(
            result[0].links,
            [
                (Section::Main, "Bolt".into()),
                (Section::Sideboard, "Alias".into())
            ]
        );
    }
}
