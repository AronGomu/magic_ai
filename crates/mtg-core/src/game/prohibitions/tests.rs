use super::*;

const CAGE: &str = "Cage";
const CREATURE: &str = "Creature";
const COPY_CREATURE: &str = "Copy creature";
const ARTIFACT: &str = "Artifact";
const TOKEN: &str = "Token";

fn artifact(abilities: impl IntoIterator<Item = StaticAbility>) -> Definition {
    Definition::Artifact {
        cost: ManaCost::default(),
        mana_ability: None,
        enter_triggers: vec![],
        static_abilities: abilities.into_iter().collect(),
        ability: None,
    }
}

fn creature(abilities: CreatureAbilities) -> Definition {
    Definition::Creature {
        cost: ManaCost::default(),
        additional_types: Default::default(),
        stats: Stats::Fixed {
            power: 2,
            toughness: 2,
        },
        keywords: Default::default(),
        abilities,
    }
}

fn definitions() -> Definitions {
    Definitions::from([
        (
            CAGE.into(),
            artifact([
                StaticAbility::CreatureCardsCantEnterFromGraveyardsOrLibraries,
                StaticAbility::CantCastFromGraveyardsOrLibraries,
            ]),
        ),
        (ARTIFACT.into(), artifact([])),
        (
            CREATURE.into(),
            creature(CreatureAbilities {
                enter_triggers: vec![EntryTrigger::Instructions(vec![Instruction::GainLife {
                    amount: 1,
                }])],
                ..Default::default()
            }),
        ),
        (
            COPY_CREATURE.into(),
            creature(CreatureAbilities {
                static_abilities: [StaticAbility::MayEnterAsCopy {
                    template_type: CardType::Artifact,
                }]
                .into(),
                ..Default::default()
            }),
        ),
        (
            TOKEN.into(),
            Definition::TokenCreature {
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                additional_types: Default::default(),
                colors: Default::default(),
                subtypes: Default::default(),
                keywords: Default::default(),
                abilities: Default::default(),
            },
        ),
    ])
}

