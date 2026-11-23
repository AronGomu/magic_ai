use super::*;
use mtg_core::PublicObject;
use serde_json::json;
use std::path::Path;

const CARD: &str = "Once Upon a Time";
const PRIOR: &str = "Tormod's Crypt";
const WINDOWS: &str = "fixtures/once-upon-a-time/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const SPELL: Id = Id(1);
const GREEN: [u16; 6] = [0, 0, 0, 0, 1, 0];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    paid: bool,
    prior_cast: bool,
    library: Vec<String>,
    candidates: Vec<usize>,
    keep: Option<usize>,
    random: Vec<u64>,
    bottom: Vec<usize>,
}

fn prepared<'a>(
    defs: &'a Definitions,
    name: &str,
    caster: Player,
    active: Player,
    mut objects: Vec<SetupObject>,
    random_outcomes: Vec<u64>,
) -> Fixture<'a> {
    objects.insert(0, object(CARD, caster, Hand));
    let name = format!("{name}-{caster:?}");
    Fixture::from_case(
        defs,
        rules::Case {
            schema: 5,
            flow: rules::Flow::Turns,
            name: name.clone(),
            source: rules::Source {
                engine: "project-original".into(),
                revision: "C03 Once Upon a Time v1".into(),
                file: if name.starts_with("rust-") {
                    file!()
                } else {
                    WINDOWS
                }
                .into(),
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

fn query(g: &Fixture<'_>, caster: Player, spell: Id) -> CostPrompt {
    let legal = Query::SpellCast(spell);
    let revision = g.0.revision;
    let before = g.game().snapshot().clone();
    assert!(
        g.0.query_for_payment(revision, caster.opponent(), legal.clone(), true)
            .is_err()
    );
    let Prompt::SpellCast(prompt) =
        g.0.query_for_payment(revision, caster, legal, true)
            .unwrap()
    else {
        panic!("expected ordinary untargeted announcement");
    };
    assert_eq!(g.game().snapshot(), &before);
    prompt
}

fn free(spell: Id) -> Action {
    Action::CastSpellPaid {
        spell,
        payment: CastPayment::Alternative(AlternativePayment::WithoutManaCost),
    }
}

fn paid(spell: Id, payment: [u16; 6]) -> Action {
    Action::CastSpell { spell, payment }
}

fn choice(card: Option<Id>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::RevealAndKeep { card },
    }
}

fn library(g: &Fixture<'_>, seat: Player) -> Vec<Id> {
    // Test-only ordered state. The game exposes library cards through the private prompt.
    let state = serde_json::to_value(g.game().snapshot()).unwrap();
    serde_json::from_value(state["turn"]["libraries"][seat.index()].clone()).unwrap()
}

fn names(cards: impl IntoIterator<Item = PublicObject>) -> Vec<String> {
    cards.into_iter().map(|card| card.card).collect()
}

fn private_look(g: &Fixture<'_>, caster: Player) -> (Vec<PublicObject>, Vec<Id>) {
    let other = caster.opponent();
    assert_eq!(g.game().resolution_prompt(other), Err(Error::Priority));
    let opponent = g.0.observe(other).unwrap();
    assert!(opponent.prompt.is_none());
    let Some(Prompt::Resolution(ResolutionPrompt::RevealAndKeep {
        actor,
        cards,
        candidates,
    })) = g.0.observe(caster).unwrap().prompt
    else {
        panic!("expected private look and optional selection");
    };
    assert_eq!(actor, caster);
    for card in &cards {
        for view in [g.view(caster), g.view(other)] {
            assert_no_private_id(&view, card.id);
            assert!(!view.mana_values.contains_key(&card.id));
        }
        assert_eq!(card.zone, Library);
        assert_eq!(card.owner, caster);
    }
    (cards, candidates)
}

fn verify_recording(g: &Fixture<'_>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    assert_eq!(
        record.case.random_outcomes,
        g.game().recorded_random_outcomes()
    );
    for (index, expected) in &g.1 {
        assert_eq!(&record.case.decisions[*index], expected);
    }
    export("ONCE_RECORDINGS", &record.case.name, &record);
    record
}

fn export(var: &str, name: &str, data: &impl Serialize) {
    if let Some(dir) = std::env::var_os(var) {
        std::fs::write(
            Path::new(&dir).join(format!("{name}.json")),
            serde_json::to_vec(data).unwrap(),
        )
        .unwrap();
    }
}

fn run_window(defs: &Definitions, caster: Player, window: &Window) {
    let mut objects: Vec<_> = window
        .library
        .iter()
        .map(|card| object(card, caster, Library))
        .collect();
    let first_forest = Id(objects.len() as u64 + 2);
    if window.paid {
        objects.extend((0..2).map(|_| object("Forest", caster, Battlefield)));
    }
    let prior = Id(objects.len() as u64 + 2);
    if window.prior_cast {
        objects.push(object(PRIOR, caster, Hand));
    }
    let outsider = Id(objects.len() as u64 + 2);
    objects.push(object("Forest", caster.opponent(), Library));
    let mut g = prepared(
        defs,
        &window.name,
        caster,
        caster,
        objects,
        window.random.clone(),
    );
    let starting_library = library(&g, caster);
    let looked_ids = &starting_library[..starting_library.len().min(5)];

    if window.prior_cast {
        g.act(paid(prior, [0; 6]));
        g.pair();
        assert_eq!(public(&g.view(caster), PRIOR, Battlefield), 1);
        g.reject(caster, g.0.revision, free(SPELL));
    } else {
        g.reject(caster, g.0.revision, paid(SPELL, [0; 6]));
    }
    let prompt = query(&g, caster, SPELL);
    assert_eq!(
        prompt.cost,
        ManaCost {
            generic: 1,
            required: GREEN,
            ..Default::default()
        }
    );
    assert_eq!(prompt.available, [0; 6]);
    assert_eq!(
        prompt.alternative,
        (!window.prior_cast).then_some(AlternativeCastOption {
            choice: AlternativePrompt::WithoutManaCost,
            cost: ManaCost::default(),
        })
    );
    let view = g.view(caster);
    assert_eq!(view.mana_values[&SPELL], 2);
    assert_eq!(
        view.characteristics[&SPELL].types,
        [CardType::Instant].into()
    );
    assert_eq!(view.characteristics[&SPELL].colors, [Color::Green].into());
    assert_no_private_id(&g.view(caster.opponent()), SPELL);

    if window.paid {
        let announced = paid(SPELL, [0, 0, 0, 0, 2, 0]);
        let abilities = vec![
            use_mana(first_forest.0, Mana::Green),
            use_mana(first_forest.0 + 1, Mana::Green),
        ];
        g.reject(
            caster,
            g.0.revision,
            staged(announced.clone(), abilities[..1].to_vec()),
        );
        g.act(staged(announced, abilities));
    } else {
        g.act(free(SPELL));
    }
    let on_stack = g.view(caster);
    let spell = on_stack.stack.last().unwrap();
    assert_ne!(spell.object, SPELL);
    assert_eq!(on_stack.mana_values[&spell.object], 2);
    assert!(matches!(spell.kind, SpellKind::Instructions { .. }));
    assert_eq!(
        spell.cost_choice,
        (!window.paid).then_some(CastCostChoice::Alternative {
            payment: AlternativePayment::WithoutManaCost,
            life_paid: 0,
        })
    );
    let mana_paid = usize::from(window.paid) * 2;
    assert_eq!(
        on_stack
            .state
            .public_objects
            .iter()
            .filter(|o| o.card == "Forest" && o.tapped)
            .count(),
        mana_paid
    );
    assert!(g.game().recorded_random_outcomes().is_empty());
    g.pair();

    let (looked, candidates) = if looked_ids.is_empty() {
        assert!(g.game().resolution_prompt(caster).unwrap().is_none());
        (vec![], vec![])
    } else {
        let (cards, ids) = private_look(&g, caster);
        assert_eq!(cards.iter().map(|o| o.id).collect::<Vec<_>>(), looked_ids);
        assert_eq!(
            ids,
            window
                .candidates
                .iter()
                .map(|&i| looked_ids[i])
                .collect::<Vec<_>>()
        );
        for invalid in looked_ids
            .iter()
            .filter(|id| !ids.contains(id))
            .chain(&starting_library[looked_ids.len()..])
            .chain([&outsider])
        {
            g.reject(caster, g.0.revision, choice(Some(*invalid)));
        }
        g.reject(caster.opponent(), g.0.revision, choice(None));
        let keep = window.keep.map(|i| looked_ids[i]);
        assert!(g.game().recorded_random_outcomes().is_empty());
        g.act(choice(keep));
        let candidate_names: Vec<_> = cards
            .iter()
            .filter(|o| ids.contains(&o.id))
            .map(|o| o.card.clone())
            .collect();
        (names(cards), candidate_names)
    };

    let selected: Vec<_> = window
        .keep
        .map(|i| window.library[i].clone())
        .into_iter()
        .collect();
    let expected: Vec<_> = starting_library[looked_ids.len()..]
        .iter()
        .copied()
        .chain(window.bottom.iter().map(|&i| looked_ids[i]))
        .collect();
    assert_eq!(library(&g, caster), expected);
    assert_eq!(library(&g, caster.opponent()), [outsider]);
    let final_view = g.view(caster);
    assert_eq!(names(final_view.state.own_hand.clone()), selected);
    assert_eq!(final_view.revealed_cards, selected);
    assert_eq!(g.view(caster.opponent()).revealed_cards, selected);
    if let Some(card) = final_view.state.own_hand.first() {
        assert_ne!(card.id, looked_ids[window.keep.unwrap()]);
        assert_no_private_id(&g.view(caster.opponent()), card.id);
    }
    let graveyard: Vec<_> = final_view
        .state
        .public_objects
        .into_iter()
        .filter(|o| o.zone == Graveyard && o.owner == caster)
        .collect();
    assert_eq!(graveyard.len(), 1);
    assert_ne!(graveyard[0].id, SPELL);
    assert_eq!(names(graveyard), [CARD]);
    assert!(final_view.stack.is_empty());
    assert_eq!(g.game().recorded_random_outcomes(), window.random);

    let record = verify_recording(&g);
    export(
        "ONCE_PROJECTIONS",
        &record.case.name,
        &json!({
            "alternative_available": prompt.alternative.is_some(),
            "cast": { "mana_value": 2, "mana_paid": mana_paid, "targets": 0 },
            "look": { "cards": looked, "candidates": candidates },
            "final": {
                "hand": selected,
                "revealed": final_view.revealed_cards,
                "graveyard": [CARD],
                "unchanged_top": &window.library[looked_ids.len()..],
                "bottom_order": window.bottom.iter().map(|&i| &window.library[i]).collect::<Vec<_>>(),
                "stack_size": final_view.stack.len(),
            },
        }),
    );
}

#[test]
fn ordinary_paid_and_free_windows_with_private_resolution_and_both_seat_replays() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/once-upon-a-time/windows.json"
    ))
    .unwrap();
    for window in &windows {
        for caster in SEATS {
            run_window(&defs, caster, window);
        }
    }
}

