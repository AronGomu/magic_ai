//! Staged Session decisions and comparison projections for the frozen sorcery.
use super::*;
use serde_json::{Value, json};
use std::path::PathBuf;

const CARD: &str = "End of the Hunt";
const WINDOWS: &str = "fixtures/end-of-the-hunt/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLACK: [u16; 6] = [0, 0, 1, 0, 0, 0];
const PAYMENT: [u16; 6] = [0, 1, 1, 0, 0, 0];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    battlefield: Vec<String>,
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
        object("Preordain", opponent, Graveyard),
        object("Spell Pierce", opponent, Exile),
    ];
    objects.extend(extra);
    Fixture::with_source(
        defs,
        active,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 End of the Hunt v1".into(),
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

fn exile(permanent: Id) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::ExilePermanent { permanent },
    }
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

fn public_state(g: &Fixture<'_>, caster: Player) -> Value {
    let view = g.view(caster);
    let opponent = caster.opponent();
    let other = g.view(opponent);
    assert_eq!(view.stack, other.stack);
    assert_eq!(view.state.public_objects, other.state.public_objects);
    let in_zone = |zone| {
        [caster, opponent].map(|owner| {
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
        "life": [view.state.life[caster.index()], view.state.life[opponent.index()]],
        "stack_size": view.stack.len(),
    })
}

fn choices(g: &Fixture<'_>, caster: Player, spell: Id) -> Vec<Id> {
    let actor = caster.opponent();
    let frames = SEATS.map(|seat| g.0.observe_for_payment(seat, true).unwrap());
    assert!(frames[caster.index()].prompt.is_none());
    for frame in &frames {
        assert_eq!(
            frame.status,
            Status::Decision {
                actor,
                control: Control::Human,
            }
        );
        assert_eq!(
            frame.game.as_ref().unwrap().resolving,
            Some(ResolutionView {
                object: spell,
                controller: caster,
                decision_actor: actor,
            })
        );
    }
    assert_eq!(g.game().resolution_prompt(caster), Err(Error::Priority));
    for seat in SEATS {
        assert!(g.game().priority_prompt(seat).is_err());
    }
    let Some(Prompt::Resolution(ResolutionPrompt::ExileGreatestManaValuePermanent {
        actor: choosing,
        candidates,
    })) = &frames[actor.index()].prompt
    else {
        panic!("expected the targeted player's mandatory exile choice");
    };
    assert_eq!(*choosing, actor);
    candidates.clone()
}

fn write(dir: &str, name: &str, value: &impl serde::Serialize) {
    if let Some(dir) = std::env::var_os(dir) {
        let bytes = serde_json::to_vec(value).unwrap();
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
    for checkpoint in &recording.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        for (view, other) in [(one, two), (two, one)] {
            for id in other
                .state
                .own_hand
                .iter()
                .map(|card| card.id)
                .chain([Id(6), Id(7)])
            {
                assert_no_private_id(view, id);
                assert!(!view.mana_values.contains_key(&id));
            }
        }
    }
    let bytes = serde_json::to_vec(&recording).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&recording.case, defs).unwrap(), recording);
    write("HUNT_RECORDINGS", &recording.case.name, &recording);
    recording
}

fn reject_tampered(g: &Fixture<'_>, recording: &rules::Recording, below_maximum: Id) {
    let last = recording.case.decisions.len() - 1;
    let actor = recording.case.decisions[last].actor;
    let caster = actor.opponent();
    let mut choice = recording.clone();
    choice.case.decisions[last].action = exile(below_maximum);
    let mut wrong_actor = recording.clone();
    wrong_actor.case.decisions[last].actor = caster;
    let mut prompt = recording.clone();
    let Some(ResolutionPrompt::ExileGreatestManaValuePermanent { candidates, .. }) =
        prompt.checkpoints[last].resolution_prompt.as_mut()
    else {
        panic!("expected the ranked choice in the recorded checkpoint");
    };
    candidates.push(below_maximum);
    let mut observation = recording.clone();
    observation.checkpoints[last].observations[caster.index()]
        .state
        .hand_sizes[actor.index()] += 1;
    for (label, attempt) in [
        ("out-of-set", choice),
        ("wrong-actor", wrong_actor),
        ("changed-candidates", prompt),
        ("changed-observation", observation),
    ] {
        assert!(rules::verify(&attempt, g.0.definitions).is_err());
        write("HUNT_REJECTED", &format!("{label}-{caster:?}"), &attempt);
    }
}

