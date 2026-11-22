//! Frozen Sheoldred's Edict in the shared Session and its strict replay.
use super::*;
use serde_json::{Value, json};
use std::path::PathBuf;

const CARD: &str = "Sheoldred's Edict";
const INPUT: &str = "fixtures/sheoldreds-edict/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLACK: [u16; 6] = [0, 0, 1, 0, 0, 0];
const PAYMENT: [u16; 6] = [0, 1, 1, 0, 0, 0];
const FILTERS: [SacrificeFilter; 3] = [
    SacrificeFilter::NontokenCreature,
    SacrificeFilter::CreatureToken,
    SacrificeFilter::Planeswalker,
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    mode: usize,
    caster_battlefield: Vec<String>,
    opponent_battlefield: Vec<String>,
    candidates: Vec<String>,
    sacrifice: Option<String>,
    #[serde(default)]
    exile: bool,
    #[serde(default)]
    off_turn: bool,
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    source_file: &str,
    caster: Player,
    off_turn: bool,
    extra: Vec<SetupObject>,
) -> Fixture<'a> {
    let opponent = caster.opponent();
    let mut objects = vec![
        object(CARD, caster, Hand),
        object("Swamp", caster, Battlefield),
        object("Island", caster, Battlefield),
        object("Plains", caster, Library),
        object("Forest", opponent, Library),
    ];
    objects.extend(extra);
    Fixture::with_source(
        defs,
        if off_turn { opponent } else { caster },
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Sheoldred's Edict v1".into(),
            file: source_file.into(),
            method: format!("{name}-{caster:?}"),
            license: "project".into(),
        },
    )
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

fn mode_action(mode: usize, targets: Vec<Target>, payment: [u16; 6]) -> Action {
    Action::CastModeWithTargets {
        spell: Id(1),
        mode,
        targets,
        payment,
    }
}

fn funded_cast(mode: usize, targets: Vec<Target>, payment: [u16; 6]) -> Action {
    staged(
        mode_action(mode, targets, payment),
        vec![use_mana(2, Mana::Black), use_mana(3, Mana::Blue)],
    )
}

fn sacrifice(permanent: Id) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::SacrificePermanent { permanent },
    }
}

fn choices(g: &Fixture<'_>, controller: Player, spell: Id, filter: SacrificeFilter) -> Vec<Id> {
    let actor = controller.opponent();
    let controller_frame = g.0.observe(controller).unwrap();
    let actor_frame = g.0.observe(actor).unwrap();
    assert!(controller_frame.prompt.is_none());
    for frame in [&controller_frame, &actor_frame] {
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
    let Some(Prompt::Resolution(ResolutionPrompt::SacrificePermanent {
        actor: chooser,
        filter: offered,
        candidates,
    })) = actor_frame.prompt
    else {
        panic!("missing sacrifice decision");
    };
    assert_eq!((chooser, offered), (actor, filter));
    candidates
}

fn record(g: &Fixture<'_>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    for (index, expected) in &g.1 {
        assert_eq!(&record.case.decisions[*index], expected);
    }
    let bytes = serde_json::to_vec(&record).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(record, rules::execute(&record.case, defs).unwrap());
    write("EDICT_RECORDINGS", &record.case.name, &bytes);
    record
}

