//! Frozen Bloodchief's Thirst through Session decisions and strict replay.
use super::*;
use serde_json::{Value, json};
use std::path::Path;

const CARD: &str = "Bloodchief's Thirst";
const INPUT: &str = "fixtures/bloodchiefs-thirst/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLACK: [u16; 6] = [0, 0, 1, 0, 0, 0];
const KICKER_PAYMENT: [u16; 6] = [0, 1, 2, 0, 1, 0];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    caster: Vec<String>,
    opponent: Vec<String>,
    kicked: bool,
    target: String,
    unkicked_targets: Vec<String>,
    kicked_targets: Vec<String>,
    destination: Zone,
    response: Option<String>,
}

fn fixture<'a>(
    defs: &'a Definitions,
    caster: Player,
    active: Player,
    label: &str,
    source: &str,
    extras: impl IntoIterator<Item = SetupObject>,
) -> Fixture<'a> {
    let opponent = caster.opponent();
    Fixture::with_source(
        defs,
        active,
        [20; 2],
        [
            object(CARD, caster, Hand),
            object("Swamp", caster, Battlefield),
            object("Swamp", caster, Battlefield),
            object("Island", caster, Battlefield),
            object("Forest", caster, Battlefield),
            object("Plains", caster, Library),
            object("Forest", opponent, Library),
            object("Ponder", opponent, Hand),
        ]
        .into_iter()
        .chain(extras)
        .collect(),
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Bloodchief's Thirst v1".into(),
            file: source.into(),
            method: format!("{label}-{caster:?}"),
            license: "project".into(),
        },
    )
}

fn find(g: &Fixture<'_>, owner: Player, zone: Zone, card: &str) -> Id {
    let view = g.view(owner);
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.owner == owner && o.zone == zone && o.card == card)
        .unwrap_or_else(|| panic!("missing {card} for {owner:?} in {zone:?}"))
        .id
}

fn thirst(spell: Id, target: Id, kicked: bool, payment: [u16; 6]) -> Action {
    let target = Target::Object(target);
    if kicked {
        Action::CastKicked {
            spell,
            target,
            payment,
        }
    } else {
        Action::Cast {
            spell,
            target,
            payment,
        }
    }
}

fn funding(kicked: bool) -> Vec<ManaUse> {
    let mut uses = vec![use_mana(2, Mana::Black)];
    if kicked {
        uses.extend([
            use_mana(3, Mana::Black),
            use_mana(4, Mana::Blue),
            use_mana(5, Mana::Green),
        ]);
    }
    uses
}

fn names(view: &View, targets: &[Target]) -> Vec<String> {
    let mut names = targets
        .iter()
        .map(|target| {
            let Target::Object(id) = target else {
                panic!("target is a player")
            };
            view.state
                .public_objects
                .iter()
                .find(|o| o.id == *id)
                .unwrap()
                .card
                .clone()
        })
        .collect::<Vec<_>>();
    names.sort_unstable();
    names
}

fn public_state(g: &Fixture<'_>, caster: Player) -> Value {
    let view = g.view(caster);
    let opponent = g.view(caster.opponent());
    assert_eq!(view.stack, opponent.stack);
    assert_eq!(view.state.public_objects, opponent.state.public_objects);
    let in_zone = |zone| {
        [caster, caster.opponent()].map(|owner| {
            let mut cards = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == zone && o.owner == owner)
                .map(|o| o.card.as_str())
                .collect::<Vec<_>>();
            cards.sort_unstable();
            cards
        })
    };
    json!({
        "battlefield": in_zone(Battlefield),
        "graveyard": in_zone(Graveyard),
        "exile": in_zone(Exile),
        "stack_size": view.stack.len(),
    })
}

fn record(g: &Fixture<'_>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    assert_eq!(
        recording.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    for (index, decision) in &g.1 {
        assert_eq!(&recording.case.decisions[*index], decision);
    }
    assert_eq!(rules::execute(&recording.case, defs).unwrap(), recording);
    let bytes = serde_json::to_vec(&recording).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    write("THIRST_RECORDINGS", &recording.case.name, &bytes);
    recording
}

