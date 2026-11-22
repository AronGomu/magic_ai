//! Ordinary Session casts, layered land changes, and strict two-seat replays.
use super::*;
use mtg_core::PublicObject;
use serde_json::{Value, json};
use std::path::Path;

const HARBINGER: &str = "Harbinger of the Seas";
const MOON: &str = "Blood Moon";
const DUAL: &str = "Tropical Island";
const WASTE: &str = "Wasteland";
const VENTS: &str = "Steam Vents";
const INPUT: &str = "fixtures/harbinger-of-the-seas/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    sources: Vec<String>,
}

fn card<'a>(view: &'a View, owner: Player, zone: Zone, name: &str) -> &'a PublicObject {
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|object| object.owner == owner && object.zone == zone && object.card == name)
        .unwrap_or_else(|| panic!("missing {name} in {owner:?} {zone:?}"))
}

fn priority(g: &Fixture<'_>, player: Player) -> PriorityPrompt {
    let Some(Prompt::Priority(prompt)) = g.0.observe_for_payment(player, true).unwrap().prompt
    else {
        panic!("expected priority for {player:?}");
    };
    prompt
}

fn land(view: &View, id: Id, expected: &[&str], basic: bool) -> Value {
    let value = &view.characteristics[&id];
    assert_eq!(value.types, [CardType::Land].into());
    assert_eq!(value.supertypes.contains("Basic"), basic);
    assert!(value.colors.is_empty());
    assert_eq!(
        value.subtypes,
        expected.iter().map(|s| s.to_string()).collect()
    );
    json!({"subtypes": value.subtypes, "basic": value.supertypes.contains("Basic")})
}

fn lands(g: &Fixture<'_>, actor: Player, effect: Option<BasicLandType>) -> Value {
    let view = g.view(actor);
    let forest = card(&view, actor, Battlefield, "Forest").id;
    let dual = card(&view, actor, Battlefield, DUAL).id;
    let waste = card(&view, actor.opponent(), Battlefield, WASTE).id;
    let subtype = effect.map(BasicLandType::subtype);
    let (dual_types, waste_types): (&[_], &[_]) = match subtype.as_ref() {
        Some(subtype) => (std::slice::from_ref(subtype), std::slice::from_ref(subtype)),
        None => (&["Forest", "Island"], &[]),
    };
    let printed = view.characteristics[&waste].abilities.contains("printed");
    assert_eq!(printed, effect.is_none());
    assert_eq!(view.characteristics[&dual].controller, actor);
    assert_eq!(view.characteristics[&waste].controller, actor.opponent());
    json!({
        "forest": land(&view, forest, &["Forest"], true),
        "dual": land(&view, dual, dual_types, false),
        "wasteland": land(&view, waste, waste_types, false),
        "wasteland_destroy": printed,
    })
}

fn sources(view: &View, actor: Player, name: &str) -> Vec<Id> {
    view.state
        .public_objects
        .iter()
        .filter(|c| c.controller == actor && c.zone == Battlefield && c.card == name)
        .map(|c| c.id)
        .collect()
}

fn land_type(source: &str) -> BasicLandType {
    match source {
        HARBINGER => BasicLandType::Island,
        MOON => BasicLandType::Mountain,
        _ => panic!("unknown test source {source}"),
    }
}

fn check_creature(view: &View, id: Id) {
    let creature = &view.characteristics[&id];
    assert_eq!(creature.name, HARBINGER);
    assert_eq!(creature.types, [CardType::Creature].into());
    assert_eq!(creature.colors, [Color::Blue].into());
    assert_eq!(
        creature.subtypes,
        ["Merfolk".into(), "Wizard".into()].into()
    );
    assert!(creature.supertypes.is_empty());
    assert_eq!(creature.stats, Some((2, 2)));
    assert_eq!(view.mana_values[&id], 3);
}