fn write(dir: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(dir) {
        std::fs::write(PathBuf::from(dir).join(format!("{name}.json")), bytes).unwrap();
    }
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

fn reject_replay_tampering(g: &Fixture<'_>, record: &rules::Recording, wrong: Id) {
    let last = record.case.decisions.len() - 1;
    let mut wrong_choice = record.clone();
    wrong_choice.case.decisions[last].action = sacrifice(wrong);
    let mut wrong_actor = record.clone();
    wrong_actor.case.decisions[last].actor = wrong_actor.case.decisions[last].actor.opponent();
    let mut wrong_prompt = record.clone();
    let Some(ResolutionPrompt::SacrificePermanent { candidates, .. }) =
        wrong_prompt.checkpoints[last].resolution_prompt.as_mut()
    else {
        panic!("missing recorded sacrifice prompt");
    };
    candidates.pop();
    let mut wrong_observation = record.clone();
    wrong_observation.checkpoints[last].observations[1]
        .state
        .hand_sizes[0] += 1;
    for (kind, altered) in [
        ("wrong-permanent", wrong_choice),
        ("wrong-actor", wrong_actor),
        ("wrong-prompt", wrong_prompt),
        ("wrong-observation", wrong_observation),
    ] {
        assert!(rules::verify(&altered, g.0.definitions).is_err());
        if record.case.name.ends_with("-One") {
            write(
                "EDICT_REJECTED",
                kind,
                &serde_json::to_vec(&altered).unwrap(),
            );
        }
    }
}

fn native_window(defs: &Definitions, window: &Window, caster: Player) -> Value {
    let opponent = caster.opponent();
    let mut extra = vec![object("Ponder", opponent, Hand)];
    for (owner, cards) in [
        (caster, &window.caster_battlefield),
        (opponent, &window.opponent_battlefield),
    ] {
        extra.extend(cards.iter().map(|card| object(card, owner, Battlefield)));
    }
    let mut g = fixture(defs, &window.name, INPUT, caster, window.off_turn, extra);
    if window.off_turn {
        g.pass();
    }
    let modal = Query::Modal(Id(1));
    assert!(
        g.0.query_for_payment(g.0.revision, opponent, modal.clone(), true)
            .is_err()
    );
    let Prompt::Modal(prompt) =
        g.0.query_for_payment(g.0.revision, caster, modal, true)
            .unwrap()
    else {
        panic!("missing modal prompt");
    };
    assert_eq!(prompt.modes.len(), 3);
    let mut target_counts = vec![];
    for (mode, filter) in prompt.modes.iter().zip(FILTERS) {
        assert_eq!(mode.effect, Effect::EachOpponentSacrifices { filter });
        let query = Query::ModeCast {
            spell: Id(1),
            mode: mode.index,
        };
        let Prompt::ModeCast { cast, .. } =
            g.0.query_for_payment(g.0.revision, caster, query, true)
                .unwrap()
        else {
            panic!("missing mode cast prompt");
        };
        assert!(cast.targets.is_empty());
        assert_eq!(
            cast.cost,
            ManaCost {
                required: BLACK,
                generic: 1,
                ..Default::default()
            }
        );
        assert_eq!(
            (cast.target_count.minimum, cast.target_count.maximum),
            (0, 0)
        );
        target_counts.push([cast.target_count.minimum, cast.target_count.maximum]);
    }
    let view = g.view(caster);
    assert_eq!(view.mana_values[&Id(1)], 2);
    assert_eq!(
        view.characteristics[&Id(1)].types,
        [CardType::Instant].into()
    );
    assert_eq!(view.characteristics[&Id(1)].colors, [Color::Black].into());
    assert_eq!(view.state.own_hand.len(), 1);
    assert_eq!(g.view(opponent).state.own_hand[0].card, "Ponder");
    assert!(!serde_json::to_string(&view).unwrap().contains("Ponder"));
    let mut trace = json!({
        "initial": {
            "public": public_state(&g, caster),
            "modes": prompt.modes.iter().map(|mode| mode.index).collect::<Vec<_>>(),
            "target_counts": target_counts,
            "mana_value": view.mana_values[&Id(1)],
        }
    });
    let revision = g.0.revision;
    g.reject(caster, revision, funded_cast(3, vec![], PAYMENT));
    g.reject(
        caster,
        revision,
        funded_cast(window.mode, vec![Target::Player(opponent)], PAYMENT),
    );
    g.reject(caster, revision, funded_cast(window.mode, vec![], BLACK));
    g.act(funded_cast(window.mode, vec![], PAYMENT));
    let stack = &g.view(caster).stack[0];
    let filter = FILTERS[window.mode];
    assert_eq!(stack.controller, caster);
    assert_ne!(stack.object, Id(1));
    let SpellKind::ModalInstructions { mode, instructions } = &stack.kind else {
        panic!("expected an untargeted mode");
    };
    assert_eq!(*mode, window.mode);
    assert_eq!(
        *instructions,
        [Instruction::EachOpponentSacrifices { filter }]
    );
    let stack_id = stack.object;
    let after_cast = g.view(caster);
    assert_eq!(after_cast.mana[caster.index()], [0; 6]);
    let mut tapped = after_cast
        .state
        .public_objects
        .iter()
        .filter(|o| o.controller == caster && o.zone == Battlefield && o.tapped)
        .map(|o| o.card.as_str())
        .collect::<Vec<_>>();
    tapped.sort_unstable();
    assert_eq!(tapped, ["Island", "Swamp"]);
    trace["cast"] = json!({
        "mode": mode,
        "targets": [],
        "mana_value": after_cast.mana_values[&stack_id],
        "tapped": tapped,
        "public": public_state(&g, caster),
    });
    g.pair();
    trace["decision"] = if let Some(card) = &window.sacrifice {
        let candidates = choices(&g, caster, stack_id, filter);
        let public = g.view(opponent).state.public_objects;
        let mut names = candidates
            .iter()
            .map(|id| public.iter().find(|o| o.id == *id).unwrap().card.as_str())
            .collect::<Vec<_>>();
        names.sort_unstable();
        assert_eq!(names, window.candidates);
        let selected = find(&g, caster, opponent, Battlefield, card);
        assert!(candidates.contains(&selected));
        let revision = g.0.revision;
        g.reject(caster, revision, sacrifice(selected));
        g.reject(opponent, revision - 1, sacrifice(selected));
        g.reject(opponent, revision, sacrifice(Id(2)));
        g.reject(
            opponent,
            revision,
            sacrifice(find(&g, opponent, opponent, Hand, "Ponder")),
        );
        g.reject(opponent, revision, sacrifice(stack_id));
        g.reject(opponent, revision, Action::Pass);
        if let Some(other) = public.iter().find(|o| {
            o.controller == opponent && o.zone == Battlefield && !candidates.contains(&o.id)
        }) {
            g.reject(opponent, revision, sacrifice(other.id));
        }
        g.act(sacrifice(selected));
        let final_view = g.view(caster);
        assert!(
            !final_view
                .state
                .public_objects
                .iter()
                .any(|o| o.id == selected)
        );
        if filter == SacrificeFilter::CreatureToken {
            assert!(
                !final_view
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.card == *card)
            );
        } else {
            let zone = if window.exile { Exile } else { Graveyard };
            assert_ne!(find(&g, caster, opponent, zone, card), selected);
        }
        json!({"chooser": "opponent", "candidates": names, "selected": card})
    } else {
        assert!(window.candidates.is_empty());
        assert!(g.view(caster).resolving.is_none());
        Value::Null
    };
    assert!(g.view(caster).stack.is_empty());
    assert_ne!(find(&g, caster, caster, Graveyard, CARD), stack_id);
    trace["final"] = public_state(&g, caster);
    let recording = record(&g);
    if window.name == "nontoken-choice" {
        reject_replay_tampering(&g, &recording, Id(2));
    }
    write(
        "EDICT_PROJECTIONS",
        &recording.case.name,
        &serde_json::to_vec(&trace).unwrap(),
    );
    trace
}

