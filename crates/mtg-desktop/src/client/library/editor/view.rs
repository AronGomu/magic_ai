//! List, stack and gallery share exact counts and one bounded projection.
use crate::deck_document::{CardIndex, CardInfo, DeckDocument, edits::Section};
use mtg_cards::Catalog;
use std::collections::{BTreeMap, HashMap};

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
pub(super) enum Layout {
    #[default]
    List,
    Stacks,
    Gallery,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
pub(super) enum Sort {
    #[default]
    Name,
    Quantity,
    Custom,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
pub(super) enum Group {
    #[default]
    None,
    Mana,
    Type,
    Color,
    Rarity,
}

#[derive(Default, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Header {
    #[default]
    None,
    Lands,
    Mana(u32),
    Named(String),
    Unknown,
}

impl Header {
    fn label(self) -> String {
        match self {
            Self::None => String::new(),
            Self::Lands => "Lands".into(),
            Self::Mana(5) => "Mana value 5+".into(),
            Self::Mana(n) => format!("Mana value {n}"),
            Self::Named(s) => s,
            Self::Unknown => "Unavailable".into(),
        }
    }
}

impl Group {
    fn header(self, info: Option<&CardInfo>) -> Header {
        if self == Self::None {
            return Header::None;
        }
        let Some(info) = info else {
            return Header::Unknown;
        };
        let types = info
            .type_line
            .as_deref()
            .or_else(|| info.card_faces.first()?.type_line.as_deref())
            .map(|s| {
                s.split(" // ")
                    .next()
                    .unwrap_or("")
                    .split(" — ")
                    .next()
                    .unwrap_or("")
            });
        let has_type = |ty: &str| types.is_some_and(|s| s.split_whitespace().any(|t| t == ty));
        let label = match self {
            Self::Mana if has_type("Land") => return Header::Lands,
            Self::Mana => {
                return info
                    .cmc
                    .map_or(Header::Unknown, |v| Header::Mana((v as u32).min(5)));
            }
            Self::Color => info.colors.as_ref().map(|colors| {
                if colors.is_empty() {
                    "Colorless".to_owned()
                } else {
                    colors.join(" · ")
                }
            }),
            Self::Rarity => info.rarity.clone(),
            Self::Type => [
                "Land",
                "Creature",
                "Planeswalker",
                "Battle",
                "Artifact",
                "Enchantment",
                "Instant",
                "Sorcery",
            ]
            .into_iter()
            .find(|ty| has_type(ty))
            .map(str::to_owned)
            .or_else(|| types.map(str::to_owned)),
            Self::None => unreachable!(),
        };
        label.map_or(Header::Unknown, Header::Named)
    }
}

#[cfg(test)]
pub(super) struct Row<'a> {
    pub name: &'a str,
    pub count: u32,
    pub first: u64,
}

#[cfg(test)]
pub(super) struct Projection<'a> {
    pub groups: Vec<(String, Vec<Row<'a>>)>,
    pub len: u64,
}

pub(super) struct OwnedRow {
    pub name: String,
    pub count: u32,
    pub first: u64,
}

pub(super) struct OwnedProjection {
    pub groups: Vec<(String, Vec<OwnedRow>)>,
    pub len: u64,
}

pub(super) const PAGE: u64 = 36;

#[derive(Default, Clone, Copy)]
pub(super) struct View {
    pub layout: Layout,
    pub sort: Sort,
    pub group: Group,
    pub expanded: bool,
    pub page: [u64; 2],
}

impl View {
    pub fn project_owned(
        &self,
        doc: &DeckDocument,
        section: Section,
        index: Option<&CardIndex>,
        catalog: Option<&Catalog>,
    ) -> OwnedProjection {
        let mut groups = BTreeMap::<Header, Vec<OwnedRow>>::new();
        for (name, &count) in section.rows(&doc.deck) {
            let info = if self.group == Group::None {
                None
            } else {
                index.and_then(|i| i.lookup(name, catalog).metadata)
            };
            groups
                .entry(self.group.header(info))
                .or_default()
                .push(OwnedRow {
                    name: name.clone(),
                    count,
                    first: 0,
                });
        }
        let order_rank: Option<HashMap<&str, usize>> =
            (self.sort == Sort::Custom && doc.order.len() > 64).then(|| {
                let mut map = HashMap::with_capacity(doc.order.len());
                for (i, k) in doc.order.iter().enumerate() {
                    map.entry(k.as_str()).or_insert(i);
                }
                map
            });
        let mut len = 0u64;
        let groups = groups
            .into_iter()
            .map(|(header, mut rows)| {
                match self.sort {
                    Sort::Name => (),
                    Sort::Quantity => rows.sort_by_key(|r| std::cmp::Reverse(r.count)),
                    Sort::Custom => {
                        if let Some(rank) = &order_rank {
                            rows.sort_by_key(|r| {
                                rank.get(r.name.as_str()).copied().unwrap_or(usize::MAX)
                            });
                        } else {
                            rows.sort_by_cached_key(|r| {
                                doc.order
                                    .iter()
                                    .position(|k| k == &r.name)
                                    .unwrap_or(usize::MAX)
                            });
                        }
                    }
                }
                for row in &mut rows {
                    row.first = len;
                    len += if self.expanded {
                        u64::from(row.count)
                    } else {
                        1
                    };
                }
                (header.label(), rows)
            })
            .collect();
        OwnedProjection { groups, len }
    }

