//! Ordinary Session decisions and paired strict replays for the frozen card.
use super::*;
use serde_json::{Value, json};
use std::path::PathBuf;

const CARD: &str = "Strategic Betrayal";
const REGENT: &str = "Murktide Regent";
const WINDOWS: &str = "fixtures/strategic-betrayal/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLACK: [u16; 6] = [0, 0, 1, 0, 0, 0];
const PAYMENT: [u16; 6] = [0, 1, 1, 0, 0, 0];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    opponent_battlefield: Vec<String>,
    opponent_graveyard: Vec<String>,
    response: Option<String>,
    candidates: Vec<String>,
    selected: Option<String>,
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    source_file: &str,
    caster: Player,
    active: Player,
    extra: Vec<SetupObject>,
) -> Fixture<'a> {
    let opponent = caster.opponent();
    let mut objects = vec![
        object(CARD, caster, Hand),
        object("Swamp", caster, Battlefield),
        object("Island", caster, Battlefield),
        object("Goblin Piker", caster, Battlefield),
        object("Ponder", caster, Graveyard),
        object("Plains", caster, Library),
        object("Forest", opponent, Library),
        object("Brainstorm", opponent, Hand),
    ];
    objects.extend(extra);
    Fixture::with_source(
        defs,
        active,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Strategic Betrayal v1".into(),
            file: source_file.into(),
            method: format!("{name}-{caster:?}"),
            license: "project".into(),
        },
    )
}

fn funded_cast(target: Target, payment: [u16; 6]) -> Action {
    staged(
        cast(1, target, payment),
        vec![use_mana(2, Mana::Black), use_mana(3, Mana::Blue)],
    )
}

fn exile(creature: Id) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::ExileCreature { creature },
    }
}

fn find(g: &Fixture<'_>, viewer: Player, owner: Player, zone: Zone, card: &str) -> Id {
    let view = g.view(viewer);
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.owner == owner && o.zone == zone && o.card == card)
        .unwrap_or_else(|| panic!("missing {card} for {owner:?} in {zone:?}"))
        .id
}

fn public_state(g: &Fixture<'_>, caster: Player) -> Value {
    let view = g.view(caster);
    let other = g.view(caster.opponent());
    assert_eq!(view.stack, other.stack);
    assert_eq!(view.state.public_objects, other.state.public_objects);
    let in_zone = |zone| {
        [caster, caster.opponent()].map(|owner| {
            let mut names = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == zone && o.owner == owner)
                .map(|o| o.card.as_str())
                .collect::<Vec<_>>();
            names.sort_unstable();
            names
        })
    };
    json!({
        "battlefield": in_zone(Battlefield),
        "graveyard": in_zone(Graveyard),
        "exile": in_zone(Exile),
        "stack_size": view.stack.len(),
    })
}

fn chooser(g: &Fixture<'_>, controller: Player, spell: Id) -> Vec<Id> {
    let actor = controller.opponent();
    let caster_frame = g.0.observe(controller).unwrap();
    let affected_frame = g.0.observe(actor).unwrap();
    assert!(caster_frame.prompt.is_none());
    for frame in [&caster_frame, &affected_frame] {
        assert_eq!(
            frame.status,
            Status::Decision {
                actor,
                control: Control::Human
            }
        );
        assert_eq!(
            frame.game.as_ref().unwrap().resolving,
            Some(ResolutionView {
                object: spell,
                controller,
                decision_actor: actor
            })
        );
    }
    assert!(g.game().priority_prompt(actor).is_err());
    assert!(g.game().priority_prompt(controller).is_err());
    assert!(g.game().resolution_prompt(controller).is_err());
    let Some(Prompt::Resolution(ResolutionPrompt::ExileCreature {
        actor: deciding,
        candidates,
    })) = affected_frame.prompt
    else {
        panic!("missing the affected player's creature decision");
    };
    assert_eq!(deciding, actor);
    candidates
}

