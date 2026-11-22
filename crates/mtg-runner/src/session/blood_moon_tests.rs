//! Registered Blood Moon through ordinary casting, land entry and restoration.
use super::*;
use mtg_core::PublicObject;
use serde_json::{Value, json};
use std::path::Path;

const MOON: &str = "Blood Moon";
const REMOVAL: &str = "Disenchant";
const DUAL: &str = "Tropical Island";
const WASTE: &str = "Wasteland";
const INPUT: &str = "fixtures/blood-moon/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    hand: String,
    land: String,
    entry_life: Option<u16>,
    islands: usize,
    subtypes: Vec<String>,
    mana: Vec<Mana>,
}

fn card<'a>(view: &'a View, owner: Player, zone: Zone, name: &str) -> &'a PublicObject {
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.owner == owner && o.zone == zone && o.card == name)
        .unwrap_or_else(|| panic!("missing {name} in {owner:?} {zone:?}"))
}

fn priority(g: &Fixture<'_>, player: Player) -> PriorityPrompt {
    let Some(Prompt::Priority(prompt)) = g.0.observe_for_payment(player, true).unwrap().prompt
    else {
        panic!("expected {player:?} priority");
    };
    prompt
}

fn land_state(view: &View, land: Id) -> Value {
    let land = &view.characteristics[&land];
    assert_eq!(land.types, [CardType::Land].into());
    assert!(land.colors.is_empty());
    json!({"subtypes": land.subtypes, "basic": land.supertypes.contains("Basic")})
}

fn watched_lands(view: &View, actor: Player, forest: Id, dual: Id, waste: Id) -> Value {
    assert_eq!(view.characteristics[&dual].controller, actor);
    assert_eq!(view.characteristics[&waste].controller, actor.opponent());
    json!({
        "forest": land_state(view, forest),
        "dual": land_state(view, dual),
        "wasteland": land_state(view, waste),
        "wasteland_destroy": view.characteristics[&waste].abilities.contains("printed"),
    })
}

