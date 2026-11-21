//! Both-seat ordinary decisions and projections for the frozen Vehicle.
use super::*;
use serde_json::{Value, json};

const HEARSE: &str = "Unlicensed Hearse";
const PILOT: &str = "Pashalik Mons";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const WINDOWS: &str = "fixtures/unlicensed-hearse/windows.json";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    targets: Vec<String>,
    response: Option<String>,
    #[serde(default)]
    empty_graveyards: bool,
    #[serde(default)]
    crew: bool,
    #[serde(default)]
    cleanup: bool,
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    actor: Player,
    mut cards: Vec<SetupObject>,
) -> Fixture<'a> {
    let other = actor.opponent();
    cards.extend([
        object("Counterspell", actor, Hand),
        object("Forest", other, Hand),
    ]);
    for _ in 0..3 {
        cards.extend([
            object("Mountain", actor, Library),
            object("Forest", other, Library),
        ]);
    }
    Fixture::with_source(
        defs,
        actor,
        [20; 2],
        cards,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Unlicensed Hearse windows v1".into(),
            file: WINDOWS.into(),
            method: format!("{name}-{actor:?}"),
            license: "project".into(),
        },
    )
}

fn find(view: &View, name: &str, owner: Player, zone: Zone) -> Id {
    view.state
        .public_objects
        .iter()
        .chain(&view.state.own_hand)
        .find(|o| o.zone == zone && o.owner == owner && o.card == name)
        .unwrap_or_else(|| panic!("{name} owned by {owner:?} missing from {zone:?}"))
        .id
}

fn step(g: &mut Fixture<'_>, turn: u32, step: Step) {
    for _ in 0..100 {
        let actor = g.game().decision_actor().unwrap();
        let frame = g.0.observe(actor).unwrap();
        let at = frame.game.as_ref().unwrap().turn.as_ref().unwrap();
        if (at.number, at.step) == (turn, step) && matches!(frame.prompt, Some(Prompt::Priority(_)))
        {
            return;
        }
        match frame.prompt {
            Some(Prompt::Priority(_)) => g.pass(),
            Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                g.act(Action::DeclareAttackers { attackers: vec![] })
            }
            prompt => panic!("unexpected prompt on way to {turn} {step:?}: {prompt:?}"),
        }
    }
    panic!("did not reach {turn} {step:?}");
}

fn target_prompt(g: &Fixture<'_>, actor: Player, source: Id) -> SameGraveyardTargets {
    let query = Query::ArtifactActivation(source);
    assert!(
        g.0.query(g.0.revision, actor.opponent(), query.clone())
            .is_err()
    );
    let Prompt::ArtifactActivation(prompt) = g.0.query(g.0.revision, actor, query).unwrap() else {
        panic!("expected a graveyard choice");
    };
    assert!(prompt.targets.is_empty());
    assert_eq!(prompt.graveyard_targets, None);
    let groups = prompt.same_graveyard.unwrap();
    assert_eq!(groups.maximum, 2);
    groups
}

fn crew_prompt(g: &Fixture<'_>, actor: Player, source: Id) -> CrewPrompt {
    let query = Query::Crew(source);
    assert!(
        g.0.query(g.0.revision, actor.opponent(), query.clone())
            .is_err()
    );
    let Prompt::Crew(prompt) = g.0.query(g.0.revision, actor, query).unwrap() else {
        panic!("expected a Crew choice");
    };
    assert_eq!(prompt.required_power, 2);
    prompt
}

fn exile(source: Id, cards: Vec<Id>) -> Action {
    Action::ActivateArtifactExileCards { source, cards }
}

fn crew(source: Id, creatures: Vec<Id>) -> Action {
    Action::Crew { source, creatures }
}

fn funds(view: &View, name: &str, mana: Mana) -> Vec<ManaUse> {
    view.state
        .public_objects
        .iter()
        .filter(|o| o.card == name && o.zone == Battlefield && o.controller == view.state.actor)
        .map(|o| use_mana(o.id.0, mana))
        .collect()
}