fn write(dir: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(dir) {
        std::fs::write(Path::new(&dir).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn reject_replay_tampering(defs: &Definitions, recording: &rules::Recording, target: Id) {
    let mut wrong_announcement = recording.clone();
    let Action::PayWithManaAbilities { action, .. } =
        &mut wrong_announcement.case.decisions[0].action
    else {
        panic!("expected staged kicker");
    };
    **action = thirst(Id(1), target, false, KICKER_PAYMENT);
    let mut wrong_kicker = recording.clone();
    wrong_kicker.checkpoints[1].observations[0].stack[0].cost_choice = None;
    let mut wrong_observation = recording.clone();
    wrong_observation.checkpoints[1].observations[1]
        .state
        .hand_sizes[0] += 1;
    for (name, altered) in [
        ("wrong-announcement", wrong_announcement),
        ("wrong-kicker", wrong_kicker),
        ("wrong-observation", wrong_observation),
    ] {
        assert!(rules::verify(&altered, defs).is_err());
        if recording.case.name.ends_with("-One") {
            write(
                "THIRST_REJECTED",
                name,
                &serde_json::to_vec(&altered).unwrap(),
            );
        }
    }
}

fn native_window(defs: &Definitions, window: &Window, caster: Player) -> Value {
    let opponent = caster.opponent();
    let mut objects = [(caster, &window.caster), (opponent, &window.opponent)]
        .into_iter()
        .flat_map(|(player, cards)| {
            cards
                .iter()
                .map(move |card| object(card, player, Battlefield))
        })
        .collect::<Vec<_>>();
    if let Some(response) = &window.response {
        objects.extend([
            object(response, opponent, Hand),
            object("Mountain", opponent, Battlefield),
        ]);
    }
    let mut g = fixture(defs, caster, caster, &window.name, INPUT, objects);
    let view = g.view(caster);
    assert_eq!(view.mana_values[&Id(1)], 1);
    assert_eq!(
        view.characteristics[&Id(1)].types,
        [CardType::Sorcery].into()
    );
    assert_eq!(view.characteristics[&Id(1)].colors, [Color::Black].into());
    assert!(!serde_json::to_string(&view).unwrap().contains("Ponder"));
    assert!(
        !serde_json::to_string(&g.view(opponent))
            .unwrap()
            .contains(CARD)
    );
    let prompt = g.query_cast(caster, Id(1));
    assert_eq!(prompt.target_count, TargetCount::default());
    assert_eq!(prompt.cost.required, BLACK);
    assert_eq!(prompt.cost.generic, 0);
    assert_eq!(names(&view, &prompt.targets), window.unkicked_targets);
    let kicker = prompt.kicker.unwrap();
    assert_eq!(kicker.additional_cost.required, BLACK);
    assert_eq!(kicker.additional_cost.generic, 2);
    assert_eq!(kicker.total_cost.required, [0, 0, 2, 0, 0, 0]);
    assert_eq!(kicker.total_cost.generic, 2);
    assert_eq!(names(&view, &kicker.targets), window.kicked_targets);
    assert!(
        g.game()
            .priority_prompt_for_payment(caster, true)
            .unwrap()
            .spells
            .contains(&Id(1))
    );
    assert!(
        !g.game()
            .priority_prompt(caster)
            .unwrap()
            .spells
            .contains(&Id(1))
    );
    let candidates = if window.kicked {
        &kicker.targets
    } else {
        &prompt.targets
    };
    let target = find(&g, opponent, Battlefield, &window.target);
    assert!(candidates.contains(&Target::Object(target)));
    let mut trace = json!({"initial": {"public": public_state(&g, caster), "mana_value": 1}});
    let payment = if window.kicked { KICKER_PAYMENT } else { BLACK };
    let action = thirst(Id(1), target, window.kicked, payment);
    let abilities = funding(window.kicked);
    let revision = g.0.revision;
    let before = g.game().snapshot().clone();
    let query = |uses| Query::ManaPayment {
        action: Box::new(action.clone()),
        abilities: uses,
    };
    let Prompt::ManaPayment(locked) =
        g.0.query_for_payment(revision, caster, query(vec![]), true)
            .unwrap()
    else {
        panic!("expected locked payment")
    };
    assert_eq!(
        locked.cost,
        if window.kicked {
            kicker.total_cost
        } else {
            prompt.cost
        }
    );
    assert_eq!(locked.available, [0; 6]);
    let Prompt::ManaPayment(funded) =
        g.0.query_for_payment(revision, caster, query(abilities.clone()), true)
            .unwrap()
    else {
        panic!("expected funded payment")
    };
    assert_eq!(funded.available, payment);
    assert_eq!(funded.cost, locked.cost);
    assert_eq!(g.game().snapshot(), &before);
    assert_eq!(g.0.revision, revision);
    g.reject(
        caster,
        revision,
        staged(
            thirst(Id(1), target, window.kicked, [0; 6]),
            abilities.clone(),
        ),
    );
    for illegal in [Id(2), Id(8)] {
        g.reject(
            caster,
            revision,
            staged(
                thirst(Id(1), illegal, window.kicked, payment),
                abilities.clone(),
            ),
        );
    }
    if !prompt.targets.contains(&Target::Object(target)) {
        g.reject(
            caster,
            revision,
            staged(thirst(Id(1), target, false, BLACK), funding(false)),
        );
    }
    let funded_cast = staged(action, abilities);
    g.reject(opponent, revision, funded_cast.clone());
    g.act(funded_cast);

    let view = g.view(opponent);
    let stack = &view.stack[0];
    assert_ne!(stack.object, Id(1));
    assert_eq!(stack.controller, caster);
    assert_eq!(
        stack.cost_choice,
        window.kicked.then_some(CastCostChoice::Kicked {
            without_mana_cost: false
        })
    );
    assert!(
        matches!(stack.kind, SpellKind::Targeted { target: Target::Object(id), .. } if id == target)
    );
    assert_eq!(view.mana_values[&stack.object], 1);
    assert_eq!(
        view.state
            .public_objects
            .iter()
            .filter(|o| o.owner == caster && o.tapped)
            .count(),
        if window.kicked { 4 } else { 1 }
    );
    assert_eq!(view.mana[caster.index()], [0; 6]);
    trace["cast"] = json!({
        "candidates": names(&view, candidates), "kicked": window.kicked, "target": window.target,
        "mana_value": view.mana_values[&stack.object], "mana_paid": payment.into_iter().sum::<u16>(),
        "black_paid": payment[2], "stack_size": view.stack.len(),
    });
    if let Some(response) = &window.response {
        g.pass();
        let bolt = find(&g, opponent, Hand, response);
        let mountain = find(&g, opponent, Battlefield, "Mountain");
        g.act(staged(
            cast(bolt.0, Target::Object(target), [0, 0, 0, 1, 0, 0]),
            vec![use_mana(mountain.0, Mana::Red)],
        ));
        g.pair();
        assert_eq!(g.top(caster), stack.object);
        assert_ne!(find(&g, opponent, Graveyard, &window.target), target);
        trace["after_response"] = public_state(&g, caster);
    } else {
        trace["after_response"] = Value::Null;
    }
    g.pair();
    let destination = find(&g, opponent, window.destination, &window.target);
    assert_eq!(destination == target, window.destination == Battlefield);
    assert_ne!(find(&g, caster, Graveyard, CARD), stack.object);
    trace["final"] = public_state(&g, caster);
    let recording = record(&g);
    if window.name == "kicked-walker" {
        reject_replay_tampering(defs, &recording, target);
    }
    write(
        "THIRST_PROJECTIONS",
        &recording.case.name,
        &serde_json::to_vec(&trace).unwrap(),
    );
    trace
}

#[test]
fn paired_native_windows_and_replay() {
    let defs = mtg_cards::turn_scenario_definitions();
    if let Some(path) = std::env::var_os("THIRST_CATALOGUE") {
        std::fs::write(
            path,
            serde_json::to_vec(&defs.keys().collect::<Vec<_>>()).unwrap(),
        )
        .unwrap();
    }
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/bloodchiefs-thirst/windows.json"
    ))
    .unwrap();
    for window in &windows {
        let [one, two] = SEATS.map(|caster| native_window(&defs, window, caster));
        assert_eq!(one, two, "{}", window.name);
    }
}

#[test]
fn bots_choose_the_base_cost_or_fund_kicker_from_public_targets() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        for (card, kicked) in [
            ("Grizzly Bears", false),
            ("Kaito, Bane of Nightmares", true),
        ] {
            let mut g = fixture(
                &defs,
                caster,
                caster,
                &format!("bot-{kicked}"),
                file!(),
                [
                    object(card, opponent, Battlefield),
                    object("Ornithopter", caster, Battlefield),
                ],
            );
            let target = find(&g, opponent, Battlefield, card);
            g.0.controls[caster.index()] = Control::Bot;
            g.0.advance().unwrap();
            g.0.controls[caster.index()] = Control::Human;
            let view = g.view(caster);
            assert_eq!(view.stack.len(), 1);
            assert_eq!(
                view.stack[0].cost_choice,
                kicked.then_some(CastCostChoice::Kicked {
                    without_mana_cost: false
                })
            );
            assert!(
                matches!(view.stack[0].kind, SpellKind::Targeted { target: Target::Object(id), .. } if id == target)
            );
            g.pair();
            find(&g, opponent, Graveyard, card);
            let recording = record(&g);
            assert!(matches!(&recording.case.decisions[0].action,
                Action::PayWithManaAbilities { action, .. }
                    if (kicked && matches!(**action, Action::CastKicked { .. }))
                        || (!kicked && matches!(**action, Action::Cast { .. }))));
        }
    }
}