fn write(dir: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(dir) {
        std::fs::write(PathBuf::from(dir).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn record(g: &Fixture<'_>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    assert_eq!(
        recording.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    for (index, expected) in &g.1 {
        assert_eq!(&recording.case.decisions[*index], expected);
    }
    let bytes = serde_json::to_vec(&recording).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&recording.case, defs).unwrap(), recording);
    write("BETRAYAL_RECORDINGS", &recording.case.name, &bytes);
    recording
}

fn reject_tampered_recordings(g: &Fixture<'_>, recording: &rules::Recording) {
    let last = recording.case.decisions.len() - 1;
    let mut bad_target = recording.clone();
    let caster = bad_target.case.decisions[0].actor;
    let Action::PayWithManaAbilities { action, .. } = &mut bad_target.case.decisions[0].action
    else {
        panic!("expected staged cast");
    };
    let Action::Cast { target, .. } = action.as_mut() else {
        panic!("expected targeted cast");
    };
    *target = Target::Player(caster);

    let mut bad_creature = recording.clone();
    bad_creature.case.decisions[last].action = exile(Id(4));
    let mut bad_actor = recording.clone();
    bad_actor.case.decisions[last].actor = bad_actor.case.decisions[last].actor.opponent();
    let mut bad_prompt = recording.clone();
    let Some(ResolutionPrompt::ExileCreature { candidates, .. }) =
        bad_prompt.checkpoints[last].resolution_prompt.as_mut()
    else {
        panic!("missing recorded creature choice");
    };
    candidates.pop();
    let mut bad_observation = recording.clone();
    bad_observation.checkpoints[last].observations[1]
        .state
        .hand_sizes[0] += 1;
    for (name, invalid) in [
        ("wrong-target", bad_target),
        ("wrong-creature", bad_creature),
        ("wrong-actor", bad_actor),
        ("wrong-prompt", bad_prompt),
        ("wrong-observation", bad_observation),
    ] {
        assert!(rules::verify(&invalid, g.0.definitions).is_err());
        if recording.case.name.ends_with("-One") {
            write(
                "BETRAYAL_REJECTED",
                name,
                &serde_json::to_vec(&invalid).unwrap(),
            );
        }
    }
}

fn respond(g: &mut Fixture<'_>, opponent: Player, response: &str) {
    let spell = find(g, opponent, opponent, Hand, response);
    g.pass();
    match response {
        "Lightning Bolt" => {
            let target = find(g, opponent, opponent, Battlefield, "Grizzly Bears");
            let mana = find(g, opponent, opponent, Battlefield, "Mountain");
            g.act(staged(
                cast(spell.0, Target::Object(target), RED),
                vec![use_mana(mana.0, Mana::Red)],
            ));
        }
        "Veil of Summer" => {
            let mana = find(g, opponent, opponent, Battlefield, "Forest");
            g.act(staged(
                Action::CastSpell {
                    spell,
                    payment: [0, 0, 0, 0, 1, 0],
                },
                vec![use_mana(mana.0, Mana::Green)],
            ));
        }
        _ => panic!("unexpected response {response}"),
    }
    g.pair();
}

fn comparison_window(defs: &Definitions, window: &Window, caster: Player) {
    let opponent = caster.opponent();
    let mut extra = vec![object("Preordain", opponent, Exile)];
    extra.extend(
        window
            .opponent_battlefield
            .iter()
            .map(|c| object(c, opponent, Battlefield)),
    );
    extra.extend(
        window
            .opponent_graveyard
            .iter()
            .map(|c| object(c, opponent, Graveyard)),
    );
    if let Some(response) = &window.response {
        let land = if response == "Lightning Bolt" {
            "Mountain"
        } else {
            "Forest"
        };
        extra.extend([
            object(response, opponent, Hand),
            object(land, opponent, Battlefield),
        ]);
    }
    let mut g = fixture(defs, &window.name, WINDOWS, caster, caster, extra);
    let prompt = g.query_cast(caster, Id(1));
    assert_eq!(prompt.targets, [Target::Player(opponent)]);
    assert_eq!(
        (prompt.target_count.minimum, prompt.target_count.maximum),
        (1, 1)
    );
    assert_eq!(
        prompt.cost,
        ManaCost {
            required: BLACK,
            generic: 1,
            ..Default::default()
        }
    );
    let view = g.view(caster);
    assert_eq!(view.mana_values[&Id(1)], 2);
    assert_eq!(
        view.characteristics[&Id(1)].types,
        [CardType::Sorcery].into()
    );
    assert_eq!(view.characteristics[&Id(1)].colors, [Color::Black].into());
    assert_no_private_id(&view, Id(8));
    assert_eq!(g.view(opponent).state.own_hand[0].card, "Brainstorm");
    assert_no_private_id(&g.view(opponent), Id(1));

    let mut projection = json!({
        "initial": {
            "public": public_state(&g, caster),
            "mana_value": view.mana_values[&Id(1)],
            "target_options": ["opponent"],
            "target_count": [prompt.target_count.minimum, prompt.target_count.maximum],
        }
    });
    let revision = g.0.revision;
    g.reject(
        caster,
        revision,
        funded_cast(Target::Player(caster), PAYMENT),
    );
    g.reject(
        caster,
        revision,
        funded_cast(Target::Object(Id(4)), PAYMENT),
    );
    g.reject(
        caster,
        revision,
        funded_cast(Target::Player(opponent), BLACK),
    );
    g.act(funded_cast(Target::Player(opponent), PAYMENT));
    let view = g.view(caster);
    let spell = view.stack[0].object;
    assert_ne!(spell, Id(1));
    assert_eq!(view.stack[0].controller, caster);
    assert!(matches!(
        view.stack[0].kind,
        SpellKind::Targeted {
            target: Target::Player(player),
            effect: Effect::TargetOpponentExilesCreatureAndGraveyard
        } if player == opponent
    ));
    assert!(
        view.state
            .public_objects
            .iter()
            .filter(|o| [Id(2), Id(3)].contains(&o.id))
            .all(|o| o.tapped)
    );
    assert_eq!(view.mana[caster.index()], [0; 6]);
    projection["cast"] = json!({
        "target": "opponent",
        "mana_value": view.mana_values[&spell],
        "mana_paid": PAYMENT.iter().sum::<u16>(),
        "black_paid": PAYMENT[Mana::Black.index()],
        "public": public_state(&g, caster),
    });

    projection["after_response"] = if let Some(response) = &window.response {
        respond(&mut g, opponent, response);
        json!(public_state(&g, caster))
    } else {
        Value::Null
    };
    let yard = g
        .view(caster)
        .state
        .public_objects
        .into_iter()
        .filter(|o| o.zone == Graveyard && o.owner == opponent)
        .collect::<Vec<_>>();
    let regent = (window.selected.as_deref() == Some(REGENT))
        .then(|| find(&g, caster, opponent, Battlefield, REGENT));
    let before_resolution = public_state(&g, caster);
    g.pair();
    projection["decision"] = if let Some(selected) = &window.selected {
        let candidates = chooser(&g, caster, spell);
        let view = g.view(caster);
        let mut names = candidates
            .iter()
            .map(|id| view.characteristics[id].name.as_str())
            .collect::<Vec<_>>();
        names.sort_unstable();
        assert_eq!(names, window.candidates);
        let creature = candidates
            .iter()
            .copied()
            .find(|id| view.characteristics[id].name == *selected)
            .unwrap();
        assert_eq!(public_state(&g, caster), before_resolution);
        let revision = g.0.revision;
        g.reject(caster, revision, exile(creature));
        g.reject(opponent, revision - 1, exile(creature));
        g.reject(opponent, revision, exile(Id(4)));
        g.reject(opponent, revision, exile(Id(2)));
        if let Some(card) = yard.first() {
            g.reject(opponent, revision, exile(card.id));
        }
        g.reject(opponent, revision, Action::Pass);
        g.reject(
            opponent,
            revision,
            Action::Resolve {
                choice: ResolutionChoice::SacrificePermanent {
                    permanent: creature,
                },
            },
        );
        let token = view
            .state
            .public_objects
            .iter()
            .find(|o| o.id == creature)
            .unwrap()
            .token;
        g.act(exile(creature));
        let after = g.view(caster);
        assert!(!after.state.public_objects.iter().any(|o| o.id == creature));
        if token {
            assert!(
                after
                    .state
                    .public_objects
                    .iter()
                    .all(|o| &o.card != selected)
            );
        } else {
            assert_ne!(find(&g, caster, opponent, Exile, selected), creature);
        }
        json!({"chooser": "opponent", "candidates": names, "selected": selected, "public": before_resolution})
    } else {
        assert!(window.candidates.is_empty());
        assert!(g.view(caster).resolving.is_none());
        assert_eq!(g.game().decision_actor(), Some(caster));
        Value::Null
    };

    let protected = window.response.as_deref() == Some("Veil of Summer");
    for card in yard {
        if protected {
            assert_eq!(find(&g, caster, opponent, Graveyard, &card.card), card.id);
        } else {
            assert_ne!(find(&g, caster, opponent, Exile, &card.card), card.id);
            assert!(
                !g.view(caster)
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.id == card.id)
            );
        }
    }
    if let Some(regent) = regent {
        // Only the instant/sorcery departure triggers, using the pre-exile Regent.
        let view = g.view(caster);
        assert!(matches!(view.stack.as_slice(), [Spell {
            controller,
            kind: SpellKind::TriggeredAbility { source, source_card, .. },
            ..
        }] if *controller == opponent && *source == regent && source_card == REGENT));
        projection["after_exile"] = public_state(&g, caster);
        g.pair();
    }
    assert!(g.view(caster).stack.is_empty());
    assert_ne!(find(&g, caster, caster, Graveyard, CARD), spell);
    assert_eq!(find(&g, caster, caster, Graveyard, "Ponder"), Id(5));
    assert_eq!(find(&g, caster, opponent, Exile, "Preordain"), Id(9));
    projection["final"] = public_state(&g, caster);
    let recording = record(&g);
    if window.name == "creature-and-graveyard" {
        reject_tampered_recordings(&g, &recording);
    }
    write(
        "BETRAYAL_PROJECTIONS",
        &recording.case.name,
        &serde_json::to_vec(&projection).unwrap(),
    );
}