fn cast_from_hand(
    g: &mut Fixture<'_>,
    actor: Player,
    name: &str,
    payment: [u16; 6],
    land: &str,
    mana: Mana,
) {
    let view = g.view(actor);
    let spell = find(&view, name, actor, Hand);
    let Prompt::SpellCast(prompt) =
        g.0.query_for_payment(g.0.revision, actor, Query::SpellCast(spell), true)
            .unwrap()
    else {
        panic!("expected an untargeted cast");
    };
    assert_eq!(prompt.cost.generic, 2);
    g.act(staged(
        Action::CastSpell { spell, payment },
        funds(&view, land, mana),
    ));
    assert_eq!(g.view(actor).mana_values[&g.top(actor)], 2);
    g.pair();
}

fn projection(view: &View, actor: Player, source: Id) -> Value {
    let cards_in = |zone| {
        SEATS.map(|seat| {
            let owner = if seat == Player::One {
                actor
            } else {
                actor.opponent()
            };
            let mut names: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == zone && o.owner == owner)
                .map(|o| o.card.as_str())
                .collect();
            names.sort_unstable();
            names
        })
    };
    let current = view.state.public_objects.iter().find(|o| o.id == source);
    let vehicle = current.map(|o| {
        let c = &view.characteristics[&source];
        json!({
            "tapped": o.tapped,
            "artifact": c.types.contains(&CardType::Artifact),
            "vehicle": c.subtypes.contains("Vehicle"),
            "creature": c.types.contains(&CardType::Creature),
            "stats": c.stats,
        })
    });
    let pilot = view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == PILOT && o.zone == Battlefield)
        .unwrap();
    json!({
        "hearse": vehicle,
        "pilot_tapped": pilot.tapped,
        "stack_size": view.stack.len(),
        "graveyard": cards_in(Graveyard),
        "exile": cards_in(Exile),
    })
}

fn record(g: &Fixture<'_>, name: &str, projection: Option<&Value>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&recording.case.decisions[*index], decision);
    }
    for checkpoint in &recording.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.creatures, two.creatures);
        for (private, opponent) in [(one, two), (two, one)] {
            assert!(
                private
                    .state
                    .own_hand
                    .iter()
                    .all(|card| !opponent.characteristics.contains_key(&card.id))
            );
        }
    }
    let bytes = serde_json::to_vec(&recording).unwrap();
    let read = serde_json::from_slice(&bytes).unwrap();
    rules::verify(&read, defs).unwrap();
    assert_eq!(rules::execute(&recording.case, defs).unwrap(), read);
    for (env, contents) in [
        ("UNLICENSED_HEARSE_RECORDINGS", Some(bytes)),
        (
            "UNLICENSED_HEARSE_PROJECTIONS",
            projection.map(|p| serde_json::to_vec_pretty(p).unwrap()),
        ),
    ] {
        if let (Some(dir), Some(contents)) = (std::env::var_os(env), contents) {
            std::fs::write(
                std::path::PathBuf::from(dir).join(format!("{name}.json")),
                contents,
            )
            .unwrap();
        }
    }
}