    #[cfg(test)]
    pub fn project<'a>(
        &self,
        doc: &'a DeckDocument,
        section: Section,
        index: Option<&CardIndex>,
        catalog: Option<&Catalog>,
    ) -> Projection<'a> {
        let mut groups = BTreeMap::<Header, Vec<_>>::new();
        for (name, &count) in section.rows(&doc.deck) {
            let info = if self.group == Group::None {
                None
            } else {
                index.and_then(|i| i.lookup(name, catalog).metadata)
            };
            groups
                .entry(self.group.header(info))
                .or_default()
                .push(Row {
                    name,
                    count,
                    first: 0,
                });
        }
        let order_rank: Option<HashMap<&str, usize>> =
            (self.sort == Sort::Custom && doc.order.len() > 64).then(|| {
                let mut map = HashMap::with_capacity(doc.order.len());
                for (i, k) in doc.order.iter().enumerate() {
                    map.entry(k.as_str()).or_insert(i);
                }
                map
            });
        let mut len = 0u64;
        let groups = groups
            .into_iter()
            .map(|(header, mut rows)| {
                match self.sort {
                    Sort::Name => (),
                    Sort::Quantity => rows.sort_by_key(|r| std::cmp::Reverse(r.count)),
                    Sort::Custom => {
                        if let Some(rank) = &order_rank {
                            rows.sort_by_key(|r| rank.get(r.name).copied().unwrap_or(usize::MAX));
                        } else {
                            rows.sort_by_cached_key(|r| {
                                doc.order
                                    .iter()
                                    .position(|k| k == r.name)
                                    .unwrap_or(usize::MAX)
                            });
                        }
                    }
                }
                for row in &mut rows {
                    row.first = len;
                    len += if self.expanded {
                        u64::from(row.count)
                    } else {
                        1
                    };
                }
                (header.label(), rows)
            })
            .collect();
        Projection { groups, len }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deck_document::edits::{Edit, History};

    #[test]
    fn all_views_preserve_bytes_and_bound_expanded_counts() {
        let index = CardIndex::spawn(|| {}).unwrap().recv().unwrap();
        let mut doc = DeckDocument::new("Rows").unwrap();
        doc.replace_text("4294967295 Island\n1 Lightning Bolt\n1 Black Lotus\n1 Unknown\n1 Force of Will\nSB: 2 Forest".into()).unwrap();
        let bytes = doc.deck.text();
        let mut history = History::default();
        history
            .edit(
                &mut doc,
                Edit::Earlier(Section::Main, "Lightning Bolt".into()),
            )
            .unwrap();
        let order = doc.order.clone();
        let mut view = View::default();
        for layout in [Layout::List, Layout::Stacks, Layout::Gallery] {
            view.layout = layout;
            for sort in [Sort::Name, Sort::Quantity, Sort::Custom] {
                view.sort = sort;
                for group in [
                    Group::None,
                    Group::Mana,
                    Group::Type,
                    Group::Color,
                    Group::Rarity,
                ] {
                    view.group = group;
                    for expanded in [false, true] {
                        view.expanded = expanded;
                        let p = view.project(&doc, Section::Main, Some(&index), None);
                        assert_eq!(p.len, if expanded { u32::MAX as u64 + 4 } else { 5 });
                        assert_eq!(
                            p.groups.iter().map(|(_, rows)| rows.len()).sum::<usize>(),
                            5
                        );
                        if group == Group::Mana {
                            assert_eq!(
                                p.groups.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(),
                                [
                                    "Lands",
                                    "Mana value 0",
                                    "Mana value 1",
                                    "Mana value 5+",
                                    "Unavailable"
                                ]
                            );
                        }
                        if group == Group::None && sort == Sort::Custom {
                            assert_eq!(p.groups[0].1[2].name, "Lightning Bolt");
                        }
                    }
                }
            }
        }
        assert_eq!(doc.deck.text(), bytes);
        assert_eq!(doc.order, order);
    }

    #[test]
    fn custom_sort_large_order_map_matches_linear_order_and_owned_projection() {
        let mut doc = DeckDocument::new("Cube").unwrap();
        for i in 0..120 {
            let name = format!("Card {i:03}");
            doc.deck.main.insert(name.clone(), (i % 4 + 1) as u32);
            doc.order.push(name);
        }
        doc.order.reverse();
        // Add a duplicate entry to confirm first-occurrence semantics.
        doc.order.push("Card 119".into());

        let view = View {
            sort: Sort::Custom,
            group: Group::None,
            ..Default::default()
        };
        let borrowed = view.project(&doc, Section::Main, None, None);
        let owned = view.project_owned(&doc, Section::Main, None, None);
        assert_eq!(borrowed.len, 120);
        assert_eq!(owned.len, 120);
        let borrowed_names: Vec<&str> = borrowed.groups[0].1.iter().map(|r| r.name).collect();
        let owned_names: Vec<&str> = owned.groups[0].1.iter().map(|r| r.name.as_str()).collect();
        let expected: Vec<String> = (0..120).rev().map(|i| format!("Card {i:03}")).collect();
        assert_eq!(borrowed_names, expected);
        assert_eq!(owned_names, expected);
    }
}