fn cast_source(
    g: &mut Fixture<'_>,
    actor: Player,
    name: &str,
    previous: Option<BasicLandType>,
) -> Value {
    let before = g.view(actor);
    let hand = card(&before, actor, Hand, name).id;
    let forests = sources(&before, actor, "Forest");
    let mountains = sources(&before, actor, "Mountain");
    let menu = priority(g, actor);
    let (action, funding, cost, payment) = if name == HARBINGER {
        check_creature(&before, hand);
        assert!(menu.creature_spells.contains(&hand));
        let Prompt::CreatureCast(prompt) =
            g.0.query_for_payment(g.0.revision, actor, Query::CreatureCast(hand), true)
                .unwrap()
        else {
            panic!("expected a creature cast");
        };
        assert_eq!((prompt.actor, prompt.spell), (actor, hand));
        let islands = sources(&before, actor, "Island");
        let payment = [0, 2, 0, 0, 1, 0];
        let action = Action::CastCreature {
            spell: hand,
            payment,
        };
        let funding = vec![
            use_mana(islands[0].0, Mana::Blue),
            use_mana(islands[1].0, Mana::Blue),
            use_mana(forests[0].0, Mana::Green),
        ];
        let revision = g.0.revision;
        g.reject(
            actor,
            revision,
            staged(action.clone(), funding[..2].to_vec()),
        );
        // Three available mana, with only one blue.
        g.reject(
            actor,
            revision,
            staged(
                Action::CastCreature {
                    spell: hand,
                    payment: [0, 1, 0, 1, 1, 0],
                },
                vec![
                    funding[0].clone(),
                    use_mana(mountains[1].0, Mana::Red),
                    funding[2].clone(),
                ],
            ),
        );
        assert_eq!(
            prompt.cost,
            ManaCost {
                generic: 1,
                required: [0, 2, 0, 0, 0, 0],
                ..Default::default()
            }
        );
        (action, funding, prompt.cost, payment)
    } else {
        assert_eq!(name, MOON);
        assert!(menu.untargeted_spells.contains(&hand));
        let Prompt::SpellCast(prompt) =
            g.0.query_for_payment(g.0.revision, actor, Query::SpellCast(hand), true)
                .unwrap()
        else {
            panic!("expected an enchantment cast");
        };
        let payment = [0, 0, 0, 1, 2, 0];
        (
            Action::CastSpell {
                spell: hand,
                payment,
            },
            vec![
                use_mana(mountains[0].0, Mana::Red),
                use_mana(forests[1].0, Mana::Green),
                use_mana(forests[2].0, Mana::Green),
            ],
            prompt.cost,
            payment,
        )
    };
    let paid = payment.iter().sum::<u16>();
    assert_eq!(paid, cost.generic + cost.required.iter().sum::<u16>());
    let revision = g.0.revision;
    let action = staged(action, funding);
    g.reject(actor.opponent(), revision, action.clone());
    g.act(action.clone());
    g.reject(actor, revision, action);

    let stacked = g.view(actor);
    let [spell] = stacked.stack.as_slice() else {
        panic!("expected one spell");
    };
    assert_eq!(stacked.characteristics[&spell.object].name, name);
    assert_eq!(spell.controller, actor);
    assert_ne!(spell.object, hand);
    assert_eq!(stacked.mana_values[&spell.object], 3);
    assert_eq!(stacked.mana[actor.index()], [0; 6]);
    if name == HARBINGER {
        check_creature(&stacked, spell.object);
    } else if previous.is_none() {
        let waiting = card(&stacked, actor, Hand, HARBINGER).id;
        assert!(!priority(g, actor).creature_spells.contains(&waiting));
        assert!(
            g.0.query_for_payment(g.0.revision, actor, Query::CreatureCast(waiting), true)
                .is_err()
        );
    }
    let on_stack = lands(g, actor, previous);

    g.pass();
    check_wasteland(g, actor.opponent(), previous);
    g.pass();
    let resolved = g.view(actor);
    let permanent = card(&resolved, actor, Battlefield, name);
    assert_eq!(permanent.controller, actor);
    assert_ne!(permanent.id, spell.object);
    assert!(resolved.stack.is_empty());
    if name == HARBINGER {
        check_creature(&resolved, permanent.id);
    }
    json!({
        "spell": name,
        "mana_value": stacked.mana_values[&spell.object],
        "mana_paid": paid,
        "on_stack": on_stack,
        "resolved": lands(g, actor, Some(land_type(name))),
    })
}

fn check_wasteland(g: &Fixture<'_>, owner: Player, effect: Option<BasicLandType>) {
    let waste = card(&g.view(owner), owner, Battlefield, WASTE).id;
    let menu = priority(g, owner);
    assert!(menu.mana_sources.contains(&waste));
    assert_eq!(
        menu.targeted_ability_sources.contains(&waste),
        effect.is_none()
    );
    assert_eq!(
        g.game().mana_prompt(owner, waste).unwrap().choices,
        [effect.map_or(Mana::Colorless, |kind| kind.mana())],
    );
}