#[test]
fn paired_native_windows_and_strict_replay() {
    let defs = mtg_cards::turn_scenario_definitions();
    if let Some(path) = std::env::var_os("EDICT_CATALOGUE") {
        std::fs::write(
            path,
            serde_json::to_vec(&defs.keys().collect::<Vec<_>>()).unwrap(),
        )
        .unwrap();
    }
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/sheoldreds-edict/windows.json"
    ))
    .unwrap();
    for window in &windows {
        let [one, two] = SEATS.map(|seat| native_window(&defs, window, seat));
        assert_eq!(one, two, "{}", window.name);
    }
}

#[test]
fn ordinary_bots_cast_all_three_modes_and_choose_a_permanent() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        for (mode, cards, expected) in [
            (
                0,
                ["Murktide Regent", "Delver of Secrets"],
                "Delver of Secrets",
            ),
            (1, ["Fish Token", "Soldier Token"], "Fish Token"),
            (
                2,
                ["Kaito, Bane of Nightmares", "Chandra, Chill of Compliance"],
                "Chandra, Chill of Compliance",
            ),
        ] {
            let mut g = fixture(
                &defs,
                &format!("bot-mode-{mode}"),
                file!(),
                caster,
                false,
                cards
                    .iter()
                    .map(|card| object(card, opponent, Battlefield))
                    .collect(),
            );
            g.0.controls[caster.index()] = Control::Bot;
            g.0.advance().unwrap();
            g.0.controls[caster.index()] = Control::Human;
            let spell = &g.view(caster).stack[0];
            assert!(
                matches!(spell.kind, SpellKind::ModalInstructions { mode: m, .. } if m == mode)
            );
            g.pair();
            assert_eq!(choices(&g, caster, spell.object, FILTERS[mode]).len(), 2);
            let chosen = find(&g, opponent, opponent, Battlefield, expected);
            g.bot(&sacrifice(chosen));
            assert!(
                !g.view(caster)
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.id == chosen)
            );
            let recording = record(&g);
            assert!(matches!(
                recording.case.decisions[0].action,
                Action::PayWithManaAbilities { .. }
            ));
        }
    }
}

