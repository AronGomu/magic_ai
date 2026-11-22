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

#[test]
fn artifact_activation_uses_current_types_and_each_rod_stops_with_its_ability() {
    let rod = "Rod";
    let vault = "Vault";
    let a = Player::One;
    let b = a.opponent();
    let mut defs = definitions();
    defs.insert(
        rod.into(),
        artifact([StaticAbility::CantActivateArtifactAbilities]),
    );
    defs.insert(
        vault.into(),
        Definition::Artifact {
            cost: ManaCost::default(),
            mana_ability: Some(ManaAbility {
                amount: 1,
                choices: vec![Mana::Colorless],
                cost: ManaActivationCost::Tap,
                damage_controller: 0,
            }),
            enter_triggers: vec![],
            static_abilities: Default::default(),
            ability: Some(ArtifactAbility::ExileTargetGraveyard),
        },
    );
    let mut g = game(
        &defs,
        a,
        &[
            (rod, b, Zone::Battlefield),
            (rod, a, Zone::Battlefield),
            (vault, a, Zone::Battlefield),
            (vault, a, Zone::Battlefield),
            (ARTIFACT, b, Zone::Battlefield),
            (CREATURE, b, Zone::Graveyard),
        ],
    );
    let [first, second, source, spare, suppressor] = [1, 2, 3, 4, 5].map(ObjectId);
    // A tapped Rod has the same prohibition.
    g.snapshot.state.objects.get_mut(&first).unwrap().tapped = true;
    g.snapshot.state.objects.get_mut(&second).unwrap().tapped = true;
    assert_eq!(g.mana_prompt(a, source), Err(Error::IllegalObject));
    assert_eq!(
        g.artifact_activation_prompt(a, source),
        Err(Error::IllegalObject)
    );
    continuous::install(
        &defs,
        &mut g.snapshot,
        second,
        a,
        continuous::Selection::Object(source),
        vec![layers::Change::Types {
            add: [CardType::Enchantment].into(),
            remove: [CardType::Artifact].into(),
        }],
        continuous::Duration::UntilSourceLeaves,
    )
    .unwrap();
    assert!(g.mana_prompt(a, source).is_ok());
    assert!(g.artifact_activation_prompt(a, source).is_ok());
    continuous::install(
        &defs,
        &mut g.snapshot,
        suppressor,
        b,
        continuous::Selection::Object(first),
        vec![layers::Change::RemoveAbilities],
        continuous::Duration::UntilSourceLeaves,
    )
    .unwrap();
    assert_eq!(g.mana_prompt(a, spare), Err(Error::IllegalObject));
    zones::move_object(&defs, &mut g.snapshot, second, Zone::Graveyard).unwrap();
    assert!(continuous::types(&defs, &g.snapshot.state, source).contains(&CardType::Artifact));
    assert!(g.mana_prompt(a, source).is_ok());

    g.act(a, &Action::ActivateArtifact { source, target: b })
        .unwrap();
    zones::move_object(&defs, &mut g.snapshot, suppressor, Zone::Graveyard).unwrap();
    assert_eq!(
        g.artifact_activation_prompt(a, spare),
        Err(Error::IllegalObject)
    );
    assert_eq!(g.mana_prompt(a, spare), Err(Error::IllegalObject));
    g.act(a, &Action::Pass).unwrap();
    g.act(b, &Action::Pass).unwrap();
    assert!(g.snapshot.stack.is_empty());
    assert!(
        g.snapshot
            .state
            .objects
            .values()
            .any(|object| object.card == CREATURE && object.zone == Zone::Exile)
    );
    zones::move_object(&defs, &mut g.snapshot, first, Zone::Graveyard).unwrap();
    assert!(g.artifact_activation_prompt(a, spare).is_ok());
    assert!(g.mana_prompt(a, spare).is_ok());
}

