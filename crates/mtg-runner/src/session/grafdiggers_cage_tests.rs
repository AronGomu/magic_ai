//! Cage windows through ordinary Session decisions and strict prepared replay.
use super::*;

const CAGE: &str = "Grafdigger's Cage";
const GRAVE_ECHO: &str = "Graveyard Copy Fixture";
const EXILE_ECHO: &str = "Exile Copy Fixture";
const STACK_ECHO: &str = "Stack Copy Fixture";
const SILENCER: &str = "Ability Suppression Fixture";
const DRYAD: &str = "Dryad Arbor Entry Fixture";
const FREE: [u16; 6] = [0; 6];
const SEATS: [Player; 2] = [Player::One, Player::Two];

fn fixture<'a>(
    defs: &'a Definitions,
    active: Player,
    window: &str,
    objects: Vec<SetupObject>,
    random_outcomes: Vec<u64>,
) -> Fixture<'a> {
    let name = format!("{window}-{active:?}");
    Fixture::from_case(
        defs,
        rules::Case {
            schema: 5,
            flow: rules::Flow::Turns,
            name: name.clone(),
            source: rules::Source {
                engine: "project-original".into(),
                revision: "Grafdigger's Cage windows v1".into(),
                file: file!().into(),
                method: name,
                license: "project".into(),
            },
            setup: Some(Setup {
                active,
                life: [20; 2],
                objects,
            }),
            opening: None,
            random_outcomes,
            decisions: vec![],
            assertions: vec![],
        },
    )
}

fn replay(g: &Fixture<'_>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    let decoded = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(record, decoded);
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(record, rules::execute(&record.case, defs).unwrap());
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    if let Some(dir) = std::env::var_os("GRAFDIGGERS_CAGE_RECORDINGS") {
        let output = std::path::PathBuf::from(dir).join(format!("{}.json", record.case.name));
        std::fs::write(output, bytes).unwrap();
    }
    record
}

fn cast(spell: u64, target: Target, payment: [u16; 6]) -> Action {
    Action::Cast {
        spell: Id(spell),
        target,
        payment,
    }
}

fn permanent(spell: u64, payment: [u16; 6]) -> Action {
    Action::CastSpell {
        spell: Id(spell),
        payment,
    }
}

fn funded(action: Action, sources: &[u64], mana: Mana) -> Action {
    Action::PayWithManaAbilities {
        action: Box::new(action),
        abilities: sources
            .iter()
            .map(|&source| ManaUse {
                source: Id(source),
                mana,
            })
            .collect(),
    }
}

fn instant(effect: Effect) -> Definition {
    Definition::Instant {
        cost: ManaCost::default(),
        effect,
    }
}

#[test]
fn registered_cage_costs_one_and_allows_a_direct_spell_copy() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        STACK_ECHO.into(),
        instant(Effect::CopyInstantOrSorcery {
            count: 1,
            may_choose_new_targets: false,
        }),
    );
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            a,
            "printed-cage-and-stack-copy",
            vec![
                object(CAGE, a, Hand),
                object(BOLT, a, Hand),
                object(STACK_ECHO, b, Hand),
                object("Mountain", a, Battlefield),
                object("Mountain", a, Battlefield),
                object("Forest", b, Library),
            ],
            vec![],
        );
        let revision = g.0.revision;
        let Some(Prompt::Priority(priority)) = g.0.observe_for_payment(a, true).unwrap().prompt
        else {
            panic!("expected staged priority");
        };
        assert!(priority.untargeted_spells.contains(&Id(1)));
        let before = SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap());
        let Prompt::SpellCast(prompt) =
            g.0.query_for_payment(revision, a, Query::SpellCast(Id(1)), true)
                .unwrap()
        else {
            panic!("expected printed cast");
        };
        assert_eq!(prompt.cost.generic, 1);
        assert_eq!(prompt.cost.required, FREE);
        assert_eq!(
            before,
            SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap())
        );
        let cast_cage = funded(permanent(1, RED), &[4], Mana::Red);
        g.reject(b, revision, cast_cage.clone());
        g.reject(a, revision + 1, cast_cage.clone());
        g.reject(a, revision, funded(permanent(1, FREE), &[4], Mana::Red));
        g.act(cast_cage);
        let stack_cage = g.top(a);
        assert_ne!(stack_cage, Id(1));
        g.pair();
        let view = g.view(a);
        let cage = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == CAGE)
            .unwrap();
        assert_ne!(cage.id, stack_cage);
        assert_eq!(
            (cage.controller, cage.zone, cage.tapped),
            (a, Battlefield, false)
        );
        assert_eq!(view.mana_values[&cage.id], 1);
        assert_eq!(
            view.characteristics[&cage.id].types,
            [CardType::Artifact].into()
        );
        assert!(view.characteristics[&cage.id].colors.is_empty());

        g.act(funded(cast(2, Target::Player(b), RED), &[5], Mana::Red));
        let bolt = g.top(a);
        g.pass();
        g.act(cast(3, Target::Object(bolt), FREE));
        g.pair();
        for viewer in SEATS {
            let view = g.view(viewer);
            assert_eq!(view.stack.len(), 2);
            let copy = view.stack.last().unwrap();
            assert_ne!(copy.object, bolt);
            assert_eq!(copy.controller, b);
            assert!(
                view.state
                    .public_objects
                    .iter()
                    .any(|o| o.id == copy.object && o.spell_copy)
            );
            let casts = view.turn.unwrap().spells_cast;
            assert_eq!((casts[a.index()], casts[b.index()]), (2, 1));
            assert!(!view.characteristics.contains_key(&Id(6)));
        }
        g.pair();
        g.pair();
        assert_eq!(g.view(a).state.life[b.index()], 14);
        replay(&g);
    }
}