#[test]
fn unlicensed_hearse_paired_native_windows() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/unlicensed-hearse/windows.json"
    ))
    .unwrap();
    for actor in SEATS {
        let other = actor.opponent();
        for window in &windows {
            let mut cards = vec![
                object(HEARSE, actor, Battlefield),
                object(PILOT, actor, Battlefield),
            ];
            if !window.empty_graveyards {
                cards.extend([
                    object("Ornithopter", other, Graveyard),
                    object("Ponder", other, Graveyard),
                    object("Preordain", actor, Graveyard),
                ]);
            }
            match window.response.as_deref() {
                Some("vacuum") => cards.push(object("Ghost Vacuum", other, Battlefield)),
                Some("crypt") => cards.push(object("Tormod's Crypt", other, Battlefield)),
                Some("destroy") => cards.extend([
                    object("Disenchant", other, Hand),
                    object("Plains", other, Battlefield),
                    object("Plains", other, Battlefield),
                ]),
                None => {}
                response => panic!("unknown response {response:?}"),
            }
            let mut g = fixture(&defs, &window.name, actor, cards);
            step(&mut g, 1, Step::PrecombatMain);
            let initial = g.view(actor);
            let source = find(&initial, HEARSE, actor, Battlefield);
            let pilot = find(&initial, PILOT, actor, Battlefield);
            assert_eq!(initial.characteristics[&source].stats, None);
            assert_eq!(initial.mana_values[&source], 2);
            let announced: Vec<_> = window
                .targets
                .iter()
                .map(|name| {
                    find(
                        &initial,
                        name,
                        if name == "Preordain" { actor } else { other },
                        Graveyard,
                    )
                })
                .collect();
            let prompt = target_prompt(&g, actor, source);
            assert!(prompt.accepts(&announced));
            let Some(Prompt::Priority(priority)) = g.0.observe(actor).unwrap().prompt else {
                panic!("expected priority");
            };
            assert_eq!(
                priority.graveyard_exile_sources,
                [GraveyardExileSource {
                    source,
                    has_targets: !window.empty_graveyards
                }]
            );
            g.act(exile(source, announced.clone()));
            let on_stack = g.view(actor);
            let SpellKind::LinkedGraveyardExile { link, cards, .. } = &on_stack.stack[0].kind
            else {
                panic!("expected the exile ability");
            };
            assert_eq!(cards, &announced);
            assert_eq!(link.source, source);
            let exile_announcement =
                json!({"targets": window.targets, "state": projection(&on_stack, actor, source)});
            if let Some(response) = window.response.as_deref() {
                g.pass();
                let reply = g.view(other);
                let action = match response {
                    "vacuum" => Action::ActivateArtifactExile {
                        source: find(&reply, "Ghost Vacuum", other, Battlefield),
                        card: announced[0],
                    },
                    "crypt" => Action::ActivateArtifact {
                        source: find(&reply, "Tormod's Crypt", other, Battlefield),
                        target: other,
                    },
                    "destroy" => staged(
                        cast(
                            find(&reply, "Disenchant", other, Hand).0,
                            Target::Object(source),
                            [2, 0, 0, 0, 0, 0],
                        ),
                        funds(&reply, "Plains", Mana::White),
                    ),
                    _ => unreachable!(),
                };
                g.act(action);
                g.pair();
            }
            g.pair();
            let after_exile = g.view(actor);
            for (&old, name) in announced.iter().zip(&window.targets) {
                assert!(!after_exile.state.public_objects.iter().any(|o| o.id == old));
                let exiled = after_exile
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.zone == Exile && o.card == *name)
                    .unwrap();
                assert_ne!(exiled.id, old);
                let linked = window.response.as_deref() != Some("crypt")
                    && !(window.response.as_deref() == Some("vacuum") && name == "Ornithopter");
                assert_eq!(exiled.exiled_with == Some(*link), linked);
            }
            let crew_announcement = if window.crew {
                let prompt = crew_prompt(&g, actor, source);
                assert_eq!(
                    prompt.candidates,
                    [CrewCandidate {
                        creature: pilot,
                        power: 2
                    }]
                );
                g.act(crew(source, vec![pilot]));
                let view = g.view(actor);
                assert!(matches!(&view.stack[0].kind,
                    SpellKind::Ability { source: id, instructions, .. }
                        if *id == source && instructions.as_slice() == [Instruction::Crew]
                ));
                let result = projection(&view, actor, source);
                g.pair();
                Some(result)
            } else {
                None
            };
            let final_state = projection(&g.view(actor), actor, source);
            let cleanup = if window.cleanup {
                step(&mut g, 2, Step::Upkeep);
                assert_eq!(g.view(actor).characteristics[&source].stats, None);
                Some(projection(&g.view(actor), actor, source))
            } else {
                None
            };
            record(
                &g,
                &format!("{}-{actor:?}", window.name),
                Some(&json!({
                    "exile_announcement": exile_announcement,
                    "after_exile": projection(&after_exile, actor, source),
                    "crew_announcement": crew_announcement,
                    "final": final_state,
                    "after_cleanup": cleanup,
                })),
            );
        }
    }
}