#[test]
fn current_creature_and_artifact_types_are_checked_independently() {
    let mut defs = definitions();
    defs.insert(
        "Totem".into(),
        artifact([StaticAbility::CantActivateCreatureAbilities]),
    );
    defs.insert(
        "Rod".into(),
        artifact([StaticAbility::CantActivateArtifactAbilities]),
    );
    defs.insert(
        "Relic".into(),
        Definition::Artifact {
            cost: ManaCost::default(),
            mana_ability: Some(ManaAbility {
                amount: 1,
                choices: vec![Mana::Colorless],
                cost: ManaActivationCost::Tap,
                damage_controller: 0,
            }),
            enter_triggers: vec![],
            static_abilities: Default::default(),
            ability: Some(ArtifactAbility::ExileLinkedGraveyardCards { maximum: 1 }),
        },
    );
    let a = Player::One;
    let b = a.opponent();
    let mut g = game(
        &defs,
        a,
        &[
            ("Totem", b, Zone::Battlefield),
            ("Rod", a, Zone::Battlefield),
            ("Relic", a, Zone::Battlefield),
            (ARTIFACT, a, Zone::Battlefield),
            (CREATURE, b, Zone::Graveyard),
            ("Totem", a, Zone::Battlefield),
        ],
    );
    let [totem, rod, relic, suppressor, target, second_totem] = [1, 2, 3, 4, 5, 6].map(ObjectId);
    g.snapshot.state.objects.get_mut(&totem).unwrap().tapped = true;
    let assert_activations = |g: &Game<'_>, allowed| {
        assert_eq!(g.mana_prompt(a, relic).is_ok(), allowed);
        assert_eq!(g.artifact_activation_prompt(a, relic).is_ok(), allowed);
    };

    assert_activations(&g, false); // Relic is an artifact under Rod.
    continuous::install(
        &defs,
        &mut g.snapshot,
        suppressor,
        a,
        continuous::Selection::Object(relic),
        vec![
            layers::Change::Types {
                add: [CardType::Creature].into(),
                remove: Default::default(),
            },
            layers::Change::BaseStats(2, 2),
        ],
        continuous::Duration::Indefinite,
    )
    .unwrap();
    zones::move_object(&defs, &mut g.snapshot, rod, Zone::Graveyard).unwrap();
    assert_activations(&g, false); // Relic is now an artifact creature under Totem.

    continuous::install(
        &defs,
        &mut g.snapshot,
        suppressor,
        a,
        continuous::Selection::Object(totem),
        vec![layers::Change::RemoveAbilities],
        continuous::Duration::UntilSourceLeaves,
    )
    .unwrap();
    assert_activations(&g, false);
    zones::move_object(&defs, &mut g.snapshot, second_totem, Zone::Graveyard).unwrap();
    assert_activations(&g, true);
    g.act(
        a,
        &Action::ActivateArtifactExileCards {
            source: relic,
            cards: vec![target],
        },
    )
    .unwrap();

    // Regaining the last Totem's ability blocks activation but the stack item
    // created in the intervening window still resolves (CR 113.7a).
    zones::move_object(&defs, &mut g.snapshot, suppressor, Zone::Graveyard).unwrap();
    assert_eq!(
        check_nonmana_activation(&defs, &g.snapshot, relic),
        Err(Error::IllegalObject)
    );
    g.act(a, &Action::Pass).unwrap();
    g.act(b, &Action::Pass).unwrap();
    assert!(g.snapshot.stack.is_empty());
    assert!(
        g.snapshot
            .state
            .objects
            .values()
            .any(|o| o.card == CREATURE && o.zone == Zone::Exile)
    );

    continuous::install(
        &defs,
        &mut g.snapshot,
        totem,
        b,
        continuous::Selection::Object(relic),
        vec![layers::Change::Types {
            add: Default::default(),
            remove: [CardType::Creature].into(),
        }],
        continuous::Duration::UntilCleanup,
    )
    .unwrap();
    assert!(check_nonmana_activation(&defs, &g.snapshot, relic).is_ok());
}

#[test]
fn a_creature_cards_hand_activation_is_outside_totems_scope() {
    let mut defs = definitions();
    defs.insert(
        "Totem".into(),
        artifact([StaticAbility::CantActivateCreatureAbilities]),
    );
    defs.set_channel_ability(
        CREATURE,
        ChannelAbility {
            cost: ManaCost::default(),
            legendary_creature_discount: false,
            effect: ChannelEffect::Untargeted(vec![Instruction::GainLife { amount: 1 }]),
        },
    )
    .unwrap();
    let a = Player::One;
    let b = a.opponent();
    let mut g = game(
        &defs,
        a,
        &[("Totem", b, Zone::Battlefield), (CREATURE, a, Zone::Hand)],
    );
    let source = ObjectId(2);
    assert!(g.channel_prompt_for_payment(a, source, true).is_ok());
    g.act(
        a,
        &Action::ActivateChannel {
            source,
            target: None,
            payment: [0; 6],
        },
    )
    .unwrap();
    g.act(a, &Action::Pass).unwrap();
    g.act(b, &Action::Pass).unwrap();
    assert_eq!(g.snapshot.state.life[a.index()], 21);
    assert!(
        g.snapshot
            .state
            .objects
            .values()
            .any(|o| o.card == CREATURE && o.zone == Zone::Graveyard)
    );
}