fn play_land(g: &mut Fixture<'_>, w: &Window, actor: Player, moon_active: bool) -> (Id, Value) {
    let view = g.view(actor);
    let hand = card(&view, actor, Hand, &w.hand).id;
    let menu = priority(g, actor);
    assert!(menu.lands.contains(&hand));
    assert_eq!(
        menu.land_faces.get(&hand).map(String::as_str),
        (w.hand != w.land).then_some(w.land.as_str())
    );
    let action = Action::PlayLand { land: hand };
    g.reject(actor.opponent(), g.0.revision, action.clone());
    g.act(action);

    let life_payment = if moon_active { None } else { w.entry_life };
    if let Some(amount) = life_payment {
        let Some(Prompt::Replacement(prompt)) = g.0.observe(actor).unwrap().prompt else {
            panic!("expected the entry life prompt");
        };
        assert!(
            matches!(prompt.event, ReplacementEvent::EntryLife { entry_life, .. } if entry_life == amount)
        );
        assert_eq!(prompt.actor, actor);
        assert_eq!(g.view(actor).state.life[actor.index()], 20);
        assert_eq!(g.view(actor).turn.unwrap().lands_played, 0);
        let effect = prompt.effects[0].id;
        assert_eq!(effect.source, hand);
        assert!(prompt.accepts_confirmation(effect));
        let pay = Action::ConfirmReplacement {
            effect,
            accept: true,
        };
        g.reject(actor.opponent(), g.0.revision, pay.clone());
        g.act(pay);
    }

    let entered = g.view(actor);
    let land = card(&entered, actor, Battlefield, &w.land);
    let id = land.id;
    let tapped = !moon_active && w.entry_life.is_none() && w.islands < 3;
    assert_eq!(land.controller, actor);
    assert_ne!(id, hand);
    assert_eq!(entered.mana_values[&id], 0);
    assert_eq!(land.tapped, tapped);
    let subtypes = if moon_active {
        vec!["Mountain".to_owned()]
    } else {
        w.subtypes.clone()
    };
    let characteristics = land_state(&entered, id);
    assert_eq!(
        characteristics,
        json!({"subtypes": subtypes, "basic": false})
    );
    assert_eq!(
        entered.state.life[actor.index()],
        20 - i32::from(life_payment.unwrap_or(0))
    );
    assert_eq!(entered.turn.as_ref().unwrap().lands_played, 1);

    let target = if !moon_active && w.islands == 3 {
        let ponder = card(&entered, actor, Graveyard, "Ponder").id;
        let Some(Prompt::TriggerTarget(prompt)) = g.0.observe(actor).unwrap().prompt else {
            panic!("expected Mystic Sanctuary's triggered ability");
        };
        assert_eq!(prompt.actor, actor);
        assert_eq!(prompt.minimum, 1);
        assert_eq!(prompt.targets, [Target::Object(ponder)]);
        assert!(
            matches!(prompt.ability.kind, SpellKind::PendingTargetedTrigger { source, .. } if source == id)
        );
        let choose_target = |target| Action::ChooseTriggerTarget {
            ability: prompt.ability.object,
            target: Some(Target::Object(target)),
        };
        let opposing_ponder = card(&entered, actor.opponent(), Graveyard, "Ponder").id;
        g.reject(actor, g.0.revision, choose_target(opposing_ponder));
        g.act(choose_target(ponder));
        g.pair();
        assert_eq!(
            g.0.observe(actor).unwrap().prompt,
            Some(Prompt::Resolution(
                ResolutionPrompt::MayPutGraveyardCardOnLibraryTop {
                    actor,
                    target: ponder,
                }
            ))
        );
        g.act(Action::Resolve {
            choice: ResolutionChoice::PutGraveyardCardOnLibraryTop { put_card: true },
        });
        let returned = g.view(actor);
        assert_eq!(
            returned.state.library_sizes[actor.index()],
            entered.state.library_sizes[actor.index()] + 1
        );
        assert!(!returned.characteristics.contains_key(&ponder));
        Some("Ponder")
    } else {
        // In particular there is no replacement, target or trigger order choice under Moon.
        assert_eq!(g.game().decision_actor(), Some(actor));
        assert!(g.view(actor).stack.is_empty());
        None
    };
    let menu = priority(g, actor);
    assert!(menu.lands.is_empty());
    assert_eq!(menu.mana_sources.contains(&id), !tapped);
    let mana = if tapped {
        assert!(g.game().mana_prompt(actor, id).is_err());
        vec![]
    } else {
        let prompt = g.game().mana_prompt(actor, id).unwrap();
        assert_eq!(prompt.amount, 1);
        assert_eq!(
            prompt.choices,
            if moon_active {
                vec![Mana::Red]
            } else {
                w.mana.clone()
            }
        );
        prompt.choices
    };
    (
        id,
        json!({
            "land": characteristics,
            "life_payment": life_payment,
            "life": entered.state.life[actor.index()],
            "tapped": tapped,
            "mana_choices": mana,
            "lands_played": 1,
            "returned_to_library": target,
        }),
    )
}

fn next_main(g: &mut Fixture<'_>, player: Player) {
    for _ in 0..64 {
        let actor = g.game().decision_actor().unwrap();
        let frame = g.0.observe(actor).unwrap();
        let turn = frame.game.unwrap().turn.unwrap();
        match frame.prompt {
            Some(Prompt::Priority(_)) if (turn.number, turn.step) == (2, Step::PrecombatMain) => {
                assert_eq!(actor, player);
                return;
            }
            Some(Prompt::Priority(_)) => g.pass(),
            Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                g.act(Action::DeclareAttackers { attackers: vec![] });
            }
            other => panic!("unexpected turn decision: {other:?}"),
        }
    }
    panic!("opponent's main phase not reached");
}