#[test]
fn timing_and_second_black_are_required_before_commit() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let extra = [
            object("Craw Wurm", opponent, Battlefield),
            object("Plains", caster, Battlefield),
        ];
        let mut g = fixture(&defs, caster, opponent, "off-turn", file!(), extra.clone());
        let target = find(&g, opponent, Battlefield, "Craw Wurm");
        let action = thirst(Id(1), target, true, KICKER_PAYMENT);
        g.pass();
        assert!(
            !g.game()
                .priority_prompt_for_payment(caster, true)
                .unwrap()
                .spells
                .contains(&Id(1))
        );
        g.reject(caster, g.0.revision, staged(action, funding(true)));
        record(&g);

        let mut g = fixture(&defs, caster, caster, "second-black", file!(), extra);
        let plains = find(&g, caster, Battlefield, "Plains");
        let one_black = [
            use_mana(2, Mana::Black),
            use_mana(4, Mana::Blue),
            use_mana(5, Mana::Green),
            use_mana(plains.0, Mana::White),
        ];
        let allocation = [1, 1, 1, 0, 1, 0];
        let action = thirst(Id(1), target, true, allocation);
        let locked = g
            .game()
            .mana_payment_prompt(caster, &action, &one_black)
            .unwrap();
        assert_eq!(locked.available, allocation);
        assert!(locked.cost.mana_payment(locked.available).is_none());
        g.reject(caster, g.0.revision, staged(action, one_black.to_vec()));
        g.act(staged(
            thirst(Id(1), target, true, KICKER_PAYMENT),
            funding(true),
        ));
        g.pair();
        find(&g, opponent, Graveyard, "Craw Wurm");
        record(&g);
    }
}