#[test]
fn prior_opponent_cast_and_mana_ability_leave_the_alternative_available_off_turn() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let other = caster.opponent();
        let mut g = prepared(
            &defs,
            "rust-off-turn",
            caster,
            other,
            vec![
                object("Lightning Bolt", other, Hand),
                object("Mountain", other, Battlefield),
                object("Forest", caster, Battlefield),
                object("Swamp", caster, Library),
            ],
            vec![],
        );
        g.act(staged(
            cast(2, Target::Player(caster), RED),
            vec![use_mana(3, Mana::Red)],
        ));
        g.pass();
        tap(&mut g, 4, Mana::Green);
        assert!(query(&g, caster, SPELL).alternative.is_some());
        g.bot(&free(SPELL));
        assert_eq!(g.view(caster).turn.unwrap().spells_cast, [1; 2]);
        assert_eq!(g.view(caster).mana[caster.index()], GREEN);
        g.pair();
        let (_, candidates) = private_look(&g, caster);
        g.bot(&choice(candidates.first().copied()));
        assert_eq!(g.view(other).revealed_cards, ["Swamp"]);
        g.pair();
        assert_eq!(g.view(caster).state.life[caster.index()], 17);
        verify_recording(&g);
    }
}

#[test]
fn countered_first_cast_consumes_eligibility_across_turns() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let other = caster.opponent();
        let mut g = prepared(
            &defs,
            "rust-countered",
            caster,
            caster,
            vec![
                object(CARD, caster, Hand),
                object(CARD, other, Hand),
                object("Counterspell", other, Hand),
                object("Island", other, Battlefield),
                object("Island", other, Battlefield),
                object("Forest", other, Library),
                object("Swamp", caster, Library),
                object("Island", caster, Library),
            ],
            vec![],
        );
        g.act(free(SPELL));
        assert!(query(&g, caster, Id(2)).alternative.is_none());
        let target = g.top(caster);
        g.pass();
        assert!(query(&g, other, Id(3)).alternative.is_some());
        g.act(staged(
            cast(4, Target::Object(target), [0, 2, 0, 0, 0, 0]),
            vec![use_mana(5, Mana::Blue), use_mana(6, Mana::Blue)],
        ));
        g.pair();
        assert_eq!(public(&g.view(caster), CARD, Graveyard), 1);
        assert_eq!(library(&g, caster), [Id(8), Id(9)]);
        assert!(g.view(caster).revealed_cards.is_empty());
        for _ in 0..24 {
            if g.view(caster).turn.unwrap().number > 1 {
                break;
            }
            let actor = g.game().decision_actor().unwrap();
            match g.0.observe(actor).unwrap().prompt {
                Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                    g.act(Action::DeclareAttackers { attackers: vec![] });
                }
                Some(Prompt::Priority(_)) => g.pass(),
                prompt => panic!("unexpected turn transition prompt: {prompt:?}"),
            }
        }
        let turn = g.view(caster).turn.unwrap();
        assert_eq!(turn.number, 2);
        assert_eq!(turn.spells_cast, [0; 2]);
        assert!(query(&g, other, Id(3)).alternative.is_none());
        g.pass();
        assert!(query(&g, caster, Id(2)).alternative.is_none());
        g.reject(caster, g.0.revision, free(Id(2)));
        verify_recording(&g);
    }
}