fn game<'a>(defs: &'a Definitions, active: Player, objects: &[(&str, Player, Zone)]) -> Game<'a> {
    Game::with_turns(
        defs,
        &Setup {
            active,
            life: [20; 2],
            objects: objects
                .iter()
                .map(|&(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
        },
    )
    .unwrap()
}

#[test]
fn cast_ban_reads_both_exact_origins_and_current_battlefield_sources() {
    let defs = definitions();
    for owner in [Player::One, Player::Two] {
        for zone in [
            Zone::Hand,
            Zone::Battlefield,
            Zone::Graveyard,
            Zone::Exile,
            Zone::Library,
        ] {
            let g = game(&defs, owner.opponent(), &[(CAGE, owner, zone)]);
            for (origin, banned) in [
                (Zone::Graveyard, true),
                (Zone::Library, true),
                (Zone::Exile, false),
                (Zone::Hand, false),
                (Zone::Battlefield, false),
                (Zone::Stack, false),
            ] {
                assert_eq!(
                    check_cast(&defs, &g.snapshot, origin),
                    if zone == Zone::Battlefield && banned {
                        Err(Error::IllegalObject)
                    } else {
                        Ok(())
                    },
                    "source {zone:?}; origin {origin:?}",
                );
            }
        }
    }
}

#[test]
fn mixed_batch_blocks_both_seats_before_replacements_and_preserves_library_order() {
    let defs = definitions();
    for a in [Player::One, Player::Two] {
        let b = a.opponent();
        let mut g = game(
            &defs,
            a,
            &[
                (CAGE, a, Zone::Battlefield),
                (CREATURE, a, Zone::Graveyard),
                (COPY_CREATURE, b, Zone::Graveyard),
                (CREATURE, a, Zone::Library),
                (ARTIFACT, a, Zone::Library),
                (CREATURE, b, Zone::Library),
                (CREATURE, a, Zone::Exile),
                (CREATURE, b, Zone::Hand),
                (ARTIFACT, b, Zone::Graveyard),
            ],
        );
        let blocked = [ObjectId(2), ObjectId(3), ObjectId(4), ObjectId(6)];
        let before = g.snapshot.clone();
        assert!(
            entries::enter_batch(&defs, &mut g.snapshot, &blocked)
                .unwrap()
                .is_empty()
        );
        assert_eq!(g.snapshot, before);
        let moved = entries::enter_batch(
            &defs,
            &mut g.snapshot,
            &[2, 3, 4, 5, 6, 7, 8, 9].map(ObjectId),
        )
        .unwrap();
        // The blocked copy creature never gets its own replacement prompt.
        assert_eq!(moved, [10, 11, 12, 13].map(ObjectId));
        for (id, card) in moved
            .into_iter()
            .zip([ARTIFACT, CREATURE, CREATURE, ARTIFACT])
        {
            let o = &g.snapshot.state.objects[&id];
            assert_eq!((&*o.card, o.zone), (card, Zone::Battlefield));
        }
        for id in blocked {
            assert_eq!(g.snapshot.state.objects[&id], before.state.objects[&id]);
        }
        let turn = g.snapshot.turn.as_ref().unwrap();
        assert_eq!(turn.libraries[a.index()], [ObjectId(4)]);
        assert_eq!(turn.libraries[b.index()], [ObjectId(6)]);
        assert_eq!(g.snapshot.waiting_triggers.len(), 2);
        let tokens = entries::create_tokens(&defs, &mut g.snapshot, b, TOKEN.into(), 2).unwrap();
        assert_eq!(tokens.len(), 2);
        assert!(tokens.iter().all(|id| g.snapshot.state.objects[id].token));
    }
}

#[test]
fn entrant_cage_and_battlefield_only_creature_types_do_not_retroactively_block() {
    let mut defs = definitions();
    defs.set_continuous_effects(
        CAGE,
        vec![continuous::StaticEffect {
            selection: continuous::Selection::Matching {
                zone: Zone::Battlefield,
                card_type: Some(CardType::Artifact),
                color: None,
                controller: None,
            },
            changes: vec![
                layers::Change::Types {
                    add: [CardType::Creature].into(),
                    remove: Default::default(),
                },
                layers::Change::BaseStats(2, 2),
            ],
        }],
    )
    .unwrap();
    let a = Player::One;
    let mut g = game(
        &defs,
        a,
        &[
            (CAGE, a, Zone::Graveyard),
            (CREATURE, a.opponent(), Zone::Graveyard),
            (ARTIFACT, a, Zone::Graveyard),
            (CREATURE, a, Zone::Graveyard),
        ],
    );
    let s = &mut g.snapshot;
    let first = entries::enter_batch(&defs, s, &[ObjectId(1), ObjectId(2)]).unwrap();
    assert_eq!(first.len(), 2);
    assert_eq!(s.state.objects[&first[1]].zone, Zone::Battlefield);
    let entrant = entries::enter_battlefield(&defs, s, ObjectId(3))
        .unwrap()
        .unwrap();
    assert!(continuous::types(&defs, &s.state, entrant).contains(&CardType::Creature));
    assert_eq!(
        entries::enter_battlefield(&defs, s, ObjectId(4)).unwrap(),
        None
    );
}

#[test]
fn origin_type_effect_counts_and_ability_suppression_removes_both_bans() {
    let defs = definitions();
    let a = Player::One;
    let b = a.opponent();
    let mut g = game(
        &defs,
        a,
        &[
            (CAGE, b, Zone::Battlefield),
            (ARTIFACT, a, Zone::Graveyard),
            (CREATURE, b, Zone::Library),
            (ARTIFACT, a, Zone::Battlefield),
        ],
    );
    let s = &mut g.snapshot;
    let cage = ObjectId(1);
    let artifact = ObjectId(2);
    continuous::install(
        &defs,
        s,
        cage,
        b,
        continuous::Selection::Object(artifact),
        vec![layers::Change::Types {
            add: [CardType::Creature].into(),
            remove: Default::default(),
        }],
        continuous::Duration::Indefinite,
    )
    .unwrap();
    assert_eq!(entries::enter_battlefield(&defs, s, artifact), Ok(None));
    let suppressor = ObjectId(4);
    continuous::install(
        &defs,
        s,
        suppressor,
        a,
        continuous::Selection::Object(cage),
        vec![layers::Change::RemoveAbilities],
        continuous::Duration::UntilSourceLeaves,
    )
    .unwrap();
    assert!(check_cast(&defs, s, Zone::Library).is_ok());
    assert!(check_cast(&defs, s, Zone::Graveyard).is_ok());
    assert!(
        entries::enter_battlefield(&defs, s, ObjectId(3))
            .unwrap()
            .is_some()
    );
    assert!(
        entries::enter_battlefield(&defs, s, artifact)
            .unwrap()
            .is_some()
    );
    zones::move_object(&defs, s, suppressor, Zone::Graveyard).unwrap();
    assert_eq!(
        check_cast(&defs, s, Zone::Library),
        Err(Error::IllegalObject)
    );
}
