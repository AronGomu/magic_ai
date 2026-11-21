//! Tamiyo through the same decisions and replay used by the headless host.
use super::*;
use mtg_core::{CounterKind, PublicObject};
use serde_json::{Value, json};
use std::path::Path;

const FRONT: &str = "Tamiyo, Inquisitive Student";
const BACK: &str = "Tamiyo, Seasoned Scholar";
const CLUE: &str = "Clue Token";
const DIVINATION: &str = "Divination";
const VANGUARD: &str = "Elite Vanguard";
const CENTAUR: &str = "Centaur Courser";
const GREEN: &str = "Veil of Summer";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const TWO_BLUE: [u16; 6] = [0, 2, 0, 0, 0, 0];
const THREE_BLUE: [u16; 6] = [0, 3, 0, 0, 0, 0];
const RED: [u16; 6] = [0, 0, 0, 1, 0, 0];
const WHITE: [u16; 6] = [1, 0, 0, 0, 0, 0];

fn definitions() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        DIVINATION.into(),
        Definition::Spell {
            cost: ManaCost {
                required: BLUE,
                generic: 2,
                ..Default::default()
            },
            timing: SpellTiming::Sorcery,
            instructions: vec![Instruction::Draw { count: 2 }],
        },
    );
    for (card, power, toughness, generic, required) in [
        (VANGUARD, 2, 1, 0, WHITE),
        (CENTAUR, 3, 3, 2, [0, 0, 0, 0, 1, 0]),
    ] {
        defs.insert(
            card.into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost {
                    generic,
                    required,
                    ..Default::default()
                },
                stats: Stats::Fixed { power, toughness },
                keywords: Default::default(),
                abilities: Default::default(),
            },
        );
    }
    defs
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    actor: Player,
    extras: Vec<SetupObject>,
) -> Fixture<'a> {
    let opponent = actor.opponent();
    let mut objects = vec![
        object(FRONT, actor, Battlefield),
        object(DIVINATION, actor, Hand),
    ];
    objects.extend((0..5).map(|_| object("Island", actor, Battlefield)));
    objects.extend(extras);
    objects.extend((0..17).map(|_| object("Forest", actor, Library)));
    objects.extend((0..8).map(|_| object("Plains", opponent, Library)));
    Fixture::with_source(
        defs,
        actor,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Tamiyo windows v1".into(),
            file: file!().into(),
            method: format!("{name}-{actor:?}"),
            license: "project".into(),
        },
    )
}