#[test]
fn pinned_comparison_windows_replay_for_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/strategic-betrayal/windows.json"
    ))
    .unwrap();
    for window in &windows {
        for caster in SEATS {
            comparison_window(&defs, window, caster);
        }
    }
}

#[test]
fn bot_funds_the_spell_and_the_affected_bot_chooses_a_token() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            "bot-choice",
            file!(),
            caster,
            caster,
            vec![
                object("Fish Token", opponent, Battlefield),
                object("Grizzly Bears", opponent, Battlefield),
                object("Ponder", opponent, Graveyard),
            ],
        );
        g.bot(&funded_cast(Target::Player(opponent), PAYMENT));
        let spell = g.top(caster);
        g.pair();
        assert_eq!(chooser(&g, caster, spell), [Id(9), Id(10)]);
        g.bot(&exile(Id(9)));
        assert!(g.view(caster).state.public_objects.iter().all(|o| !o.token));
        assert_eq!(
            find(&g, caster, opponent, Battlefield, "Grizzly Bears"),
            Id(10)
        );
        find(&g, caster, opponent, Exile, "Ponder");
        record(&g);
    }
}

#[test]
fn direct_exile_does_not_use_the_graveyard_replacement() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            "direct-exile",
            file!(),
            caster,
            caster,
            vec![
                object("Dauthi Voidwalker", caster, Battlefield),
                object("Stitcher's Supplier", opponent, Battlefield),
                object("Ponder", opponent, Graveyard),
            ],
        );
        g.act(funded_cast(Target::Player(opponent), PAYMENT));
        let spell = g.top(caster);
        g.pair();
        assert_eq!(chooser(&g, caster, spell), [Id(10)]);
        g.act(exile(Id(10)));
        let view = g.view(caster);
        assert!(view.stack.is_empty());
        for card in ["Stitcher's Supplier", "Ponder"] {
            let fresh = find(&g, caster, opponent, Exile, card);
            let object = view
                .state
                .public_objects
                .iter()
                .find(|o| o.id == fresh)
                .unwrap();
            assert!(object.counters.is_empty());
        }
        record(&g);
    }
}