#[test]
fn target_types_are_current_and_rechecked_when_the_spell_resolves() {
    const REMOVE_TYPE: &str = "Test remove creature type";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        REMOVE_TYPE.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::ChangeCharacteristics {
                target_type: Some(CardType::Creature),
                changes: vec![layers::Change::Types {
                    add: [CardType::Artifact].into(),
                    remove: [CardType::Creature].into(),
                }],
                duration: continuous::Duration::UntilCleanup,
            },
        },
    );
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            caster,
            caster,
            "current-types",
            file!(),
            [
                object("Unlicensed Hearse", caster, Battlefield),
                object("Grizzly Bears", caster, Battlefield),
                object(REMOVE_TYPE, opponent, Hand),
                object("Ponder", opponent, Graveyard),
            ],
        );
        let hearse = find(&g, caster, Battlefield, "Unlicensed Hearse");
        let bears = find(&g, caster, Battlefield, "Grizzly Bears");
        let targets = g.query_cast(caster, Id(1)).targets;
        assert_eq!(targets, [Target::Object(bears)]);
        g.act(Action::ActivateArtifactExileCards {
            source: hearse,
            cards: vec![find(&g, opponent, Graveyard, "Ponder")],
        });
        g.pair();
        g.act(Action::Crew {
            source: hearse,
            creatures: vec![bears],
        });
        g.pair();
        let prompt = g.query_cast(caster, Id(1));
        assert!(prompt.targets.contains(&Target::Object(hearse)));
        assert_eq!(g.view(caster).mana_values[&hearse], 2);
        g.act(staged(thirst(Id(1), hearse, false, BLACK), funding(false)));
        g.pass();
        g.act(cast(
            find(&g, opponent, Hand, REMOVE_TYPE).0,
            Target::Object(hearse),
            [0; 6],
        ));
        g.pair();
        assert_eq!(
            g.view(caster).characteristics[&hearse].types,
            [CardType::Artifact].into()
        );
        g.pair();
        assert_eq!(find(&g, caster, Battlefield, "Unlicensed Hearse"), hearse);
        find(&g, caster, Graveyard, CARD);
        record(&g);
    }
}

