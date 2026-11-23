//! Optional named-card exile from an owner's graveyard, hand and library.
//! Search visibility belongs in the caster-only resolution prompt, not View.
use super::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum NamedSearchScope {
    #[default]
    All,
    HandAndGraveyard,
    Library,
}

impl NamedSearchScope {
    pub(super) fn is_all(&self) -> bool {
        *self == Self::All
    }
}

pub(super) fn legal_target(defs: &Definitions, s: &Snapshot, target: Target) -> bool {
    matches!(target, Target::Object(id) if s.state.objects.get(&id).is_some_and(|o|
        o.zone == Zone::Graveyard && !o.token && !o.spell_copy && !o.card_copy
        && !matches!(defs[&o.card], Definition::BasicLand { .. })))
}

pub(super) fn cards(
    s: &Snapshot,
    player: Player,
    limit: usize,
    scope: NamedSearchScope,
) -> Vec<ObjectId> {
    let library: BTreeSet<_> = s
        .turn
        .iter()
        .flat_map(|turn| turn.libraries[player.index()].iter().take(limit).copied())
        .collect();
    s.state
        .objects
        .values()
        .filter(|o| {
            o.owner == player
                && match scope {
                    NamedSearchScope::All => {
                        matches!(o.zone, Zone::Graveyard | Zone::Hand) || library.contains(&o.id)
                    }
                    NamedSearchScope::HandAndGraveyard => {
                        matches!(o.zone, Zone::Graveyard | Zone::Hand)
                    }
                    NamedSearchScope::Library => library.contains(&o.id),
                }
                && !o.token
                && !o.spell_copy
                && !o.card_copy
        })
        .map(|o| o.id)
        .collect()
}

pub(super) fn matching<'a>(
    defs: &'a Definitions,
    s: &'a Snapshot,
    name: &'a str,
    cards: &'a [ObjectId],
) -> impl Iterator<Item = ObjectId> + 'a {
    cards.iter().copied().filter(move |id| {
        defs.names(name).any(|name| {
            defs.names(&s.state.objects[id].card)
                .any(|candidate| candidate == name)
        })
    })
}

pub(super) struct NamedSearch<'a> {
    pub player: Player,
    pub name: &'a str,
    pub limit: usize,
    pub scope: NamedSearchScope,
}