#[test]
fn putting_a_spell_copy_on_the_stack_does_not_count_as_casting_it() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let other = caster.opponent();
        let mut g = prepared(
            &defs,
            "rust-stack-copy",
            caster,
            other,
            vec![
                object("Chain Lightning", other, Hand),
                object("Mountain", other, Battlefield),
                object("Mountain", caster, Battlefield),
                object("Mountain", caster, Battlefield),
            ],
            vec![],
        );
        g.act(staged(
            cast(2, Target::Player(caster), RED),
            vec![use_mana(3, Mana::Red)],
        ));
        g.pair();
        g.act(staged(
            Action::Resolve {
                choice: ResolutionChoice::PayMana {
                    payment: Some([0, 0, 0, 2, 0, 0]),
                },
            },
            vec![use_mana(4, Mana::Red), use_mana(5, Mana::Red)],
        ));
        g.act(Action::Resolve {
            choice: ResolutionChoice::CopyTarget {
                target: Some(Target::Player(other)),
            },
        });
        let view = g.view(caster);
        assert_eq!(view.turn.unwrap().spells_cast[caster.index()], 0);
        assert!(view.state.public_objects.iter().any(|card| card.spell_copy));
        g.pass();
        assert!(query(&g, caster, SPELL).alternative.is_some());
        g.act(free(SPELL));
        g.pair();
        g.pair();
        g.act(Action::Resolve {
            choice: ResolutionChoice::PayMana { payment: None },
        });
        verify_recording(&g);
    }
}