fn export(variable: &str, name: &str, bytes: &[u8]) {
    if let Some(directory) = std::env::var_os(variable) {
        std::fs::write(Path::new(&directory).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn seal(g: &Fixture<'_>, projection: Option<Value>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&recording).unwrap();
    let decoded = serde_json::from_slice(&bytes).unwrap();
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(decoded, recording);
    assert_eq!(rules::execute(&recording.case, defs).unwrap(), recording);
    assert_eq!(
        recording.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    for (index, decision) in &g.1 {
        assert_eq!(&recording.case.decisions[*index], decision);
    }
    for checkpoint in &recording.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.emblems, two.emblems);
        assert_eq!(one.attack_debuffs, two.attack_debuffs);
        for (viewer, other) in [(one, two), (two, one)] {
            assert!(
                viewer
                    .state
                    .public_objects
                    .iter()
                    .all(|o| !matches!(o.zone, Hand | Library))
            );
            for hidden in &other.state.own_hand {
                assert_no_private_id(viewer, hidden.id);
                assert!(!viewer.mana_values.contains_key(&hidden.id));
            }
        }
    }
    export("TAMIYO_RECORDINGS", &recording.case.name, &bytes);
    if let Some(projection) = projection {
        export(
            "TAMIYO_PROJECTIONS",
            &recording.case.name,
            &serde_json::to_vec_pretty(&projection).unwrap(),
        );
    }
    recording
}

fn permanent(view: &View, card: &str) -> PublicObject {
    view.state
        .public_objects
        .iter()
        .find(|o| o.zone == Battlefield && o.card == card)
        .unwrap_or_else(|| panic!("missing {card} on the battlefield"))
        .clone()
}

fn in_hand(view: &View, name: &str) -> Id {
    view.state
        .own_hand
        .iter()
        .find(|o| o.card == name)
        .unwrap_or_else(|| panic!("missing {name} in hand"))
        .id
}

fn priority(g: &Fixture<'_>, actor: Player) -> PriorityPrompt {
    let Some(Prompt::Priority(prompt)) = g.0.observe_for_payment(actor, true).unwrap().prompt
    else {
        panic!("expected priority for {actor:?}");
    };
    prompt
}

fn step_to(g: &mut Fixture<'_>, number: u32, step: Step) {
    for _ in 0..300 {
        let actor = g.game().decision_actor().expect("fixture is ongoing");
        let view = g.view(actor);
        let turn = view.turn.unwrap();
        if (turn.number, turn.step) == (number, step) {
            return;
        }
        assert!(
            turn.number <= number,
            "passed requested step {number} {step:?}"
        );
        let action = match g.0.observe(actor).unwrap().prompt.unwrap() {
            Prompt::Priority(_) => Action::Pass,
            Prompt::Turn(TurnPrompt::Attackers(_)) => {
                Action::DeclareAttackers { attackers: vec![] }
            }
            Prompt::Turn(TurnPrompt::Blockers(_)) => Action::DeclareBlockers { blocks: vec![] },
            Prompt::Turn(TurnPrompt::CombatDamage(_) | TurnPrompt::Discard(_)) => {
                crate::choose_decision(
                    g.game(),
                    &mut GeneralistPolicy::new(g.0.definitions),
                    &mut WorkBudget { remaining: 10000 },
                )
                .unwrap()
                .action
            }
            other => panic!("unexpected decision advancing to {number} {step:?}: {other:?}"),
        };
        g.act(action);
    }
    panic!("fixture did not reach {number} {step:?}");
}

fn divination(g: &mut Fixture<'_>, actor: Player) {
    let view = g.view(actor);
    let lands = view
        .state
        .public_objects
        .iter()
        .filter(|o| {
            o.controller == actor && o.zone == Battlefield && o.card == "Island" && !o.tapped
        })
        .take(3)
        .map(|o| use_mana(o.id.0, Mana::Blue))
        .collect();
    let spell = in_hand(&view, DIVINATION);
    assert!(priority(g, actor).untargeted_spells.contains(&spell));
    g.act(staged(
        Action::CastSpell {
            spell,
            payment: THREE_BLUE,
        },
        lands,
    ));
    g.pair();
}

fn assert_back(g: &Fixture<'_>, actor: Player, old_front: Id, owner: Player) -> Id {
    let view = g.view(actor);
    let back = permanent(&view, BACK);
    assert_ne!(back.id, old_front);
    assert_eq!((back.owner, back.controller), (owner, owner));
    assert_eq!(back.counters, [(CounterKind::Loyalty, 2)].into());
    assert!(!back.tapped);
    assert!(view.state.public_objects.iter().all(|o| o.id != old_front));
    assert_eq!(public(&view, FRONT, Exile), 0);
    let info = &view.characteristics[&back.id];
    assert_eq!(info.types, [CardType::Planeswalker].into());
    assert_eq!(info.subtypes, ["Tamiyo".into()].into());
    assert_eq!(info.supertypes, ["Legendary".into()].into());
    assert_eq!(info.colors, [Color::Blue, Color::Green].into());
    assert_eq!(info.stats, None);
    assert_eq!(view.mana_values[&back.id], 1);
    let faces = g.game().object_faces(back.id).unwrap();
    assert_eq!(
        (faces.original, faces.underlying, faces.effective),
        (FRONT, BACK, BACK)
    );
    assert!(faces.mana_cost(g.0.definitions).is_none());
    back.id
}

fn transform(g: &mut Fixture<'_>, actor: Player) -> Id {
    let front = permanent(&g.view(actor), FRONT).id;
    step_to(g, 3, Step::PrecombatMain);
    divination(g, actor);
    let stack = g.view(actor).stack;
    assert_eq!(stack.len(), 1);
    assert_eq!(stack[0].controller, actor);
    assert!(matches!(stack[0].kind, SpellKind::TriggeredAbility { source, .. } if source == front));
    g.pair();
    assert_back(g, actor, front, actor)
}

fn loyalty(walker: Id, ability: usize, target: Option<Id>) -> Action {
    Action::ActivateLoyalty {
        source: walker,
        ability,
        target: target.map(Target::Object),
    }
}

fn plus(g: &mut Fixture<'_>, actor: Player, walker: Id) {
    let action = loyalty(walker, 0, None);
    assert!(priority(g, actor).loyalty_actions.contains(&action));
    g.act(action);
    g.pair();
}

fn count_loyalty(view: &View) -> u16 {
    permanent(view, BACK).counters[&CounterKind::Loyalty]
}

fn attack_and_third_draw(defs: &Definitions, actor: Player) {
    let opponent = actor.opponent();
    let mut g = fixture(
        defs,
        "attack_and_third_draw",
        actor,
        vec![object(CENTAUR, opponent, Battlefield)],
    );
    let front = permanent(&g.view(actor), FRONT);
    let info = &g.view(actor).characteristics[&front.id];
    assert_eq!(info.stats, Some((0, 3)));
    assert_eq!(info.colors, [Color::Blue].into());
    assert_eq!(info.subtypes, ["Moonfolk".into(), "Wizard".into()].into());
    assert_eq!(info.supertypes, ["Legendary".into()].into());
    assert!(info.abilities.contains("Flying"));
    divination(&mut g, actor);
    let after_two_front = public(&g.view(actor), FRONT, Battlefield);
    assert_eq!(after_two_front, 1);
    assert_eq!(g.view(actor).state.hand_sizes[actor.index()], 2);
    assert!(g.view(actor).stack.is_empty());

    step_to(&mut g, 1, Step::DeclareAttackers);
    g.act(Action::DeclareAttackers {
        attackers: vec![front.id],
    });
    assert_eq!(g.view(actor).stack.len(), 1);
    assert_eq!(public(&g.view(actor), CLUE, Battlefield), 0);
    g.pair();
    let view = g.view(actor);
    let clue = permanent(&view, CLUE);
    let clues = public(&view, CLUE, Battlefield);
    assert_eq!(clues, 1);
    assert!(clue.token && !clue.tapped);
    assert_eq!((clue.owner, clue.controller), (actor, actor));
    let info = &view.characteristics[&clue.id];
    assert_eq!(info.types, [CardType::Artifact].into());
    assert_eq!(info.subtypes, ["Clue".into()].into());
    assert!(info.colors.is_empty());
    assert_eq!(view.mana_values[&clue.id], 0);
    step_to(&mut g, 1, Step::DeclareBlockers);
    let Some(Prompt::Turn(TurnPrompt::Blockers(blocks))) = g.0.observe(opponent).unwrap().prompt
    else {
        panic!("expected blocker declaration");
    };
    assert!(blocks.legal_pairs.is_empty());
    step_to(&mut g, 1, Step::PostcombatMain);

    let query = Query::SacrificeActivation(clue.id);
    let Prompt::SacrificeActivation(activation) =
        g.0.query_for_payment(g.0.revision, actor, query, true)
            .unwrap()
    else {
        panic!("expected Clue payment");
    };
    assert_eq!(activation.candidates, [clue.id]);
    assert_eq!(activation.cost.generic, 2);
    assert_eq!(activation.cost.required, [0; 6]);
    assert_eq!(activation.available, [0; 6]);
    let uses = vec![use_mana(6, Mana::Blue), use_mana(7, Mana::Blue)];
    let click = Action::ActivateSacrifice {
        source: clue.id,
        sacrifice: clue.id,
        payment: TWO_BLUE,
    };
    g.reject(actor, g.0.revision, staged(click.clone(), vec![uses[0]]));
    g.reject(
        actor,
        g.0.revision,
        staged(
            Action::ActivateSacrifice {
                source: clue.id,
                sacrifice: front.id,
                payment: TWO_BLUE,
            },
            uses.clone(),
        ),
    );
    g.act(staged(click, uses));
    assert_eq!(public(&g.view(actor), CLUE, Battlefield), 0);
    assert_eq!(public(&g.view(actor), CLUE, Graveyard), 0);
    assert_eq!(g.view(actor).state.hand_sizes[actor.index()], 2);
    g.pair();
    assert_eq!(g.view(actor).stack.len(), 1);
    assert_eq!(g.view(actor).state.hand_sizes[actor.index()], 3);
    assert_eq!(permanent(&g.view(actor), FRONT).id, front.id);
    g.pair();
    assert_back(&g, actor, front.id, actor);
    let view = g.view(actor);
    seal(
        &g,
        Some(json!({
            "after_two_front": after_two_front,
            "after_attack_clues": clues,
            "after_payment_clues": public(&view, CLUE, Battlefield),
            "after_draw_hand": view.state.hand_sizes[actor.index()],
            "after_draw_front": public(&view, FRONT, Battlefield),
            "after_draw_loyalty": count_loyalty(&view)
        })),
    );
}

fn plus_two(defs: &Definitions, actor: Player, remove_source: bool) {
    let opponent = actor.opponent();
    let mut extras = vec![
        object(VANGUARD, opponent, Battlefield),
        object(CENTAUR, opponent, Battlefield),
    ];
    if remove_source {
        extras.extend([
            object("Red Elemental Blast", opponent, Hand),
            object("Mountain", opponent, Battlefield),
        ]);
    }
    let label = if remove_source {
        "plus_two_source_removed"
    } else {
        "plus_two"
    };
    let mut g = fixture(defs, label, actor, extras);
    let walker = transform(&mut g, actor);
    let activate = loyalty(walker, 0, None);
    g.act(activate.clone());
    let after_payment = count_loyalty(&g.view(actor));
    assert_eq!(after_payment, 4);
    assert!(g.view(actor).attack_debuffs.is_empty());
    if remove_source {
        g.pass();
        g.act(staged(
            Action::CastMode {
                spell: Id(10),
                mode: 1,
                target: Target::Object(walker),
                payment: RED,
            },
            vec![use_mana(11, Mana::Red)],
        ));
        g.pair();
        assert_eq!(public(&g.view(actor), FRONT, Graveyard), 1);
        assert!(!g.view(actor).transformed_fronts.contains_key(&walker));
    }
    g.pair();
    assert_eq!(g.view(actor).attack_debuffs.len(), 1);
    g.reject(actor, g.0.revision, activate);
    step_to(&mut g, 4, Step::DeclareAttackers);
    let view = g.view(opponent);
    let attackers = [VANGUARD, CENTAUR].map(|card| permanent(&view, card).id);
    let destination = if remove_source {
        Target::Player(actor)
    } else {
        Target::Object(walker)
    };
    g.act(Action::DeclareAttacks {
        attacks: vec![
            Attack {
                attacker: attackers[0],
                destination,
            },
            Attack {
                attacker: attackers[1],
                destination: Target::Player(actor),
            },
        ],
    });
    let Some(Prompt::Triggers(order)) = g.0.observe_for_payment(actor, true).unwrap().prompt else {
        panic!("one delayed trigger per qualifying attacker");
    };
    assert_eq!(order.abilities.len(), 2);
    let order: Vec<_> = order.abilities.iter().map(|a| a.object).collect();
    g.reject(
        actor,
        g.0.revision,
        Action::OrderTriggers {
            abilities: vec![order[0], order[0]],
        },
    );
    g.act(Action::OrderTriggers { abilities: order });
    assert_eq!(g.view(actor).stack.len(), 2);
    g.pair();
    g.pair();
    let view = g.view(actor);
    let powers = attackers.map(|id| view.characteristics[&id].stats.unwrap().0);
    assert_eq!(powers, [1, 2]);
    step_to(&mut g, 4, Step::EndCombat);
    let view = g.view(actor);
    let life = view.state.life[actor.index()];
    let after_damage_loyalty = (!remove_source).then(|| count_loyalty(&view));
    if remove_source {
        assert_eq!(life, 17);
    } else {
        assert_eq!(life, 18);
        assert_eq!(after_damage_loyalty, Some(3));
    }
    step_to(&mut g, 5, Step::Upkeep);
    let view = g.view(actor);
    assert!(view.attack_debuffs.is_empty());
    assert_eq!(
        attackers.map(|id| view.characteristics[&id].stats.unwrap().0),
        [2, 3]
    );
    seal(
        &g,
        (!remove_source).then(|| {
            json!({
                "after_payment_loyalty": after_payment,
                "after_triggers_power": powers,
                "after_combat_life": life,
                "after_combat_loyalty": after_damage_loyalty
            })
        }),
    );
}

fn minus_three(defs: &Definitions, actor: Player, green: bool, remove_target: bool, bot: bool) {
    let opponent = actor.opponent();
    let recover = if green { GREEN } else { BOLT };
    let name = match (green, remove_target, bot) {
        (_, true, _) => "minus_three_target_removed",
        (_, _, true) => "minus_three_bot",
        (true, _, _) => "minus_three_green",
        _ => "minus_three_other",
    };
    let mut extras = vec![
        object(recover, actor, Graveyard),
        object("Ponder", opponent, Graveyard),
        object("Grizzly Bears", actor, Graveyard),
    ];
    if green && !bot {
        extras.push(object(BOLT, actor, Hand));
    }
    if remove_target {
        extras.push(object("Tormod's Crypt", opponent, Battlefield));
    }
    let mut g = fixture(defs, name, actor, extras);
    let walker = transform(&mut g, actor);
    let valid = loyalty(walker, 1, Some(Id(8)));
    assert!(!priority(&g, actor).loyalty_actions.contains(&valid));
    g.reject(actor, g.0.revision, valid.clone());
    plus(&mut g, actor, walker);
    assert!(!priority(&g, actor).loyalty_actions.contains(&valid));
    step_to(&mut g, 5, Step::PrecombatMain);
    assert!(priority(&g, actor).loyalty_actions.contains(&valid));
    for target in [None, Some(Id(9)), Some(Id(10))] {
        let action = loyalty(walker, 1, target);
        assert!(!priority(&g, actor).loyalty_actions.contains(&action));
        g.reject(actor, g.0.revision, action);
    }
    if bot {
        g.act(Action::PlayLand {
            land: in_hand(&g.view(actor), "Forest"),
        });
        g.bot(&valid);
    } else {
        g.act(valid);
    }
    assert_eq!(count_loyalty(&g.view(actor)), 1);
    if remove_target {
        g.pass();
        g.act(Action::ActivateArtifact {
            source: Id(12),
            target: actor,
        });
        g.pair();
        g.pair();
        let view = g.view(actor);
        assert_eq!(public(&view, recover, Exile), 1);
        assert!(view.resolving.is_none());
        assert_eq!(view.mana[actor.index()], [0; 6]);
        seal(&g, None);
        return;
    }
    g.pair();
    let mut changed_color = None;
    if green {
        assert_eq!(
            g.0.observe(actor).unwrap().prompt,
            Some(Prompt::Resolution(ResolutionPrompt::ChooseManaColor {
                actor
            }))
        );
        assert!(g.0.observe(opponent).unwrap().prompt.is_none());
        assert_eq!(g.view(actor).stack.len(), 1);
        g.reject(actor, g.0.revision, Action::Pass);
        let color = if bot { Color::Blue } else { Color::Red };
        let choice = Action::Resolve {
            choice: ResolutionChoice::ChooseManaColor { color },
        };
        g.reject(opponent, g.0.revision, choice.clone());
        g.reject(actor, g.0.revision - 1, choice.clone());
        if bot {
            g.bot(&choice);
        } else {
            g.act(choice);
            changed_color = Some(Color::White);
        }
        let mut mana = [0; 6];
        mana[Mana::from(color).index()] = 1;
        assert_eq!(g.view(actor).mana[actor.index()], mana);
    } else {
        assert_eq!(g.view(actor).mana[actor.index()], [0; 6]);
        assert!(g.view(actor).resolving.is_none());
    }
    let view = g.view(actor);
    let returned = in_hand(&view, recover);
    assert_ne!(returned, Id(8));
    assert_no_private_id(&g.view(opponent), returned);
    if green && !bot {
        g.act(Action::Cast {
            spell: in_hand(&view, BOLT),
            target: Target::Player(opponent),
            payment: RED,
        });
        g.pair();
    }
    let view = g.view(actor);
    assert_eq!(
        view.state.life[opponent.index()],
        if green && !bot { 17 } else { 20 }
    );
    let recording = seal(
        &g,
        (!bot).then(|| {
            json!({
                "after_payment_loyalty": count_loyalty(&view),
                "after_resolution_returned": in_hand(&view, recover) == returned,
                "after_resolution_opponent_life": view.state.life[opponent.index()]
            })
        }),
    );
    if let Some(color) = changed_color {
        let mut tampered = recording;
        let choice = tampered
            .case
            .decisions
            .iter_mut()
            .find_map(|d| match &mut d.action {
                Action::Resolve {
                    choice: ResolutionChoice::ChooseManaColor { color },
                } => Some(color),
                _ => None,
            })
            .unwrap();
        *choice = color;
        assert!(rules::verify(&tampered, defs).is_err());
    }
}

fn minus_seven(defs: &Definitions, actor: Player) {
    let mut g = fixture(defs, "minus_seven", actor, vec![]);
    let walker = transform(&mut g, actor);
    let ultimate = loyalty(walker, 2, None);
    plus(&mut g, actor, walker);
    for turn in [5, 7] {
        step_to(&mut g, turn, Step::PrecombatMain);
        assert!(!priority(&g, actor).loyalty_actions.contains(&ultimate));
        plus(&mut g, actor, walker);
    }
    step_to(&mut g, 9, Step::PrecombatMain);
    let before = g.view(actor);
    assert_eq!(count_loyalty(&before), 8);
    assert!(priority(&g, actor).loyalty_actions.contains(&ultimate));
    g.act(ultimate);
    assert_eq!(count_loyalty(&g.view(actor)), 1);
    assert!(g.view(actor).emblems.is_empty());
    g.pair();
    let view = g.view(actor);
    let [emblem] = view.emblems.as_slice() else {
        panic!("expected one emblem");
    };
    assert_eq!(emblem.player, actor);
    assert_eq!(emblem.ability, EmblemAbility::NoMaximumHandSize);
    assert!(!view.characteristics.contains_key(&emblem.object));
    let before_library = before.state.library_sizes[actor.index()];
    let after_library = view.state.library_sizes[actor.index()];
    let drawn = view.state.hand_sizes[actor.index()] - before.state.hand_sizes[actor.index()];
    assert_eq!((before_library, after_library, drawn), (11, 5, 6));
    step_to(&mut g, 10, Step::Upkeep);
    let after = g.view(actor);
    let kept = after.state.hand_sizes[actor.index()];
    assert_eq!(kept, 12);
    assert_eq!(after.emblems, view.emblems);
    seal(
        &g,
        Some(json!({
            "before_library": before_library, "after_library": after_library,
            "drawn": drawn, "hand_after_cleanup": kept,
            "emblem": !after.emblems.is_empty(), "loyalty": count_loyalty(&after)
        })),
    );
}

#[test]
fn tamiyo_authored_windows_replay_both_seats() {
    let defs = definitions();
    let windows: Vec<String> =
        serde_json::from_str(include_str!("../../../../fixtures/tamiyo/windows.json")).unwrap();
    for actor in SEATS {
        for window in &windows {
            match window.as_str() {
                "attack_and_third_draw" => attack_and_third_draw(&defs, actor),
                "plus_two" => plus_two(&defs, actor, false),
                "minus_three_green" => minus_three(&defs, actor, true, false, false),
                "minus_three_other" => minus_three(&defs, actor, false, false, false),
                "minus_seven" => minus_seven(&defs, actor),
                _ => panic!("unknown Tamiyo window: {window}"),
            }
        }
        plus_two(&defs, actor, true);
        minus_three(&defs, actor, true, true, false);
        minus_three(&defs, actor, true, false, true);
    }
}

fn setup_fixture<'a>(
    defs: &'a Definitions,
    label: &str,
    actor: Player,
    mut objects: Vec<SetupObject>,
) -> Fixture<'a> {
    objects.extend((0..6).map(|_| object("Island", actor, Battlefield)));
    objects.extend((0..7).map(|_| object("Forest", actor, Library)));
    objects.extend((0..3).map(|_| object("Plains", actor.opponent(), Library)));
    Fixture::with_source(
        defs,
        actor,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Tamiyo windows v1".into(),
            file: file!().into(),
            method: format!("{label}-{actor:?}"),
            license: "project".into(),
        },
    )
}