#[test]
fn mana_value_comes_from_the_copied_creature() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            caster,
            caster,
            "copied-mana-value",
            file!(),
            [
                object("Mockingbird", caster, Hand),
                object("Forest", caster, Battlefield),
                object("Forest", caster, Battlefield),
                object("Craw Wurm", opponent, Battlefield),
            ],
        );
        let bird = find(&g, caster, Hand, "Mockingbird");
        let wurm = find(&g, opponent, Battlefield, "Craw Wurm");
        assert_eq!(g.view(caster).mana_values[&bird], 1);
        g.act(staged(
            Action::CastSpellWithX {
                spell: bird,
                x: 5,
                payment: [0, 1, 2, 0, 3, 0],
            },
            [
                funding(true),
                vec![use_mana(10, Mana::Green), use_mana(11, Mana::Green)],
            ]
            .concat(),
        ));
        g.pair();
        g.act(Action::ChooseEntryCopy {
            template: Some(wurm),
        });
        let copy = find(&g, caster, Battlefield, "Craw Wurm");
        let view = g.view(caster);
        assert_eq!(view.mana_values[&copy], 6);
        let prompt = g.query_cast(caster, Id(1));
        assert!(!prompt.targets.contains(&Target::Object(copy)));
        assert!(
            prompt
                .kicker
                .unwrap()
                .targets
                .contains(&Target::Object(copy))
        );
        record(&g);
    }
}

#[test]
fn spell_copies_keep_the_announced_target_restriction_and_kicker_choice() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Twincast".into(),
        Definition::Instant {
            cost: ManaCost {
                required: [0, 2, 0, 0, 0, 0],
                ..Default::default()
            },
            effect: Effect::CopyInstantOrSorcery {
                count: 1,
                may_choose_new_targets: true,
            },
        },
    );
    for caster in SEATS {
        let opponent = caster.opponent();
        for kicked in [false, true] {
            let mut g = fixture(
                &defs,
                caster,
                caster,
                &format!("stack-copy-{kicked}"),
                file!(),
                [
                    object("Grizzly Bears", caster, Battlefield),
                    object("Craw Wurm", opponent, Battlefield),
                    object("Ornithopter", opponent, Battlefield),
                    object("Twincast", opponent, Hand),
                    object("Island", opponent, Battlefield),
                    object("Island", opponent, Battlefield),
                ],
            );
            let bears = find(&g, caster, Battlefield, "Grizzly Bears");
            let wurm = find(&g, opponent, Battlefield, "Craw Wurm");
            let thopter = find(&g, opponent, Battlefield, "Ornithopter");
            g.act(staged(
                thirst(
                    Id(1),
                    bears,
                    kicked,
                    if kicked { KICKER_PAYMENT } else { BLACK },
                ),
                funding(kicked),
            ));
            let original = g.view(caster).stack[0].clone();
            g.pass();
            g.act(staged(
                cast(12, Target::Object(original.object), [0, 2, 0, 0, 0, 0]),
                vec![use_mana(13, Mana::Blue), use_mana(14, Mana::Blue)],
            ));
            g.pair();
            let Some(Prompt::Resolution(ResolutionPrompt::CopyTarget { targets, .. })) =
                g.0.observe(opponent).unwrap().prompt
            else {
                panic!("expected copy retarget prompt")
            };
            assert_eq!(targets.contains(&Target::Object(wurm)), kicked);
            let choose = |target| Action::Resolve {
                choice: ResolutionChoice::CopyTarget {
                    target: Some(Target::Object(target)),
                },
            };
            if !kicked {
                g.reject(opponent, g.0.revision, choose(wurm));
            }
            let new_target = if kicked { wurm } else { thopter };
            g.act(choose(new_target));
            let view = g.view(caster);
            let copy = &view.stack[1];
            assert_eq!(view.stack[0], original);
            assert_eq!(copy.controller, opponent);
            assert_ne!(copy.object, original.object);
            assert_eq!(copy.cost_choice, original.cost_choice);
            assert_eq!(view.mana_values[&copy.object], 1);
            g.pair();
            g.pair();
            assert_ne!(find(&g, caster, Graveyard, "Grizzly Bears"), bears);
            find(
                &g,
                opponent,
                Graveyard,
                if kicked { "Craw Wurm" } else { "Ornithopter" },
            );
            assert!(
                !g.view(caster)
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.spell_copy)
            );
            record(&g);
        }
    }
}