#[test]
fn land_play_keeps_the_alternative_and_funding_still_charges_the_tax() {
    let defs = mtg_cards::negation_companion_definitions();
    for caster in SEATS {
        let mut g = prepared(
            &defs,
            "rust-taxed",
            caster,
            caster,
            vec![
                object("Forest", caster, Hand),
                object(
                    "Thalia, Guardian of Thraben",
                    caster.opponent(),
                    Battlefield,
                ),
            ],
            vec![],
        );
        g.act(Action::PlayLand { land: Id(2) });
        let forest = g
            .view(caster)
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "Forest")
            .unwrap()
            .id;
        let prompt = query(&g, caster, SPELL);
        assert_eq!(prompt.cost.generic, 2);
        assert_eq!(
            prompt.alternative,
            Some(AlternativeCastOption {
                choice: AlternativePrompt::WithoutManaCost,
                cost: ManaCost {
                    generic: 1,
                    ..Default::default()
                },
            })
        );
        g.reject(caster, g.0.revision, free(SPELL));
        let action = free(SPELL).with_mana_allocation(GREEN).unwrap();
        let abilities = vec![use_mana(forest.0, Mana::Green)];
        let preview =
            g.0.query_for_payment(
                g.0.revision,
                caster,
                Query::ManaPayment {
                    action: Box::new(action.clone()),
                    abilities: abilities.clone(),
                },
                true,
            )
            .unwrap();
        assert!(matches!(
            preview,
            Prompt::ManaPayment(p) if p.cost.generic == 1 && p.available == GREEN
        ));
        g.act(staged(action, abilities));
        let view = g.view(caster);
        assert_eq!(view.mana_values[&view.stack[0].object], 2);
        assert_eq!(view.mana[caster.index()], [0; 6]);
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.id == forest && o.tapped)
        );
        g.pair();
        assert_eq!(public(&g.view(caster), CARD, Graveyard), 1);
    }
}