fn enter(g: &mut Fixture<'_>, owner: Player, effect: Option<BasicLandType>) -> (Id, Value) {
    let hand = card(&g.view(owner), owner, Hand, VENTS).id;
    assert!(priority(g, owner).lands.contains(&hand));
    let action = Action::PlayLand { land: hand };
    g.reject(owner.opponent(), g.0.revision, action.clone());
    g.act(action);

    let life_offer = if effect.is_none() {
        let Some(Prompt::Replacement(prompt)) = g.0.observe(owner).unwrap().prompt else {
            panic!("expected Steam Vents' life payment");
        };
        assert_eq!(prompt.actor, owner);
        assert!(matches!(
            prompt.event,
            ReplacementEvent::EntryLife { entry_life: 2, .. }
        ));
        let replacement = prompt.effects[0].id;
        assert_eq!(replacement.source, hand);
        assert_eq!(g.view(owner).turn.unwrap().lands_played, 0);
        let pay = Action::ConfirmReplacement {
            effect: replacement,
            accept: true,
        };
        g.reject(owner.opponent(), g.0.revision, pay.clone());
        g.act(pay);
        Some(2)
    } else {
        assert!(matches!(
            g.0.observe(owner).unwrap().prompt,
            Some(Prompt::Priority(_))
        ));
        None
    };

    let view = g.view(owner);
    let vents = card(&view, owner, Battlefield, VENTS);
    assert_ne!(vents.id, hand);
    assert_eq!(vents.controller, owner);
    assert!(!vents.tapped);
    assert_eq!(view.mana_values[&vents.id], 0);
    assert_eq!(view.turn.as_ref().unwrap().lands_played, 1);
    assert_eq!(view.state.life[owner.index()], 20 - life_offer.unwrap_or(0));
    assert!(view.stack.is_empty());
    let (subtypes, mana) = match effect {
        Some(kind) => (vec![kind.subtype()], vec![kind.mana()]),
        None => (vec!["Island", "Mountain"], vec![Mana::Blue, Mana::Red]),
    };
    let prompt = g.game().mana_prompt(owner, vents.id).unwrap();
    assert_eq!(prompt.amount, 1);
    assert_eq!(prompt.choices, mana);
    (
        vents.id,
        json!({
            "life_offer": life_offer,
            "life": view.state.life[owner.index()],
            "tapped": vents.tapped,
            "land": land(&view, vents.id, &subtypes, false),
            "mana_choices": prompt.choices,
        }),
    )
}

fn remove_source(
    g: &mut Fixture<'_>,
    actor: Player,
    name: &str,
    next: Option<BasicLandType>,
    entrant: Id,
) -> Value {
    let before = g.view(actor);
    let target = card(&before, actor, Battlefield, name).id;
    let current = land_type(name);
    let (spell, payment, funding) = if name == HARBINGER {
        let red = sources(&before, actor, "Mountain")[1];
        (BOLT, RED, vec![use_mana(red.0, Mana::Red)])
    } else {
        let plains = card(&before, actor, Battlefield, "Plains").id;
        let dual = card(&before, actor, Battlefield, DUAL).id;
        assert_eq!(
            g.game().mana_prompt(actor, dual).unwrap().choices,
            [Mana::Red]
        );
        (
            "Disenchant",
            [1, 0, 0, 1, 0, 0],
            vec![use_mana(plains.0, Mana::White), use_mana(dual.0, Mana::Red)],
        )
    };
    let hand = card(&before, actor, Hand, spell).id;
    let prompt = g.query_cast(actor, hand);
    assert!(prompt.targets.contains(&Target::Object(target)));
    g.act(staged(
        cast(hand.0, Target::Object(target), payment),
        funding,
    ));
    assert_eq!(g.view(actor).stack.len(), 1);
    assert_eq!(card(&g.view(actor), actor, Battlefield, name).id, target);
    let on_stack = lands(g, actor, Some(current));
    g.pass();
    check_wasteland(g, actor.opponent(), Some(current));
    g.pass();

    let resolved = g.view(actor);
    assert!(resolved.stack.is_empty());
    assert_ne!(card(&resolved, actor, Graveyard, name).id, target);
    let vents = card(&resolved, actor, Battlefield, VENTS);
    assert_eq!(vents.id, entrant);
    assert_eq!(
        vents.tapped,
        card(&before, actor, Battlefield, VENTS).tapped
    );
    let (subtypes, mana) = match next {
        Some(kind) => (vec![kind.subtype()], vec![kind.mana()]),
        None => (vec!["Island", "Mountain"], vec![Mana::Blue, Mana::Red]),
    };
    let post_mana = g.game().mana_prompt(actor, entrant).unwrap().choices;
    assert_eq!(post_mana, mana);
    assert_eq!(resolved.state.life, before.state.life);
    json!({
        "source": name,
        "removed_by": spell,
        "on_stack": on_stack,
        "resolved": lands(g, actor, next),
        "entrant": land(&resolved, entrant, &subtypes, false),
        "entrant_mana_choices": post_mana,
        "entrant_tap_preserved": true,
        "source_in_graveyard": true,
    })
}