fn respond(g: &mut Fixture<'_>, opponent: Player, response: &str) {
    let spell = find(g, opponent, Hand, response);
    g.pass();
    match response {
        "Lightning Bolt" => {
            let maximum = find(g, opponent, Battlefield, "Murktide Regent");
            let mana = find(g, opponent, Battlefield, "Mountain");
            g.act(staged(
                cast(spell.0, Target::Object(maximum), RED),
                vec![use_mana(mana.0, Mana::Red)],
            ));
            assert!(
                g.view(opponent)
                    .stack
                    .iter()
                    .any(|s| s.controller == opponent)
            );
            g.pair();
            assert_ne!(find(g, opponent, Graveyard, "Murktide Regent"), maximum);
        }
        "Veil of Summer" => {
            let mana = find(g, opponent, Battlefield, "Forest");
            g.act(staged(
                Action::CastSpell {
                    spell,
                    payment: [0, 0, 0, 0, 1, 0],
                },
                vec![use_mana(mana.0, Mana::Green)],
            ));
            g.pair();
        }
        _ => panic!("unexpected response {response}"),
    }
}

fn comparison_window(defs: &Definitions, window: &Window, caster: Player) {
    let opponent = caster.opponent();
    let mut extra: Vec<_> = window
        .battlefield
        .iter()
        .map(|name| object(name, opponent, Battlefield))
        .collect();
    if let Some(response) = &window.response {
        let land = if response == "Veil of Summer" {
            "Forest"
        } else {
            "Mountain"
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
    let mut projection = json!({
        "initial": {
            "public": public_state(&g, caster),
            "mana_value": view.mana_values[&Id(1)],
            "target_options": ["opponent"],
            "target_count": [prompt.target_count.minimum, prompt.target_count.maximum],
        }
    });

    let revision = g.0.revision;
    let target = Target::Player(opponent);
    for invalid in [
        funded_cast(Target::Player(caster), PAYMENT),
        funded_cast(Target::Object(Id(4)), PAYMENT),
        funded_cast(target, BLACK),
        funded_cast(target, [0, 2, 0, 0, 0, 0]),
    ] {
        g.reject(caster, revision, invalid);
    }
    g.act(funded_cast(target, PAYMENT));
    let view = g.view(caster);
    let [spell] = view.stack.as_slice() else {
        panic!("expected exactly one spell on the stack");
    };
    let spell_id = spell.object;
    assert_ne!(spell_id, Id(1));
    assert_eq!(spell.controller, caster);
    assert_eq!(
        spell.kind,
        SpellKind::Targeted {
            target,
            effect: Effect::TargetOpponentExilesGreatestManaValuePermanent,
        }
    );
    for source in [Id(2), Id(3)] {
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.id == source && o.tapped)
        );
    }
    assert_eq!(view.mana[caster.index()], [0; 6]);
    projection["cast"] = json!({
        "target": "opponent",
        "mana_value": view.mana_values[&spell_id],
        "mana_paid": PAYMENT.iter().sum::<u16>(),
        "black_paid": PAYMENT[Mana::Black.index()],
        "public": public_state(&g, caster),
    });
    projection["after_response"] = if let Some(response) = &window.response {
        respond(&mut g, opponent, response);
        public_state(&g, caster)
    } else {
        Value::Null
    };
    let before = public_state(&g, caster);
    g.pair();
    projection["decision"] = if let Some(selected) = &window.selected {
        let candidates = choices(&g, caster, spell_id);
        let view = g.view(opponent);
        let mut names = candidates
            .iter()
            .map(|id| view.characteristics[id].name.as_str())
            .collect::<Vec<_>>();
        names.sort_unstable();
        assert_eq!(names, window.candidates);
        let permanent = find(&g, opponent, Battlefield, selected);
        assert!(candidates.contains(&permanent));
        assert_eq!(public_state(&g, caster), before);

        let revision = g.0.revision;
        g.reject(caster, revision, exile(permanent));
        g.reject(opponent, revision - 1, exile(permanent));
        for invalid in [Id(2), Id(4), Id(8), Id(9), Id(10), spell_id] {
            g.reject(opponent, revision, exile(invalid));
        }
        for object in &view.state.public_objects {
            if object.controller == opponent
                && object.zone == Battlefield
                && !candidates.contains(&object.id)
            {
                g.reject(opponent, revision, exile(object.id));
            }
        }
        g.reject(opponent, revision, Action::Pass);
        g.reject(
            opponent,
            revision,
            Action::Resolve {
                choice: ResolutionChoice::SacrificePermanent { permanent },
            },
        );
        g.act(exile(permanent));
        let after = g.view(caster);
        assert!(!after.state.public_objects.iter().any(|o| o.id == permanent));
        if selected == "Fish Token" {
            assert!(
                !after
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.card == *selected)
            );
        } else {
            let exiled = find(&g, opponent, Exile, selected);
            assert_ne!(exiled, permanent);
            assert!(
                after
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.id == exiled)
                    .unwrap()
                    .counters
                    .is_empty()
            );
        }
        json!({"chooser": "opponent", "candidates": names, "selected": selected, "public": before})
    } else {
        assert!(window.candidates.is_empty());
        Value::Null
    };

    let after = g.view(caster);
    assert!(after.stack.is_empty() && after.resolving.is_none());
    assert_eq!(after.state.life, [20; 2]);
    assert_eq!(g.game().decision_actor(), Some(caster));
    let destination = if window
        .battlefield
        .iter()
        .any(|name| name == "Leyline of the Void")
    {
        Exile
    } else {
        Graveyard
    };
    assert_ne!(find(&g, caster, destination, CARD), spell_id);
    assert_eq!(find(&g, caster, Graveyard, "Ponder"), Id(5));
    assert_eq!(find(&g, opponent, Graveyard, "Preordain"), Id(9));
    assert_eq!(find(&g, opponent, Exile, "Spell Pierce"), Id(10));
    projection["final"] = public_state(&g, caster);
    let recording = record(&g);
    if window.name == "tie-choose-planeswalker" {
        reject_tampered(
            &g,
            &recording,
            find(&g, opponent, Battlefield, "Grizzly Bears"),
        );
    }
    write("HUNT_PROJECTIONS", &recording.case.name, &projection);
}