#[test]
fn invalid_and_exhausted_tapes_fail_atomically_and_tampering_breaks_strict_replay() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let objects = ["Ponder", "Island", "Forest"].map(|card| object(card, caster, Library));
        for random in [vec![2], vec![2, 2]] {
            let mut g = prepared(
                &defs,
                "rust-incomplete-tape",
                caster,
                caster,
                objects.to_vec(),
                random,
            );
            g.act(free(SPELL));
            g.pair();
            private_look(&g, caster);
            let before = g.game().snapshot().clone();
            assert!(matches!(
                g.0.game.as_mut().unwrap().game.act(caster, &choice(None)),
                Err(Error::Random(_))
            ));
            assert_eq!(g.game().snapshot(), &before);
            assert!(g.game().recorded_random_outcomes().is_empty());
            g.reject(caster, g.0.revision, choice(None));
        }

        let mut g = prepared(
            &defs,
            "rust-strict-tape",
            caster,
            caster,
            objects.to_vec(),
            vec![2, 0],
        );
        g.act(free(SPELL));
        g.pair();
        g.act(choice(None));
        assert_eq!(library(&g, caster), [Id(3), Id(2), Id(4)]);
        let record = verify_recording(&g);
        let mut changed = record.clone();
        changed.case.random_outcomes[1] = 1;
        assert!(rules::verify(&changed, &defs).is_err());
        changed.case.random_outcomes[1] = 2;
        assert!(rules::verify(&changed, &defs).is_err());
        changed.case.random_outcomes.pop();
        assert!(rules::verify(&changed, &defs).is_err());
        let mut invalid = record.clone();
        invalid.case.decisions.last_mut().unwrap().action = choice(Some(Id(2)));
        assert!(rules::verify(&invalid, &defs).is_err());
        let mut wrong_view = record;
        wrong_view.checkpoints.last_mut().unwrap().observations[caster.opponent().index()]
            .revealed_cards
            .push("Forest".into());
        assert!(rules::verify(&wrong_view, &defs).is_err());
    }
}