#[test]
fn sorcery_timing_rejects_a_cast_during_the_opponents_turn_or_over_a_spell() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut off_turn = fixture(&defs, "off-turn", file!(), caster, opponent, vec![]);
        off_turn.pass();
        assert!(
            off_turn
                .game()
                .cast_prompt_for_payment(caster, Id(1), true)
                .is_err()
        );
        off_turn.reject(
            caster,
            off_turn.0.revision,
            funded_cast(Target::Player(opponent), PAYMENT),
        );
        record(&off_turn);

        let mut occupied = fixture(
            &defs,
            "occupied-stack",
            file!(),
            caster,
            caster,
            vec![
                object("Lightning Bolt", caster, Hand),
                object("Mountain", caster, Battlefield),
            ],
        );
        occupied.act(staged(
            cast(9, Target::Player(opponent), RED),
            vec![use_mana(10, Mana::Red)],
        ));
        assert!(
            occupied
                .game()
                .cast_prompt_for_payment(caster, Id(1), true)
                .is_err()
        );
        occupied.reject(
            caster,
            occupied.0.revision,
            funded_cast(Target::Player(opponent), PAYMENT),
        );
        record(&occupied);
    }
}

fn reach_next_main(g: &mut Fixture<'_>, player: Player) {
    for _ in 0..40 {
        if g.view(player)
            .turn
            .is_some_and(|t| t.active == player && t.step == Step::PrecombatMain)
        {
            return;
        }
        let actor = g.game().decision_actor().unwrap();
        match g.0.observe(actor).unwrap().prompt {
            Some(Prompt::Priority(_)) => g.pass(),
            Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                g.act(Action::DeclareAttackers { attackers: vec![] });
            }
            prompt => panic!("unexpected decision while advancing to main: {prompt:?}"),
        }
    }
    panic!("next main phase was not reached");
}