fn card_copy(
    g: &mut Fixture<'_>,
    actor: Player,
    producer: u64,
    original: u64,
) -> Box<CardCopyCastPrompt> {
    g.act(cast(producer, Target::Object(Id(original)), FREE));
    g.pair();
    let Some(Prompt::Resolution(ResolutionPrompt::CastCardCopy(prompt))) =
        g.0.observe(actor).unwrap().prompt
    else {
        panic!("expected a card-copy decision");
    };
    assert!(g.0.observe(actor.opponent()).unwrap().prompt.is_none());
    assert_eq!(prompt.original, Id(original));
    prompt
}

fn copy_cast(cast: Option<Action>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::CastCardCopy {
            cast: cast.map(Box::new),
        },
    }
}

#[test]
fn card_copy_cast_ban_tracks_zone_change_and_ability_suppression_for_both_seats() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    for (name, zone, without_mana_cost) in [
        (GRAVE_ECHO, CardCopyZone::Graveyard, false),
        (EXILE_ECHO, CardCopyZone::Exile, true),
    ] {
        defs.insert(
            name.into(),
            instant(Effect::CopyCardAndMayCast {
                zone,
                without_mana_cost,
            }),
        );
    }
    defs.insert(
        SILENCER.into(),
        Definition::Artifact {
            cost: ManaCost::default(),
            mana_ability: None,
            enter_triggers: vec![TriggeredAbility {
                instructions: vec![Instruction::ContinuousEffect {
                    selection: continuous::Selection::Object(Id(1)),
                    changes: vec![layers::Change::RemoveAbilities],
                    duration: continuous::Duration::UntilSourceLeaves,
                }],
            }],
            static_abilities: Default::default(),
            ability: None,
        },
    );
    for a in SEATS {
        let b = a.opponent();
        for owner in [a, b] {
            let window = if owner == a {
                "self-cage"
            } else {
                "opposing-cage"
            };
            let mut g = fixture(
                &defs,
                a,
                window,
                vec![
                    object(CAGE, owner, Battlefield),
                    object(BOLT, b, Graveyard),
                    object(BOLT, a, Exile),
                    object(GRAVE_ECHO, a, Hand),
                    object(EXILE_ECHO, a, Hand),
                    object(GRAVE_ECHO, a, Hand),
                    object(GRAVE_ECHO, a, Hand),
                    object(SILENCER, a, Hand),
                    object("Disenchant", a, Hand),
                    object("Disenchant", a, Hand),
                    object("Mountain", a, Battlefield),
                    object("Plains", a, Battlefield),
                    object("Plains", a, Battlefield),
                    object("Plains", a, Battlefield),
                    object("Plains", a, Battlefield),
                    object(BOLT, b, Library),
                    object("Island", b, Hand),
                    object(GRAVE_ECHO, a, Hand),
                ],
                vec![],
            );
            let query = |id| {
                g.0.query_for_payment(g.0.revision, a, Query::TargetedCast(id), true)
            };
            assert_eq!(query(Id(16)), query(Id(999)));
            let prompt = card_copy(&mut g, a, 4, 2);
            assert!(prompt.options.is_none());
            let illegal = copy_cast(Some(cast(prompt.copy.0, Target::Player(b), RED)));
            let payment = funded(illegal.clone(), &[11], Mana::Red);
            let Action::PayWithManaAbilities { action, abilities } = payment.clone() else {
                unreachable!();
            };
            let revision = g.0.revision;
            assert_eq!(
                g.game().mana_payment_prompt(a, &action, &abilities),
                Err(Error::IllegalObject)
            );
            g.reject(a, revision, payment);
            g.reject(a, revision, illegal.clone());
            g.bot(&copy_cast(None));
            assert!(g.view(a).state.public_objects.iter().all(|o| !o.card_copy));
            assert!(
                g.view(a)
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.id == Id(2) && o.zone == Graveyard)
            );
            assert_eq!(g.view(a).turn.unwrap().spells_cast[a.index()], 1);

            let prompt = card_copy(&mut g, a, 5, 3);
            assert!(matches!(prompt.options, Some(CardCopyOptions::Targeted(_))));
            g.act(copy_cast(Some(cast(
                prompt.copy.0,
                Target::Player(b),
                FREE,
            ))));
            g.pair();
            assert_eq!(g.view(a).state.life[b.index()], 17);

            g.act(permanent(8, FREE));
            g.pair();
            g.pair();
            let silencer = g
                .view(a)
                .state
                .public_objects
                .iter()
                .find(|o| o.card == SILENCER && o.zone == Battlefield)
                .unwrap()
                .id;
            let prompt = card_copy(&mut g, a, 6, 2);
            assert!(matches!(prompt.options, Some(CardCopyOptions::Targeted(_))));
            g.act(funded(
                copy_cast(Some(cast(prompt.copy.0, Target::Player(b), RED))),
                &[11],
                Mana::Red,
            ));
            g.pair();

            let white = [2, 0, 0, 0, 0, 0];
            g.act(funded(
                cast(9, Target::Object(silencer), white),
                &[12, 13],
                Mana::White,
            ));
            g.pair();
            let prompt = card_copy(&mut g, a, 7, 2);
            assert!(prompt.options.is_none());
            g.act(copy_cast(None));
            g.act(funded(
                cast(10, Target::Object(Id(1)), white),
                &[14, 15],
                Mana::White,
            ));
            g.pair();
            for viewer in SEATS {
                let v = g.view(viewer);
                assert!(
                    v.state
                        .public_objects
                        .iter()
                        .any(|o| o.id != Id(1) && o.card == CAGE && o.zone == Graveyard)
                );
                assert!(!v.characteristics.contains_key(&Id(16)));
            }
            let prompt = card_copy(&mut g, a, 18, 2);
            assert!(matches!(prompt.options, Some(CardCopyOptions::Targeted(_))));
            g.act(copy_cast(None));
            assert_eq!(g.view(a).state.life[b.index()], 14);

            let mut record = replay(&g);
            let decision = record
                .case
                .decisions
                .iter_mut()
                .find(|d| d.action == copy_cast(None))
                .unwrap();
            decision.action = illegal;
            assert!(rules::verify(&record, &defs).is_err());
        }
    }
}