#[test]
fn seeded_opening_exports_the_random_bottom_into_a_strict_replay() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let mut decks = [vec!["Plains".into(); 60], vec!["Plains".into(); 60]];
        decks[caster.index()] = [vec![CARD.into(); 4], vec!["Forest".into(); 56]].concat();
        let mut opening = OpeningSetup {
            starting_player: caster,
            decks,
            random_outcomes: vec![],
        };
        let mut game = Game::start_seeded(&defs, &opening, 2).unwrap();
        let mut decisions = vec![];
        let mut observations = vec![SEATS.map(|seat| game.observe(seat))];
        let mut act = |game: &mut Game<'_>, action| {
            let actor = game.decision_actor().unwrap();
            game.act(actor, &action).unwrap();
            decisions.push(Decision { actor, action });
            observations.push(SEATS.map(|seat| game.observe(seat)));
        };
        act(&mut game, Action::Mulligan { take: false });
        act(&mut game, Action::Mulligan { take: false });
        let spell = game
            .observe(caster)
            .state
            .own_hand
            .into_iter()
            .find(|o| o.card == CARD)
            .unwrap()
            .id;
        assert!(
            game.spell_cast_prompt(caster, spell)
                .unwrap()
                .alternative
                .is_some()
        );
        let opening_outcomes = game.recorded_random_outcomes().len();
        act(&mut game, free(spell));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let Some(ResolutionPrompt::RevealAndKeep {
            cards, candidates, ..
        }) = game.resolution_prompt(caster).unwrap()
        else {
            panic!("expected the opening library selection");
        };
        assert_eq!(cards.len(), 5);
        assert_eq!(
            game.resolution_prompt(caster.opponent()),
            Err(Error::Priority)
        );
        act(&mut game, choice(Some(candidates[0])));
        let view = game.observe(caster);
        opening.random_outcomes = game.recorded_random_outcomes().to_vec();
        assert_eq!(opening_outcomes, 118);
        assert_eq!(opening.random_outcomes.len(), opening_outcomes + 3);
        let name = format!("rust-seeded-opening-{caster:?}");
        let case = rules::Case {
            schema: 5,
            flow: rules::Flow::Opening,
            name: name.clone(),
            source: rules::Source {
                engine: "project-original".into(),
                revision: "C03 Once Upon a Time v1".into(),
                file: file!().into(),
                method: name.clone(),
                license: "project".into(),
            },
            setup: None,
            opening: Some(opening),
            random_outcomes: vec![],
            assertions: vec![rules::Expected {
                checkpoint: decisions.len(),
                life: [20; 2],
                stack_size: 0,
                progress: Progress::Active,
                step: Some(view.turn.unwrap().step),
                creatures: None,
                hand_sizes: Some([7; 2]),
                library_sizes: Some(view.state.library_sizes),
            }],
            decisions,
        };
        let record = rules::execute(&case, &defs).unwrap();
        assert_eq!(record.checkpoints.len(), observations.len());
        for (point, observed) in record.checkpoints.iter().zip(observations) {
            assert_eq!(point.observations, observed);
        }
        rules::verify(
            &serde_json::from_slice(&serde_json::to_vec(&record).unwrap()).unwrap(),
            &defs,
        )
        .unwrap();
        export("ONCE_RECORDINGS", &name, &record);
    }
}