#[test]
fn casting_a_card_copy_without_its_mana_cost_still_pays_kicker() {
    const PRODUCER: &str = "Test free card copy";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        PRODUCER.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::CopyCardAndMayCast {
                zone: CardCopyZone::Graveyard,
                without_mana_cost: true,
            },
        },
    );
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            caster,
            opponent,
            "free-copy",
            file!(),
            [
                object(PRODUCER, caster, Hand),
                object(CARD, caster, Graveyard),
                object("Craw Wurm", opponent, Battlefield),
            ],
        );
        let original = find(&g, caster, Graveyard, CARD);
        let wurm = find(&g, opponent, Battlefield, "Craw Wurm");
        g.pass();
        g.act(cast(
            find(&g, caster, Hand, PRODUCER).0,
            Target::Object(original),
            [0; 6],
        ));
        g.pair();
        let Some(ResolutionPrompt::CastCardCopy(offer)) =
            g.game().resolution_prompt(caster).unwrap()
        else {
            panic!("expected free cast")
        };
        let Some(ResolutionCastOptions::Targeted(prompt)) = offer.options.as_ref() else {
            panic!("the free kicker must be offered without any legal base targets")
        };
        let kicker = prompt.kicker.as_ref().unwrap();
        assert!(offer.without_mana_cost && prompt.cost.is_zero() && prompt.targets.is_empty());
        assert_eq!(kicker.total_cost, kicker.additional_cost);
        let payment = [0, 1, 1, 0, 1, 0];
        let choose = |payment| Action::Resolve {
            choice: ResolutionChoice::CastCardCopy {
                cast: Some(Box::new(thirst(offer.copy, wurm, true, payment))),
            },
        };
        let uses = vec![
            use_mana(2, Mana::Black),
            use_mana(4, Mana::Blue),
            use_mana(5, Mana::Green),
        ];
        g.reject(caster, g.0.revision, choose([0; 6]));
        g.act(staged(choose(payment), uses));
        let view = g.view(caster);
        let spell = &view.stack[0];
        assert_eq!(
            spell.cost_choice,
            Some(CastCostChoice::Kicked {
                without_mana_cost: true
            })
        );
        assert_eq!(view.mana_values[&spell.object], 1);
        g.pair();
        assert_eq!(find(&g, caster, Graveyard, CARD), original);
        find(&g, opponent, Graveyard, "Craw Wurm");
        assert!(
            !g.view(caster)
                .state
                .public_objects
                .iter()
                .any(|o| o.card_copy)
        );
        record(&g);
    }
}