#[test]
fn response_creates_eligible_token_and_gives_player_and_token_hexproof() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            "plating-response",
            file!(),
            caster,
            false,
            vec![
                object("Lazotep Plating", opponent, Hand),
                object("Island", opponent, Battlefield),
                object("Island", opponent, Battlefield),
            ],
        );
        g.act(funded_cast(1, vec![], PAYMENT));
        let spell = g.top(caster);
        g.pass();
        g.act(staged(
            Action::CastSpell {
                spell: Id(6),
                payment: [0, 2, 0, 0, 0, 0],
            },
            vec![use_mana(7, Mana::Blue), use_mana(8, Mana::Blue)],
        ));
        g.pair();
        let army = find(&g, caster, opponent, Battlefield, "Zombie Army Token");
        for target in [Target::Player(opponent), Target::Object(army)] {
            assert!(
                g.view(caster)
                    .targeting_restrictions
                    .contains(&TargetingGrant {
                        target,
                        restriction: TargetingRestriction::Hexproof,
                    })
            );
        }
        g.pair();
        assert_eq!(choices(&g, caster, spell, FILTERS[1]), [army]);
        g.act(sacrifice(army));
        assert!(g.view(caster).stack.is_empty());
        assert!(
            !g.view(caster)
                .state
                .public_objects
                .iter()
                .any(|o| o.card == "Zombie Army Token")
        );
        record(&g);
    }
}

#[test]
fn copy_keeps_the_mode_and_uses_its_own_controllers_opponent() {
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
            "copy",
            file!(),
            caster,
            false,
            vec![
                object("Fish Token", caster, Battlefield),
                object("Fish Token", opponent, Battlefield),
                object("Twincast", opponent, Hand),
                object("Island", opponent, Battlefield),
                object("Island", opponent, Battlefield),
            ],
        );
        g.act(funded_cast(1, vec![], PAYMENT));
        let original = g.view(caster).stack[0].clone();
        g.pass();
        g.act(staged(
            cast(8, Target::Object(original.object), [0, 2, 0, 0, 0, 0]),
            vec![use_mana(9, Mana::Blue), use_mana(10, Mana::Blue)],
        ));
        g.pair();
        let stack = g.view(caster).stack;
        assert_eq!(stack.len(), 2);
        assert_eq!(stack[0], original);
        let copy = &stack[1];
        assert_ne!(copy.object, original.object);
        assert_eq!(copy.controller, opponent);
        assert_eq!(copy.kind, original.kind);
        g.pair();
        assert_eq!(choices(&g, opponent, copy.object, FILTERS[1]), [Id(6)]);
        g.act(sacrifice(Id(6)));
        assert_eq!(
            g.view(caster).stack.as_slice(),
            std::slice::from_ref(&original)
        );
        g.pair();
        assert_eq!(choices(&g, caster, original.object, FILTERS[1]), [Id(7)]);
        g.act(sacrifice(Id(7)));
        let view = g.view(caster);
        assert!(view.stack.is_empty());
        assert!(
            !view
                .state
                .public_objects
                .iter()
                .any(|o| o.spell_copy || o.token)
        );
        find(&g, caster, caster, Graveyard, CARD);
        record(&g);
    }
}

#[test]
fn sacrifice_uses_controller_for_choice_and_death_trigger_but_moves_to_owner() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = fixture(
            &defs,
            "stolen-creature",
            file!(),
            caster,
            true,
            vec![
                object("Stitcher's Supplier", caster, Battlefield),
                object("Gilded Drake", opponent, Hand),
                object("Island", opponent, Battlefield),
                object("Island", opponent, Battlefield),
            ],
        );
        g.act(staged(
            Action::CastCreature {
                spell: Id(7),
                payment: [0, 2, 0, 0, 0, 0],
            },
            vec![use_mana(8, Mana::Blue), use_mana(9, Mana::Blue)],
        ));
        g.pair();
        let trigger = g.game().trigger_target_prompt(opponent).unwrap().unwrap();
        g.act(Action::ChooseTriggerTarget {
            ability: trigger.ability.object,
            target: Some(Target::Object(Id(6))),
        });
        g.pair();
        assert!(
            g.view(caster)
                .state
                .public_objects
                .iter()
                .any(|o| o.id == Id(6) && o.owner == caster && o.controller == opponent)
        );
        g.pass();
        g.act(funded_cast(0, vec![], PAYMENT));
        let spell = g.top(caster);
        g.pair();
        assert_eq!(choices(&g, caster, spell, FILTERS[0]), [Id(6)]);
        let drake = find(&g, caster, opponent, Battlefield, "Gilded Drake");
        g.reject(opponent, g.0.revision, sacrifice(drake));
        g.act(sacrifice(Id(6)));
        assert_ne!(
            find(&g, caster, caster, Graveyard, "Stitcher's Supplier"),
            Id(6)
        );
        let stack = g.view(caster).stack;
        assert_eq!(stack.len(), 1);
        assert_eq!(stack[0].controller, opponent);
        assert!(
            matches!(&stack[0].kind, SpellKind::TriggeredAbility { source, source_card, .. }
            if *source == Id(6) && source_card == "Stitcher's Supplier")
        );
        g.pair();
        find(&g, caster, opponent, Graveyard, "Forest");
        assert_eq!(g.view(caster).state.library_sizes[caster.index()], 1);
        record(&g);
    }
}