pub(super) fn choose(
    defs: &Definitions,
    s: &mut Snapshot,
    search: NamedSearch<'_>,
    selection: &[ObjectId],
    beneficiary: Option<Player>,
) -> Result<(), Error> {
    let NamedSearch {
        player,
        name,
        limit,
        scope,
    } = search;
    let selected: BTreeSet<_> = selection.iter().copied().collect();
    let candidates: BTreeSet<_> =
        matching(defs, s, name, &cards(s, player, limit, scope)).collect();
    if selected.len() != selection.len() || !selected.is_subset(&candidates) {
        return Err(Error::Choice);
    }
    let library = &mut s.turn.as_mut().ok_or(Error::Timing)?.libraries[player.index()];
    if selected
        .iter()
        .any(|id| s.state.objects[id].zone == Zone::Library && !library.contains(id))
    {
        return Err(Error::Choice);
    }
    library.retain(|id| !selected.contains(id));
    // Stable order for simultaneous selections; each zone change receives a
    // fresh object identity. Game::act rolls back the whole decision on failure.
    for id in selected {
        if let Some(beneficiary) =
            beneficiary.filter(|_| s.state.objects[&id].zone == Zone::Library)
        {
            library_search::exile_found_card(defs, s, id, beneficiary)?;
        } else {
            zones::move_object(defs, s, id, Zone::Exile)?;
        }
    }
    // Mandatory even when zero cards were selected, including an empty search.
    if scope != NamedSearchScope::HandAndGraveyard {
        resolution::shuffle_library(s, player)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Player::{One as A, Two as B};
    fn definitions() -> Definitions {
        Definitions::from([
            (
                "search".into(),
                Definition::Instant {
                    cost: ManaCost::default(),
                    effect: Effect::SearchGraveyardCardName,
                },
            ),
            (
                "copy".into(),
                Definition::Instant {
                    cost: ManaCost::default(),
                    effect: Effect::Counter,
                },
            ),
            ("other".into(), Definition::BasicLand { mana: Mana::Green }),
        ])
    }
    fn game(defs: &Definitions) -> Game<'_> {
        let setup = Setup {
            active: A,
            life: [20, 20],
            objects: [
                ("search", A, Zone::Hand),
                ("copy", B, Zone::Graveyard),
                ("copy", B, Zone::Hand),
                ("copy", B, Zone::Library),
                ("other", B, Zone::Library),
                ("other", B, Zone::Library),
                ("copy", A, Zone::Library),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        };
        let mut g = Game::with_turns_and_random(defs, &setup, &[0, 0]).unwrap();
        // The source uses ownership, even if stale controller metadata differs.
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(2))
            .unwrap()
            .controller = A;
        g.act(
            A,
            &Action::Cast {
                spell: ObjectId(1),
                target: Target::Object(ObjectId(2)),
                payment: [0; 6],
            },
        )
        .unwrap();
        g.act(A, &Action::Pass).unwrap();
        g.act(B, &Action::Pass).unwrap();
        g
    }
    #[test]
    fn zero_selection_still_shuffles_only_the_owner_and_consumes_the_tape() {
        let defs = definitions();
        let mut g = game(&defs);
        assert!(matches!(
            g.resolution_prompt(A).unwrap(),
            Some(ResolutionPrompt::SearchNameAndExile { player: B, .. })
        ));
        g.act(
            A,
            &Action::Resolve {
                choice: ResolutionChoice::ExileNamed { cards: vec![] },
            },
        )
        .unwrap();
        let libraries = &g.snapshot.turn.as_ref().unwrap().libraries;
        assert_eq!(
            libraries[A.index()].iter().copied().collect::<Vec<_>>(),
            vec![ObjectId(7)]
        );
        assert_eq!(
            libraries[B.index()].iter().copied().collect::<Vec<_>>(),
            vec![ObjectId(5), ObjectId(6), ObjectId(4)]
        );
        assert_eq!(g.snapshot.game_random.as_ref().unwrap().outcomes(), &[0, 0]);
        assert_eq!(g.snapshot.state.objects[&ObjectId(2)].zone, Zone::Graveyard);
    }
    #[test]
    fn partial_capacity_failure_rolls_back_the_entire_selection_and_private_prompt() {
        let defs = definitions();
        let mut g = game(&defs);
        g.snapshot.state.next_id = u64::MAX - 1;
        let before = g.snapshot.clone();
        let prompt = g.resolution_prompt(A).unwrap();
        assert_eq!(
            g.act(
                A,
                &Action::Resolve {
                    choice: ResolutionChoice::ExileNamed {
                        cards: vec![ObjectId(2), ObjectId(3)]
                    }
                }
            ),
            Err(Error::Capacity)
        );
        assert_eq!(g.snapshot, before);
        assert_eq!(g.resolution_prompt(A).unwrap(), prompt);
    }
    #[test]
    fn exiled_library_cards_leave_the_queue_and_all_exiles_receive_fresh_identities() {
        let defs = definitions();
        let mut g = game(&defs);
        g.act(
            A,
            &Action::Resolve {
                choice: ResolutionChoice::ExileNamed {
                    cards: vec![ObjectId(4), ObjectId(2), ObjectId(3)],
                },
            },
        )
        .unwrap();
        assert!(
            ![2, 3, 4]
                .into_iter()
                .any(|id| g.snapshot.state.objects.contains_key(&ObjectId(id)))
        );
        assert_eq!(
            g.snapshot
                .state
                .objects
                .values()
                .filter(|o| o.zone == Zone::Exile && o.card == "copy" && o.owner == B)
                .count(),
            3
        );
        assert_eq!(
            g.snapshot.turn.as_ref().unwrap().libraries[B.index()]
                .iter()
                .copied()
                .collect::<Vec<_>>(),
            vec![ObjectId(6), ObjectId(5)]
        );
        assert_eq!(g.snapshot.game_random.as_ref().unwrap().outcomes(), &[0]);
    }
}