#[test]
fn unlicensed_hearse_rejects_bad_announcements_and_uses_staged_bots() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let name = "ordinary-bot-and-atomic-choices";
        let mut g = fixture(
            &defs,
            name,
            actor,
            vec![
                object(HEARSE, actor, Hand),
                object(PILOT, actor, Battlefield),
                object(PILOT, other, Battlefield),
                object("Ornithopter", other, Graveyard),
                object("Ornithopter", actor, Graveyard),
                object("Ponder", other, Graveyard),
                object("Preordain", other, Graveyard),
                object("Ponder", other, Hand),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
            ],
        );
        step(&mut g, 1, Step::PrecombatMain);
        let view = g.view(actor);
        let spell = find(&view, HEARSE, actor, Hand);
        let cast = Action::CastSpell {
            spell,
            payment: [0, 2, 0, 0, 0, 0],
        };
        g.bot(&staged(cast, funds(&view, "Island", Mana::Blue)));
        g.pair();
        let view = g.view(actor);
        let source = find(&view, HEARSE, actor, Battlefield);
        let ally = find(&view, PILOT, actor, Battlefield);
        let enemy = find(&view, PILOT, other, Battlefield);
        let ornithopter = find(&view, "Ornithopter", other, Graveyard);
        let mine = find(&view, "Ornithopter", actor, Graveyard);
        let ponder = find(&view, "Ponder", other, Graveyard);
        let preordain = find(&view, "Preordain", other, Graveyard);
        let hidden = find(&g.view(other), "Ponder", other, Hand);
        let rev = g.0.revision;
        for cards in [
            vec![ornithopter, mine],
            vec![ponder, ponder],
            vec![ornithopter, ponder, preordain],
            vec![hidden],
            vec![Id(u64::MAX)],
        ] {
            assert!(!target_prompt(&g, actor, source).accepts(&cards));
            g.reject(actor, rev, exile(source, cards));
        }
        g.reject(actor, rev - 1, exile(source, vec![]));
        g.reject(other, rev, exile(source, vec![]));
        for candidates in [
            vec![],
            vec![ally, ally],
            vec![enemy],
            vec![source],
            vec![hidden],
        ] {
            g.reject(actor, rev, crew(source, candidates));
        }
        assert!(target_prompt(&g, actor, source).accepts(&[]));
        g.bot(&exile(source, vec![ornithopter, ponder]));
        g.pair();
        step(&mut g, 3, Step::PrecombatMain);
        g.bot(&crew(source, vec![ally]));
        g.pair();
        assert_eq!(g.view(actor).characteristics[&source].stats, Some((2, 2)));
        while g.view(actor).turn.as_ref().unwrap().step != Step::DeclareAttackers {
            g.pass();
        }
        let Some(Prompt::Turn(TurnPrompt::Attackers(prompt))) = g.0.observe(actor).unwrap().prompt
        else {
            panic!("expected attacker declaration");
        };
        assert!(prompt.candidates.contains(&source));
        g.act(Action::DeclareAttacks {
            attacks: vec![Attack {
                attacker: source,
                destination: Target::Player(other),
            }],
        });
        record(&g, &format!("{name}-{actor:?}"), None);
    }
}