#[test]
fn registered_fetch_keeps_the_blocked_creature_land_in_the_shuffle() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        DRYAD.into(),
        Definition::Creature {
            additional_types: [CardType::Land].into(),
            cost: ManaCost::default(),
            stats: Stats::Fixed {
                power: 1,
                toughness: 1,
            },
            keywords: Default::default(),
            abilities: Default::default(),
        },
    );
    // A bounded substitute for the Dryad Arbor characteristics needed by Misty.
    defs.set_continuous_effects(
        CAGE,
        vec![continuous::StaticEffect {
            selection: continuous::Selection::Object(Id(2)),
            changes: vec![layers::Change::Subtypes {
                add: ["Forest".into()].into(),
                remove: Default::default(),
            }],
        }],
    )
    .unwrap();
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            a,
            "library-entry",
            vec![
                object(CAGE, b, Battlefield),
                object(DRYAD, a, Library),
                object("Forest", a, Library),
                object("Mountain", a, Library),
                object("Misty Rainforest", a, Battlefield),
                object("Misty Rainforest", a, Battlefield),
                object("Island", b, Hand),
                object("Plains", b, Library),
            ],
            vec![0, 0, 0],
        );
        for (fetch, choice, library_size) in [(5, 2, 3), (6, 3, 2)] {
            g.act(Action::ActivateFetch { source: Id(fetch) });
            g.pair();
            let Some(Prompt::Resolution(ResolutionPrompt::SearchLand { cards, .. })) =
                g.0.observe(a).unwrap().prompt
            else {
                panic!("expected fetch window");
            };
            assert!(cards.iter().any(|c| c.id == Id(choice)));
            assert!(g.0.observe(b).unwrap().prompt.is_none());
            let search = |id| Action::Resolve {
                choice: ResolutionChoice::SearchLand { card: Some(Id(id)) },
            };
            g.reject(a, g.0.revision, search(8));
            g.reject(a, g.0.revision, search(4));
            g.act(search(choice));
            for viewer in SEATS {
                let v = g.view(viewer);
                assert_eq!(v.state.library_sizes[a.index()], library_size);
                assert!(!v.characteristics.contains_key(&Id(2)));
                assert!(v.state.public_objects.iter().all(|o| o.card != DRYAD));
                assert_eq!(
                    v.state
                        .public_objects
                        .iter()
                        .any(|o| o.card == "Forest" && o.zone == Battlefield),
                    choice == 3
                );
            }
        }
        assert_eq!(g.view(a).state.life[a.index()], 18);
        replay(&g);
    }
}