#[test]
fn creature_choice_uses_current_control_and_aura_moves_only_after_the_wipe() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            "stolen-enchanted-creature",
            file!(),
            caster,
            opponent,
            vec![
                object("Stitcher's Supplier", caster, Battlefield),
                object("Gilded Drake", opponent, Hand),
                object("Unable to Scream", opponent, Hand),
                object("Island", opponent, Battlefield),
                object("Island", opponent, Battlefield),
                object("Island", opponent, Battlefield),
                object("Ponder", opponent, Graveyard),
            ],
        );
        g.act(staged(
            Action::CastCreature {
                spell: Id(10),
                payment: [0, 2, 0, 0, 0, 0],
            },
            vec![use_mana(12, Mana::Blue), use_mana(13, Mana::Blue)],
        ));
        g.pair();
        let trigger = g.game().trigger_target_prompt(opponent).unwrap().unwrap();
        g.act(Action::ChooseTriggerTarget {
            ability: trigger.ability.object,
            target: Some(Target::Object(Id(9))),
        });
        g.pair();
        g.act(staged(
            cast(11, Target::Object(Id(9)), [0, 1, 0, 0, 0, 0]),
            vec![use_mana(14, Mana::Blue)],
        ));
        g.pair();
        find(&g, caster, opponent, Battlefield, "Unable to Scream");
        reach_next_main(&mut g, caster);

        g.act(funded_cast(Target::Player(opponent), PAYMENT));
        let spell = g.top(caster);
        g.pair();
        assert_eq!(chooser(&g, caster, spell), [Id(9)]);
        let chosen = g
            .view(caster)
            .state
            .public_objects
            .into_iter()
            .find(|o| o.id == Id(9))
            .unwrap();
        assert_eq!((chosen.owner, chosen.controller), (caster, opponent));
        g.act(exile(chosen.id));
        assert_ne!(
            find(&g, caster, caster, Exile, "Stitcher's Supplier"),
            chosen.id
        );
        find(&g, caster, opponent, Exile, "Ponder");
        find(&g, caster, opponent, Graveyard, "Unable to Scream");
        assert!(g.view(caster).stack.is_empty());
        record(&g);
    }
}

#[test]
fn copy_retargets_from_its_controller_and_can_exile_a_hexproof_creature() {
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
        let mut g = fixture(
            &defs,
            "retargeted-copy",
            file!(),
            caster,
            caster,
            vec![
                object("Kaito, Bane of Nightmares", caster, Battlefield),
                object("Grizzly Bears", opponent, Battlefield),
                object("Ponder", opponent, Graveyard),
                object("Twincast", opponent, Hand),
                object("Island", opponent, Battlefield),
                object("Island", opponent, Battlefield),
            ],
        );
        g.act(funded_cast(Target::Player(opponent), PAYMENT));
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
            panic!("missing copy retarget prompt");
        };
        assert_eq!(targets, [Target::Player(caster)]);
        let retarget = |player| Action::Resolve {
            choice: ResolutionChoice::CopyTarget {
                target: Some(Target::Player(player)),
            },
        };
        g.reject(opponent, g.0.revision, retarget(opponent));
        g.act(retarget(caster));
        let copy = g.top(caster);
        assert_ne!(copy, original.object);
        let view = g.view(caster);
        let kaito = &view.characteristics[&Id(9)];
        assert!(kaito.types.contains(&CardType::Creature));
        assert!(kaito.abilities.contains("Hexproof"));
        g.pair();
        assert_eq!(chooser(&g, opponent, copy), [Id(4), Id(9)]);
        g.act(exile(Id(9)));
        assert_ne!(
            find(&g, caster, caster, Exile, "Kaito, Bane of Nightmares"),
            Id(9)
        );
        find(&g, caster, caster, Exile, "Ponder");
        assert_eq!(
            g.view(caster).stack.as_slice(),
            std::slice::from_ref(&original)
        );
        g.pair();
        assert_eq!(chooser(&g, caster, original.object), [Id(10)]);
        g.act(exile(Id(10)));
        find(&g, caster, opponent, Exile, "Grizzly Bears");
        find(&g, caster, opponent, Exile, "Ponder");
        assert!(
            g.view(caster)
                .state
                .public_objects
                .iter()
                .all(|o| !o.spell_copy)
        );
        record(&g);
    }
}