#[test]
fn pinned_comparison_windows_replay_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/end-of-the-hunt/windows.json"
    ))
    .unwrap();
    for window in &windows {
        for caster in SEATS {
            comparison_window(&defs, window, caster);
        }
    }
}

#[test]
fn bots_fund_the_spell_and_resolve_the_tied_choice_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            "bot-tie",
            file!(),
            caster,
            caster,
            vec![
                object("Glowing One", opponent, Battlefield),
                object("Chandra, Chill of Compliance", opponent, Battlefield),
                object("Grizzly Bears", opponent, Battlefield),
            ],
        );
        g.bot(&funded_cast(Target::Player(opponent), PAYMENT));
        let spell = g.top(caster);
        g.pair();
        assert_eq!(choices(&g, caster, spell), [Id(11), Id(12)]);
        g.bot(&exile(Id(11)));
        find(&g, opponent, Exile, "Glowing One");
        assert_eq!(
            find(&g, opponent, Battlefield, "Chandra, Chill of Compliance"),
            Id(12)
        );
        record(&g);
    }
}

#[test]
fn current_controller_controls_eligibility_and_exile_returns_to_the_owner() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            "exchanged-control",
            file!(),
            caster,
            caster,
            vec![
                object("Gilded Drake", caster, Hand),
                object("Island", caster, Battlefield),
                object("Island", caster, Battlefield),
                object("Murktide Regent", opponent, Battlefield),
                object("Dryad Arbor", opponent, Battlefield),
            ],
        );
        g.act(staged(
            Action::CastCreature {
                spell: Id(11),
                payment: [0, 2, 0, 0, 0, 0],
            },
            vec![use_mana(12, Mana::Blue), use_mana(13, Mana::Blue)],
        ));
        g.pair();
        let Some(Prompt::TriggerTarget(prompt)) = g.0.observe(caster).unwrap().prompt else {
            panic!("expected Gilded Drake's exchange trigger");
        };
        g.act(Action::ChooseTriggerTarget {
            ability: prompt.ability.object,
            target: Some(Target::Object(Id(14))),
        });
        g.pair();
        let drake = find(&g, caster, Battlefield, "Gilded Drake");
        let view = g.view(opponent);
        assert_eq!(view.characteristics[&drake].controller, opponent);
        assert_eq!(view.characteristics[&Id(14)].controller, caster);

        g.act(funded_cast(Target::Player(opponent), PAYMENT));
        let spell = g.top(caster);
        g.pair();
        assert_eq!(choices(&g, caster, spell), [drake]);
        g.reject(opponent, g.0.revision, exile(Id(14)));
        g.act(exile(drake));
        assert_ne!(find(&g, caster, Exile, "Gilded Drake"), drake);
        assert_eq!(find(&g, opponent, Battlefield, "Murktide Regent"), Id(14));
        record(&g);
    }
}