fn cast_brainstorm(g: &mut Fixture<'_>, actor: Player, blue_land: Id) {
    let spell = in_hand(&g.view(actor), "Brainstorm");
    g.act(staged(
        Action::CastSpell {
            spell,
            payment: BLUE,
        },
        vec![use_mana(blue_land.0, Mana::Blue)],
    ));
    g.pair();
    assert_eq!(g.view(actor).stack.len(), 1);
    let Some(Prompt::Resolution(ResolutionPrompt::HandToTop {
        candidates, count, ..
    })) = g.0.observe(actor).unwrap().prompt
    else {
        panic!("Brainstorm must finish before any draw trigger stacks")
    };
    assert_eq!(count, 2);
    assert!(g.0.observe(actor.opponent()).unwrap().prompt.is_none());
    g.act(Action::Resolve {
        choice: ResolutionChoice::Order {
            cards: candidates[..count].to_vec(),
        },
    });
}

#[test]
fn tamiyo_front_cast_source_identity_and_draw_replacement_replay() {
    let defs = definitions();
    for actor in SEATS {
        let opponent = actor.opponent();
        for replaced in [false, true] {
            let mut objects = vec![
                object(FRONT, actor, Hand),
                object("Brainstorm", actor, Hand),
            ];
            if replaced {
                objects.extend([
                    object("Spirit of the Labyrinth", opponent, Battlefield),
                    object("Plains", actor, Hand),
                    object("Plains", actor, Hand),
                ]);
            }
            let label = if replaced {
                "prohibited_draws"
            } else {
                "ordinary_front_cast"
            };
            let first_land = objects.len() as u64 + 1;
            let mut g = setup_fixture(&defs, label, actor, objects);
            let prompt = priority(&g, actor);
            assert!(prompt.creature_spells.contains(&Id(1)));
            assert!(prompt.untargeted_spells.iter().all(|id| *id != Id(1)));
            g.act(staged(
                Action::CastCreature {
                    spell: Id(1),
                    payment: BLUE,
                },
                vec![use_mana(first_land, Mana::Blue)],
            ));
            let spell = g.top(actor);
            assert_ne!(spell, Id(1));
            assert_eq!(g.view(actor).mana_values[&spell], 1);
            g.pair();
            let front = permanent(&g.view(actor), FRONT).id;
            assert_ne!(front, spell);
            g.reject(actor, g.0.revision, loyalty(front, 0, None));
            cast_brainstorm(&mut g, actor, Id(first_land + 1));
            if replaced {
                assert!(g.view(actor).stack.is_empty());
                assert_eq!(permanent(&g.view(actor), FRONT).id, front);
                assert_eq!(g.view(actor).state.library_sizes[actor.index()], 8);
            } else {
                assert_eq!(g.view(actor).stack.len(), 1);
                assert!(
                    matches!(g.view(actor).stack[0].kind, SpellKind::TriggeredAbility { source, .. } if source == front)
                );
                g.pair();
                let walker = assert_back(&g, actor, front, actor);
                assert!(
                    priority(&g, actor)
                        .loyalty_actions
                        .contains(&loyalty(walker, 0, None))
                );
            }
            seal(&g, None);
        }

        for removed in [false, true] {
            let label = if removed {
                "transform_source_removed"
            } else {
                "transform_owner_return"
            };
            let mut g = setup_fixture(
                &defs,
                label,
                actor,
                vec![
                    object(FRONT, opponent, Battlefield),
                    object("Invoke the Winds", actor, Hand),
                    object("Brainstorm", actor, Hand),
                    object("Swords to Plowshares", opponent, Hand),
                    object("Plains", opponent, Battlefield),
                ],
            );
            g.act(staged(
                Action::Cast {
                    spell: Id(2),
                    target: Target::Object(Id(1)),
                    payment: [0, 5, 0, 0, 0, 0],
                },
                (6..11).map(|id| use_mana(id, Mana::Blue)).collect(),
            ));
            g.pair();
            let front = permanent(&g.view(actor), FRONT);
            assert_eq!(
                (front.id, front.owner, front.controller),
                (Id(1), opponent, actor)
            );
            cast_brainstorm(&mut g, actor, Id(11));
            assert_eq!(g.view(actor).stack.last().unwrap().controller, actor);
            if removed {
                g.pass();
                g.act(staged(
                    Action::Cast {
                        spell: Id(4),
                        target: Target::Object(front.id),
                        payment: WHITE,
                    },
                    vec![use_mana(5, Mana::White)],
                ));
                g.pair();
            }
            g.pair();
            let view = g.view(actor);
            if removed {
                assert_eq!(public(&view, FRONT, Exile), 1);
                assert_eq!(public(&view, BACK, Battlefield), 0);
            } else {
                let walker = assert_back(&g, actor, front.id, opponent);
                assert!(priority(&g, actor).loyalty_actions.is_empty());
                g.reject(actor, g.0.revision, loyalty(walker, 0, None));
            }
            seal(&g, None);
        }
    }
}

#[test]
fn tamiyo_generated_and_back_face_definitions_cannot_enter_decks() {
    let defs = definitions();
    for name in [BACK, CLUE] {
        let deck = mtg_cards::Deck::parse(&format!("59 Island\n1 {name}")).unwrap();
        let config: Config = serde_json::from_str(include_str!(
            "../../../../fixtures/matches/forest-creatures.json"
        ))
        .unwrap();
        let mut setup = config.setup;
        setup.decks[0] = deck;
        assert!(Match::development(setup, &defs).is_err());
        assert!(
            Game::with_turns(
                &defs,
                &Setup {
                    active: Player::One,
                    life: [20; 2],
                    objects: vec![object(name, Player::One, Hand)],
                }
            )
            .is_err()
        );
    }
    let deck = mtg_cards::Deck::parse(&format!("59 Island\n1 {FRONT}")).unwrap();
    assert!(deck.validate_for_play(&Catalog::default()).is_err());
}