fn run_window(defs: &Definitions, w: &Window, actor: Player) {
    let opponent = actor.opponent();
    let name = format!("{}-{actor:?}", w.name);
    let mut objects = vec![
        object(MOON, actor, Hand),
        object(REMOVAL, actor, Hand),
        object("Mountain", actor, Battlefield),
        object("Forest", actor, Battlefield),
        object("Forest", actor, Battlefield),
        object("Plains", actor, Battlefield),
        object(DUAL, actor, Battlefield),
        object(WASTE, opponent, Battlefield),
    ];
    for player in [actor, opponent] {
        objects.extend([
            object(&w.hand, player, Hand),
            object("Ponder", player, Graveyard),
            object("Grizzly Bears", player, Graveyard),
            object("Mountain", player, Library),
            object("Forest", player, Library),
        ]);
        objects.extend((0..w.islands).map(|_| object("Island", player, Battlefield)));
    }
    let mut g = Fixture::with_source(
        defs,
        actor,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Blood Moon v1".into(),
            file: INPUT.into(),
            method: name.clone(),
            license: "project".into(),
        },
    );

    let before = g.view(actor);
    let hand = card(&before, actor, Hand, MOON).id;
    let forests: Vec<_> = before
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && o.card == "Forest")
        .map(|o| o.id)
        .collect();
    let dual = card(&before, actor, Battlefield, DUAL).id;
    let waste = card(&before, opponent, Battlefield, WASTE).id;
    let watch = |view: &View| watched_lands(view, actor, forests[0], dual, waste);
    let original = watch(&before);
    assert_eq!(
        original,
        json!({
            "forest": {"subtypes": ["Forest"], "basic": true},
            "dual": {"subtypes": ["Forest", "Island"], "basic": false},
            "wasteland": {"subtypes": [], "basic": false},
            "wasteland_destroy": true,
        })
    );
    assert!(priority(&g, actor).untargeted_spells.contains(&hand));
    let Prompt::SpellCast(prompt) =
        g.0.query_for_payment(g.0.revision, actor, Query::SpellCast(hand), true)
            .unwrap()
    else {
        panic!("expected an ordinary spell cast")
    };
    let payment = [0, 0, 0, 1, 2, 0];
    assert_eq!(
        prompt.cost,
        ManaCost {
            generic: 2,
            required: RED,
            ..Default::default()
        }
    );
    let funding = vec![
        use_mana(
            card(&before, actor, Battlefield, "Mountain").id.0,
            Mana::Red,
        ),
        use_mana(forests[0].0, Mana::Green),
        use_mana(forests[1].0, Mana::Green),
    ];
    let cast_action = staged(
        Action::CastSpell {
            spell: hand,
            payment,
        },
        funding.clone(),
    );
    let rev = g.0.revision;
    g.reject(opponent, rev, cast_action.clone());
    g.reject(
        actor,
        rev,
        staged(
            Action::CastSpell {
                spell: hand,
                payment: [0, 0, 0, 0, 3, 0],
            },
            funding.clone(),
        ),
    );
    g.reject(
        actor,
        rev,
        staged(
            Action::CastSpell {
                spell: hand,
                payment,
            },
            funding[..2].to_vec(),
        ),
    );
    g.act(cast_action.clone());
    g.reject(actor, rev, cast_action);
    let on_stack = g.view(actor);
    let [spell] = on_stack.stack.as_slice() else {
        panic!("expected one spell")
    };
    assert_eq!(spell.controller, actor);
    assert_eq!(on_stack.characteristics[&spell.object].name, MOON);
    assert_ne!(spell.object, hand);
    assert_eq!(on_stack.mana_values[&spell.object], 3);
    assert_eq!(
        on_stack.characteristics[&spell.object].colors,
        [Color::Red].into()
    );
    assert!(
        on_stack.mana[actor.index()]
            .iter()
            .all(|&amount| amount == 0)
    );
    assert_eq!(watch(&on_stack), original);
    let cast_trace = json!({"mana_value": on_stack.mana_values[&spell.object], "mana_paid": payment.iter().sum::<u16>(), "lands": watch(&on_stack)});

    g.pair();
    let resolved = g.view(actor);
    let moon = card(&resolved, actor, Battlefield, MOON).id;
    assert_ne!(moon, spell.object);
    assert!(resolved.stack.is_empty());
    let affected = watch(&resolved);
    assert_eq!(
        affected,
        json!({
            "forest": {"subtypes": ["Forest"], "basic": true},
            "dual": {"subtypes": ["Mountain"], "basic": false},
            "wasteland": {"subtypes": ["Mountain"], "basic": false},
            "wasteland_destroy": false,
        })
    );
    assert_eq!(
        g.game().mana_prompt(actor, dual).unwrap().choices,
        [Mana::Red]
    );
    let (first, entry) = play_land(&mut g, w, actor, true);

    let cleanup = g.view(actor);
    let disenchant = card(&cleanup, actor, Hand, REMOVAL).id;
    let plains = card(&cleanup, actor, Battlefield, "Plains").id;
    let target = Target::Object(moon);
    assert!(g.query_cast(actor, disenchant).targets.contains(&target));
    let payment = [1, 0, 0, 1, 0, 0];
    g.act(staged(
        cast(disenchant.0, target, payment),
        vec![use_mana(plains.0, Mana::White), use_mana(dual.0, Mana::Red)],
    ));
    assert_eq!(watch(&g.view(actor)), affected);
    g.pair();

    let restored = g.view(actor);
    let first_land = card(&restored, actor, Battlefield, &w.land);
    assert_eq!(first_land.id, first);
    assert!(!first_land.tapped);
    assert_ne!(card(&restored, actor, Graveyard, MOON).id, moon);
    assert_eq!(
        land_state(&restored, first),
        json!({"subtypes": w.subtypes, "basic": false})
    );
    assert_eq!(g.game().mana_prompt(actor, first).unwrap().choices, w.mana);
    assert_eq!(watch(&restored), original);
    assert!(restored.stack.is_empty());
    let restored = json!({
        "lands": watch(&restored),
        "first_land": land_state(&restored, first),
        "first_tap_preserved": !first_land.tapped,
        "stack_size": restored.stack.len(),
        "moon_in_graveyard": true,
    });

    next_main(&mut g, opponent);
    assert!(
        priority(&g, opponent)
            .targeted_ability_sources
            .contains(&waste)
    );
    assert_eq!(
        g.game().mana_prompt(opponent, waste).unwrap().choices,
        [Mana::Colorless]
    );
    let (_, next_entry) = play_land(&mut g, w, opponent, false);
    let trace = json!({"cast": cast_trace, "resolved": affected, "entry": entry, "restored": restored, "next_entry": next_entry});

    let active = g.0.game.as_ref().unwrap();
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&recording).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&recording.case, defs).unwrap(), recording);
    assert_eq!(
        recording.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    for checkpoint in &recording.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.state.life, two.state.life);
        assert_eq!(one.stack, two.stack);
        for (own, other) in [(one, two), (two, one)] {
            for hidden in &own.state.own_hand {
                assert_no_private_id(other, hidden.id);
                assert!(!other.mana_values.contains_key(&hidden.id));
            }
        }
    }
    for (variable, bytes) in [
        ("MOON_RECORDINGS", bytes),
        (
            "MOON_PROJECTIONS",
            serde_json::to_vec_pretty(&trace).unwrap(),
        ),
    ] {
        if let Some(dir) = std::env::var_os(variable) {
            std::fs::write(Path::new(&dir).join(format!("{name}.json")), bytes).unwrap();
        }
    }
}

#[test]
fn standard_enchantment_cast_entry_and_restoration_replay_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/blood-moon/windows.json")).unwrap();
    for w in &windows {
        for actor in SEATS {
            run_window(&defs, w, actor);
        }
    }
}
