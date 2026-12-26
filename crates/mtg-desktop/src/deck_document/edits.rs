//! Edits are checked on an unpublished copy. Undo covers the list and its
//! annotations, leaving the title, storage revision and presentation intact.
use super::{DeckDocument, Error};
use mtg_cards::Deck;
use std::collections::{BTreeMap, HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Section {
    #[default]
    Main,
    Sideboard,
}

impl Section {
    pub fn other(self) -> Self {
        match self {
            Self::Main => Self::Sideboard,
            Self::Sideboard => Self::Main,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Main => "Main",
            Self::Sideboard => "Sideboard",
        }
    }

    pub fn rows(self, deck: &Deck) -> &BTreeMap<String, u32> {
        match self {
            Self::Main => &deck.main,
            Self::Sideboard => &deck.sideboard,
        }
    }

    fn change(self, deck: &mut Deck, name: &str, qty: u32, add: bool) -> Result<(), Error> {
        if qty == 0 {
            return Err(Error::Invalid("Use a positive quantity."));
        }
        let rows = match self {
            Self::Main => &mut deck.main,
            Self::Sideboard => &mut deck.sideboard,
        };
        let count = rows.get(name).copied().unwrap_or_default();
        let next = if add {
            count
                .checked_add(qty)
                .ok_or(Error::Invalid("Quantity overflow."))?
        } else {
            count
                .checked_sub(qty)
                .ok_or(Error::Invalid("There are too few copies."))?
        };
        if next == 0 {
            rows.remove(name);
        } else {
            rows.insert(name.to_owned(), next);
        }
        Ok(())
    }
}

#[derive(Debug)]
pub enum Edit {
    Add(Section, String, u32),
    Remove(Section, String, u32),
    Move(Section, String, u32),
    Earlier(Section, String),
    Later(Section, String),
    Printing(String, String),
    Import(String),
}

impl Edit {
    fn apply(self, doc: &mut DeckDocument) -> Result<(), Error> {
        if let Self::Import(raw) = self {
            // Invalid input is recoverable and undoable as one transaction.
            let _ = doc.replace_text(raw);
            return Ok(());
        }
        if doc.unresolved.is_some() {
            return Err(Error::Invalid("Resolve or undo the pending import first."));
        }
        match self {
            Self::Add(zone, name, n) => zone.change(&mut doc.deck, &name, n, true)?,
            Self::Remove(zone, name, n) => {
                zone.change(&mut doc.deck, &name, n, false)?;
                let remaining = copies(doc, &name);
                if remaining == 0 {
                    doc.order.retain(|entry| entry != &name);
                    doc.printings.remove(&name);
                } else if let Some(labels) = doc.printings.get_mut(&name) {
                    let mut left = remaining;
                    labels.retain(|_, count| {
                        *count = left.min(u64::from(*count)) as u32;
                        left -= u64::from(*count);
                        *count > 0
                    });
                }
            }
            Self::Move(from, name, n) => {
                from.change(&mut doc.deck, &name, n, false)?;
                from.other().change(&mut doc.deck, &name, n, true)?;
            }
            Self::Printing(name, label) => {
                if label.trim().is_empty() {
                    doc.printings.remove(&name);
                } else {
                    let n = u32::try_from(copies(doc, &name))
                        .map_err(|_| Error::Invalid("Too many copies for one printing."))?;
                    doc.printings
                        .insert(name, [(label.trim().to_owned(), n)].into());
                }
            }
            Self::Earlier(zone, ref name) | Self::Later(zone, ref name) => {
                if doc.order.len() > 64 || doc.deck.main.len() + doc.deck.sideboard.len() > 64 {
                    let mut missing = Vec::new();
                    {
                        let mut present: HashSet<&str> =
                            doc.order.iter().map(String::as_str).collect();
                        for key in doc.deck.main.keys().chain(doc.deck.sideboard.keys()) {
                            if present.insert(key.as_str()) {
                                missing.push(key.clone());
                            }
                        }
                    }
                    doc.order.extend(missing);
                } else {
                    for key in doc.deck.main.keys().chain(doc.deck.sideboard.keys()) {
                        if !doc.order.contains(key) {
                            doc.order.push(key.clone());
                        }
                    }
                }
                let index = doc
                    .order
                    .iter()
                    .position(|k| k == name)
                    .ok_or(Error::Invalid("Card missing."))?;
                let rows = zone.rows(&doc.deck);
                let mut candidates = doc
                    .order
                    .iter()
                    .enumerate()
                    .filter(|(_, key)| rows.contains_key(*key));
                let dest = if matches!(self, Self::Earlier(..)) {
                    candidates.rfind(|(i, _)| *i < index)
                } else {
                    candidates.find(|(i, _)| *i > index)
                };
                if let Some((dest, _)) = dest {
                    doc.order.swap(index, dest);
                }
            }
            Self::Import(_) => unreachable!(),
        }
        doc.validate()
    }
}

fn copies(doc: &DeckDocument, name: &str) -> u64 {
    [&doc.deck.main, &doc.deck.sideboard]
        .into_iter()
        .map(|m| u64::from(*m.get(name).unwrap_or(&0)))
        .sum()
}

#[derive(Default)]
pub struct History(VecDeque<DeckDocument>);

impl History {
    pub fn can_undo(&self) -> bool {
        !self.0.is_empty()
    }

    pub fn edit(&mut self, doc: &mut DeckDocument, edit: Edit) -> Result<(), Error> {
        let mut next = doc.clone();
        edit.apply(&mut next)?;
        if *doc != next {
            if self.0.len() == 64 {
                self.0.pop_front();
            }
            self.0.push_back(std::mem::replace(doc, next));
        }
        Ok(())
    }

    pub fn undo(&mut self, doc: &mut DeckDocument) {
        if let Some(before) = self.0.pop_back() {
            doc.deck = before.deck;
            doc.unresolved = before.unresolved;
            doc.order = before.order;
            doc.printings = before.printings;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Edit::*, Section::*, *};

    #[test]
    fn moves_and_pastes_are_individually_atomic_across_sections() {
        let mut doc = DeckDocument::new("Coast").unwrap();
        let mut history = History::default();
        history
            .edit(&mut doc, Import("60 Island\nSB: 10 Plains".into()))
            .unwrap();
        let original = doc.deck.clone();
        history
            .edit(&mut doc, Move(Main, "Island".into(), 5))
            .unwrap();
        assert_eq!(doc.totals(), [55, 15]);
        doc.title = "Updated".into();
        history.undo(&mut doc);
        assert_eq!(doc.deck, original);
        assert_eq!(doc.title, "Updated");
        history.edit(&mut doc, Import("invalid".into())).unwrap();
        assert!(doc.unresolved.is_some());
        history.undo(&mut doc);
        assert_eq!(doc.list().unwrap(), &original);
        history.undo(&mut doc);
        assert_eq!(doc.totals(), [0, 0]);
        assert!(!history.can_undo());
    }

    #[test]
    fn overflow_cannot_lose_cards_or_history_and_decoration_cannot_change_play() {
        let mut doc = DeckDocument::new("Draft").unwrap();
        doc.replace_text("1 Forest\nSB: 4294967295 Forest".into())
            .unwrap();
        let before = doc.clone();
        let mut h = History::default();
        for edit in [
            Move(Main, "Forest".into(), 1),
            Add(Sideboard, "Forest".into(), 1),
            Remove(Main, "Forest".into(), 2),
            Add(Main, "Forest".into(), 0),
        ] {
            assert!(h.edit(&mut doc, edit).is_err());
            assert_eq!(doc, before);
            assert!(!h.can_undo());
        }
        h.edit(&mut doc, Remove(Sideboard, "Forest".into(), u32::MAX))
            .unwrap();
        assert!(doc.deck.sideboard.is_empty());
        let bytes = doc.deck.text();
        h.edit(&mut doc, Printing("Forest".into(), "local favorite".into()))
            .unwrap();
        assert_eq!(doc.deck.text(), bytes);
        h.edit(&mut doc, Remove(Main, "Forest".into(), 1)).unwrap();
        assert!(doc.printings.is_empty());
    }
}