#[test]
fn unlicensed_hearse_recast_has_a_fresh_link_and_crew_obeys_summoning_sickness() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let name = "recast-and-summoning-sickness";
        let mut g = fixture(
            &defs,
            name,
            actor,
            vec![
                object(HEARSE, actor, Battlefield),
                object(PILOT, actor, Battlefield),
                object("Boomerang Basics", other, Hand),
                object("Ornithopter", other, Graveyard),
                object("Ponder", other, Graveyard),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
                object("Island", other, Battlefield),
            ],
        );
        step(&mut g, 1, Step::PrecombatMain);
        let view = g.view(actor);
        let old = find(&view, HEARSE, actor, Battlefield);
        let old_card = find(&view, "Ornithopter", other, Graveyard);
        g.act(exile(old, vec![old_card]));
        g.pair();
        step(&mut g, 2, Step::PrecombatMain);
        let view = g.view(other);
        let bounce = find(&view, "Boomerang Basics", other, Hand);
        g.act(staged(
            cast(bounce.0, Target::Object(old), [0, 1, 0, 0, 0, 0]),
            funds(&view, "Island", Mana::Blue),
        ));
        g.pair();
        step(&mut g, 3, Step::PrecombatMain);
        cast_from_hand(
            &mut g,
            actor,
            HEARSE,
            [0, 2, 0, 0, 0, 0],
            "Island",
            Mana::Blue,
        );
        let view = g.view(actor);
        let source = find(&view, HEARSE, actor, Battlefield);
        let pilot = find(&view, PILOT, actor, Battlefield);
        let gone = find(&view, "Ornithopter", other, Exile);
        let target = find(&view, "Ponder", other, Graveyard);
        assert_ne!(old, source);
        assert_eq!(
            view.state
                .public_objects
                .iter()
                .find(|o| o.id == gone)
                .unwrap()
                .exiled_with
                .unwrap()
                .source,
            old
        );
        assert!(target_prompt(&g, actor, source).accepts(&[target]));
        g.act(exile(source, vec![target]));
        g.pair();
        g.act(crew(source, vec![pilot]));
        g.pair();
        assert_eq!(g.view(actor).characteristics[&source].stats, Some((1, 1)));
        step(&mut g, 4, Step::Upkeep);
        assert_eq!(g.view(actor).characteristics[&source].stats, None);
        record(&g, &format!("{name}-{actor:?}"), None);
    }
}

#[test]
fn unlicensed_hearse_stifle_counters_either_ability_after_its_cost() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let name = "stifle-after-the-cost";
        let mut g = fixture(
            &defs,
            name,
            actor,
            vec![
                object(HEARSE, actor, Battlefield),
                object(PILOT, actor, Battlefield),
                object("Ponder", other, Graveyard),
                object("Stifle", other, Hand),
                object("Stifle", other, Hand),
                object("Island", other, Battlefield),
                object("Island", other, Battlefield),
            ],
        );
        step(&mut g, 1, Step::PrecombatMain);
        let view = g.view(actor);
        let source = find(&view, HEARSE, actor, Battlefield);
        let pilot = find(&view, PILOT, actor, Battlefield);
        let card = find(&view, "Ponder", other, Graveyard);
        let mana = funds(&g.view(other), "Island", Mana::Blue);
        for (action, use_mana) in [exile(source, vec![card]), crew(source, vec![pilot])]
            .into_iter()
            .zip(mana)
        {
            g.act(action);
            let id = g.top(actor);
            g.pass();
            let stifle = find(&g.view(other), "Stifle", other, Hand);
            assert!(
                g.query_cast(other, stifle)
                    .targets
                    .contains(&Target::Object(id))
            );
            g.act(staged(
                cast(stifle.0, Target::Object(id), [0, 1, 0, 0, 0, 0]),
                vec![use_mana],
            ));
            g.pair();
            assert!(g.view(actor).stack.is_empty());
        }
        let view = g.view(actor);
        assert_eq!(view.characteristics[&source].stats, None);
        assert_eq!(find(&view, "Ponder", other, Graveyard), card);
        assert!(
            view.state
                .public_objects
                .iter()
                .filter(|o| [source, pilot].contains(&o.id))
                .all(|o| o.tapped)
        );
        record(&g, &format!("{name}-{actor:?}"), None);
    }
}