#[test]
fn an_unkicked_cast_destroys_a_transformed_planeswalker_with_mana_value_one() {
    const FRONT: &str = "Tamiyo, Inquisitive Student";
    const BACK: &str = "Tamiyo, Seasoned Scholar";
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let mut g = fixture(
            &defs,
            caster,
            caster,
            "back-face",
            file!(),
            [
                object(FRONT, caster, Battlefield),
                object("Brainstorm", caster, Hand),
                object("Forest", caster, Library),
                object("Island", caster, Library),
            ],
        );
        let blue = [0, 1, 0, 0, 0, 0];
        g.act(staged(
            Action::CastSpell {
                spell: find(&g, caster, Hand, "Brainstorm"),
                payment: blue,
            },
            vec![use_mana(4, Mana::Blue)],
        ));
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::HandToTop { candidates, .. })) =
            g.0.observe(caster).unwrap().prompt
        else {
            panic!("expected Brainstorm to put two cards back")
        };
        let cards = candidates
            .into_iter()
            .filter(|&id| id != Id(1))
            .take(2)
            .collect();
        g.act(Action::Resolve {
            choice: ResolutionChoice::Order { cards },
        });
        g.pair();

        let walker = find(&g, caster, Battlefield, BACK);
        let view = g.view(caster);
        assert_eq!(
            view.characteristics[&walker].types,
            [CardType::Planeswalker].into()
        );
        assert_eq!(view.mana_values[&walker], 1);
        assert!(
            g.query_cast(caster, Id(1))
                .targets
                .contains(&Target::Object(walker))
        );
        g.act(staged(thirst(Id(1), walker, false, BLACK), funding(false)));
        g.pair();
        assert_ne!(find(&g, caster, Graveyard, FRONT), walker);
        record(&g);
    }
}

#[test]
fn hexproof_gained_in_response_invalidates_a_kicked_target() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            caster,
            caster,
            "veil-response",
            file!(),
            [
                object("Craw Wurm", opponent, Battlefield),
                object("Veil of Summer", opponent, Hand),
                object("Forest", opponent, Battlefield),
            ],
        );
        let target = find(&g, opponent, Battlefield, "Craw Wurm");
        g.act(staged(
            thirst(Id(1), target, true, KICKER_PAYMENT),
            funding(true),
        ));
        g.pass();
        g.act(staged(
            Action::CastSpell {
                spell: find(&g, opponent, Hand, "Veil of Summer"),
                payment: [0, 0, 0, 0, 1, 0],
            },
            vec![use_mana(
                find(&g, opponent, Battlefield, "Forest").0,
                Mana::Green,
            )],
        ));
        g.pair();
        g.pair();
        assert_eq!(find(&g, opponent, Battlefield, "Craw Wurm"), target);
        find(&g, caster, Graveyard, CARD);
        record(&g);
    }
}

#[test]
fn spell_cost_modifiers_apply_after_adding_kicker() {
    const MODIFIER: &str = "Test spell cost modifier";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        MODIFIER.into(),
        Definition::Artifact {
            cost: ManaCost::default(),
            mana_ability: None,
            enter_triggers: vec![],
            static_abilities: [
                StaticAbility::ModifySpellCost {
                    player: SpellCostPlayer::Controller,
                    change: GenericCostChange::Reduce(2),
                },
                StaticAbility::ModifySpellCost {
                    player: SpellCostPlayer::Controller,
                    change: GenericCostChange::IncreaseRequired {
                        mana: Mana::Blue,
                        amount: 1,
                    },
                },
            ]
            .into(),
            ability: None,
        },
    );
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            caster,
            caster,
            "modified-cost",
            file!(),
            [
                object(MODIFIER, caster, Battlefield),
                object("Craw Wurm", opponent, Battlefield),
            ],
        );
        let target = find(&g, opponent, Battlefield, "Craw Wurm");
        let prompt = g.query_cast(caster, Id(1));
        assert_eq!(prompt.cost.required, [0, 1, 1, 0, 0, 0]);
        let kicker = prompt.kicker.unwrap();
        assert_eq!(kicker.total_cost.required, [0, 1, 2, 0, 0, 0]);
        assert_eq!(kicker.total_cost.generic, 0);
        let cast = thirst(Id(1), target, true, kicker.total_cost.required);
        let uses = funding(true)[..3].to_vec();
        let locked = g.game().mana_payment_prompt(caster, &cast, &uses).unwrap();
        assert_eq!(locked.cost, kicker.total_cost);
        g.act(staged(cast, uses));
        g.pair();
        find(&g, opponent, Graveyard, "Craw Wurm");
        record(&g);
    }
}