#[test]
fn sorcery_timing_and_countering_work_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let action = funded_cast(Target::Player(opponent), PAYMENT);
        let mut off_turn = fixture(&defs, "off-turn", file!(), caster, opponent, vec![]);
        off_turn.pass();
        assert!(
            off_turn
                .game()
                .cast_prompt_for_payment(caster, Id(1), true)
                .is_err()
        );
        off_turn.reject(caster, off_turn.0.revision, action.clone());
        record(&off_turn);

        let mut counter = fixture(
            &defs,
            "countered",
            file!(),
            caster,
            caster,
            vec![
                object("Lightning Bolt", caster, Hand),
                object("Mountain", caster, Battlefield),
                object("Counterspell", opponent, Hand),
                object("Island", opponent, Battlefield),
                object("Island", opponent, Battlefield),
                object("Grizzly Bears", opponent, Battlefield),
            ],
        );
        counter.act(staged(
            cast(11, Target::Player(opponent), RED),
            vec![use_mana(12, Mana::Red)],
        ));
        assert!(
            counter
                .game()
                .cast_prompt_for_payment(caster, Id(1), true)
                .is_err()
        );
        counter.reject(caster, counter.0.revision, action.clone());
        counter.pair();
        counter.act(action);
        let spell = counter.top(caster);
        counter.pass();
        counter.act(staged(
            cast(13, Target::Object(spell), [0, 2, 0, 0, 0, 0]),
            vec![use_mana(14, Mana::Blue), use_mana(15, Mana::Blue)],
        ));
        counter.pair();
        assert!(counter.view(caster).stack.is_empty() && counter.view(caster).resolving.is_none());
        assert_ne!(find(&counter, caster, Graveyard, CARD), spell);
        assert_eq!(
            find(&counter, opponent, Battlefield, "Grizzly Bears"),
            Id(16)
        );
        record(&counter);
    }
}