fn next_main(g: &mut Fixture<'_>, player: Player) {
    for _ in 0..64 {
        let actor = g.game().decision_actor().unwrap();
        let observation = g.0.observe(actor).unwrap();
        let turn = observation.game.unwrap().turn.unwrap();
        match observation.prompt {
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
    panic!("opponent's next main phase not reached");
}

fn write_evidence(variable: &str, name: &str, bytes: &[u8]) {
    if let Some(output) = std::env::var_os(variable) {
        std::fs::write(Path::new(&output).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn seal(g: &Fixture<'_>, name: &str) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&recording.case.decisions[*index], decision);
    }
    assert_eq!(
        recording.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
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
    let bytes = serde_json::to_vec(&recording).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&recording.case, defs).unwrap(), recording);
    write_evidence("HARBINGER_RECORDINGS", name, &bytes);
}

fn run_window(defs: &Definitions, window: &Window, actor: Player) {
    let other = actor.opponent();
    let name = format!("{}-{actor:?}", window.name);
    let mut objects: Vec<_> = window
        .sources
        .iter()
        .map(|s| object(s, actor, Hand))
        .collect();
    objects.extend([
        object(BOLT, actor, Hand),
        object("Disenchant", actor, Hand),
        object("Island", actor, Battlefield),
        object("Island", actor, Battlefield),
        object("Forest", actor, Battlefield),
        object("Forest", actor, Battlefield),
        object("Forest", actor, Battlefield),
        object("Mountain", actor, Battlefield),
        object("Mountain", actor, Battlefield),
        object("Plains", actor, Battlefield),
        object(DUAL, actor, Battlefield),
        object(WASTE, other, Battlefield),
    ]);
    for player in [actor, other] {
        objects.extend([
            object(VENTS, player, Hand),
            object("Island", player, Library),
            object("Island", player, Library),
        ]);
    }
    let mut g = Fixture::with_source(
        defs,
        actor,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Harbinger of the Seas v1".into(),
            file: INPUT.into(),
            method: name.clone(),
            license: "project".into(),
        },
    );

    let before = lands(&g, actor, None);
    let mut casts = Vec::new();
    let mut effect = None;
    for source in &window.sources {
        casts.push(cast_source(&mut g, actor, source, effect));
        effect = Some(land_type(source));
    }
    let (entrant, first_entry) = enter(&mut g, actor, effect);
    let mut removals = Vec::new();
    for (index, source) in window.sources.iter().enumerate().rev() {
        let next = index
            .checked_sub(1)
            .map(|index| land_type(&window.sources[index]));
        removals.push(remove_source(&mut g, actor, source, next, entrant));
    }
    assert_eq!(lands(&g, actor, None), before);
    next_main(&mut g, other);
    check_wasteland(&g, other, None);
    let (_, restored_entry) = enter(&mut g, other, None);

    seal(&g, &name);
    let projection = json!({
        "before": before,
        "casts": casts,
        "first_entry": first_entry,
        "removals": removals,
        "restored_entry": restored_entry,
    });
    write_evidence(
        "HARBINGER_PROJECTIONS",
        &name,
        &serde_json::to_vec_pretty(&projection).unwrap(),
    );
}

#[test]
fn harbinger_land_entry_and_timestamp_windows_replay_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/harbinger-of-the-seas/windows.json"
    ))
    .unwrap();
    for window in &windows {
        for actor in SEATS {
            run_window(&defs, window, actor);
        }
    }
}

#[test]
fn ordinary_development_bot_funds_harbinger_in_either_seat() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let name = format!("harbinger-bot-{actor:?}");
        let mut g = Fixture::new(
            &defs,
            &name,
            actor,
            [20; 2],
            vec![
                object(HARBINGER, actor, Hand),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
                object("Forest", actor, Battlefield),
                object(WASTE, actor.opponent(), Battlefield),
                object(VENTS, actor.opponent(), Hand),
            ],
        );
        g.bot(&staged(
            Action::CastCreature {
                spell: Id(1),
                payment: [0, 2, 0, 0, 1, 0],
            },
            vec![
                use_mana(2, Mana::Blue),
                use_mana(3, Mana::Blue),
                use_mana(4, Mana::Green),
            ],
        ));
        g.pair();
        let view = g.view(actor);
        check_creature(&view, card(&view, actor, Battlefield, HARBINGER).id);
        let waste = card(&view, actor.opponent(), Battlefield, WASTE).id;
        land(&view, waste, &["Island"], false);
        seal(&g, &name);
    }
}
