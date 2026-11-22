//! The frozen Sheriff through ordinary choices, staged mana and paired replays.
use super::*;
use mtg_core::CounterKind;
use mtg_core::game::{continuous::Duration, layers::Change};
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::Path};

const CARD: &str = "Shoot the Sheriff";
const BEARS: &str = "Grizzly Bears";
const ROGUE: &str = "Dauthi Voidwalker";
const WINGS: &str = "Wings of Velis Vel";
const INVERSION: &str = "Nameless Inversion";
const OUTLAWS: [&str; 5] = ["Assassin", "Mercenary", "Pirate", "Rogue", "Warlock"];
const SEATS: [Player; 2] = [Player::One, Player::Two];
const WINDOWS: &str = "fixtures/shoot-the-sheriff/windows.json";
const ZERO: [u16; 6] = [0; 6];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const ONE_BLACK: [u16; 6] = [0, 0, 1, 0, 0, 0];
const BLUE_BLACK: [u16; 6] = [0, 1, 1, 0, 0, 0];

#[derive(Deserialize)]
struct Window {
    name: String,
    caster: Vec<(String, Zone)>,
    opponent: Vec<(String, Zone)>,
    target: String,
    before: Option<String>,
    before_target: Option<String>,
    response: Option<String>,
    initial_targets: Vec<String>,
    ready_targets: Option<Vec<String>>,
    end_zone: Zone,
    #[serde(default)]
    fixture_only: bool,
}

// These test-only enablers model the characteristics consumed by this
// interaction. The native comparisons use the complete official cards.
fn auxiliary_definitions(defs: &mut Definitions) {
    for (name, types, artifacts, size) in [
        ("Royal Assassin", &["Human", "Assassin"][..], false, 1),
        ("Cateran Persuader", &["Human", "Mercenary"], false, 1),
        ("Fathom Fleet Firebrand", &["Human", "Pirate"], false, 1),
        ("Witch of the Moors", &["Human", "Warlock"], false, 4),
        ("Novice Occultist", &["Human", "Wizard"], false, 1),
        ("Universal Automaton", &OUTLAWS, true, 1),
        ("Changeling Titan", &OUTLAWS, false, 7),
    ] {
        let additional_types = if artifacts {
            [CardType::Artifact].into()
        } else {
            BTreeSet::new()
        };
        defs.insert(
            name.into(),
            Definition::Creature {
                cost: ManaCost::default(),
                additional_types,
                stats: Stats::Fixed {
                    power: size,
                    toughness: size,
                },
                keywords: BTreeSet::new(),
                abilities: CreatureAbilities::default(),
            },
        );
        defs.set_creature_subtypes(name, types.iter().map(|&kind| kind.into()))
            .unwrap();
    }
    defs.insert(
        INVERSION.into(),
        Definition::TargetedSpell {
            cost: ManaCost {
                generic: 1,
                required: ONE_BLACK,
                ..Default::default()
            },
            timing: SpellTiming::Instant,
            effect: Effect::ChangeCharacteristics {
                target_type: Some(CardType::Creature),
                changes: vec![
                    Change::Subtypes {
                        add: BTreeSet::new(),
                        remove: OUTLAWS.map(String::from).into(),
                    },
                    Change::ModifyStats(3, -3),
                ],
                duration: Duration::UntilCleanup,
            },
        },
    );
    defs.insert(
        WINGS.into(),
        Definition::TargetedSpell {
            cost: ManaCost {
                generic: 1,
                required: BLUE,
                ..Default::default()
            },
            timing: SpellTiming::Instant,
            effect: Effect::ChangeCharacteristics {
                target_type: Some(CardType::Creature),
                changes: vec![
                    Change::Subtypes {
                        add: OUTLAWS.map(String::from).into(),
                        remove: BTreeSet::new(),
                    },
                    Change::BaseStats(4, 4),
                    Change::Ability("Flying".into()),
                ],
                duration: Duration::UntilCleanup,
            },
        },
    );
}

fn fixture<'a>(defs: &'a Definitions, a: Player, window: &Window) -> Fixture<'a> {
    let b = a.opponent();
    let objects = [
        object(CARD, a, Hand),
        object("Forest", a, Library),
        object("Mountain", b, Library),
        object("Ponder", b, Hand),
    ]
    .into_iter()
    .chain(
        [(a, &window.caster), (b, &window.opponent)]
            .into_iter()
            .flat_map(|(owner, entries)| {
                entries
                    .iter()
                    .map(move |(card, zone)| object(card, owner, *zone))
            }),
    )
    .collect();
    Fixture::with_source(
        defs,
        a,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Shoot the Sheriff v1".into(),
            file: WINDOWS.into(),
            method: format!("{}-{a:?}", window.name),
            license: "project".into(),
        },
    )
}

fn find(view: &View, card: &str, zone: Zone) -> Id {
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.card == card && o.zone == zone)
        .unwrap_or_else(|| panic!("missing {card} in {zone:?}"))
        .id
}

fn cast_prompt(g: &Fixture<'_>, actor: Player, spell: Id) -> (CastPrompt, Vec<String>) {
    let prompt = g.query_cast(actor, spell);
    assert_eq!(prompt.cost.generic, 1);
    assert_eq!(prompt.cost.required, ONE_BLACK);
    assert_eq!(prompt.target_count, TargetCount::default());
    assert!(prompt.alternative.is_none() && prompt.gift.is_none());
    assert!(!prompt.mana_payable, "the pool is initially empty");
    let view = g.view(actor);
    let mut names = prompt
        .targets
        .iter()
        .map(|target| match target {
            Target::Object(id) => view.characteristics[id].name.clone(),
            Target::Player(_) => panic!("expected only creatures"),
        })
        .collect::<Vec<_>>();
    names.sort_unstable();
    (prompt, names)
}

fn land_funding(g: &Fixture<'_>, actor: Player, lands: &[(&str, Mana)]) -> Vec<ManaUse> {
    let view = g.view(actor);
    lands
        .iter()
        .map(|&(name, mana)| {
            let object = view
                .state
                .public_objects
                .iter()
                .find(|o| {
                    o.card == name && o.zone == Battlefield && o.controller == actor && !o.tapped
                })
                .unwrap_or_else(|| panic!("no untapped {name} for {actor:?}"));
            use_mana(object.id.0, mana)
        })
        .collect()
}

fn payment_preview(
    g: &Fixture<'_>,
    actor: Player,
    spell: Id,
    target: Id,
    abilities: &[ManaUse],
) -> ManaPaymentPrompt {
    let initial = g.game().snapshot().clone();
    let observation = g.0.inspect().unwrap();
    let Prompt::ManaPayment(prompt) =
        g.0.query_for_payment(
            g.0.revision,
            actor,
            Query::ManaPayment {
                action: Box::new(cast(spell.0, Target::Object(target), ZERO)),
                abilities: abilities.to_vec(),
            },
            true,
        )
        .unwrap()
    else {
        panic!("expected a staged payment prompt")
    };
    assert_eq!(g.game().snapshot(), &initial);
    assert_eq!(g.0.inspect().unwrap(), observation);
    prompt
}

fn other_spell(g: &mut Fixture<'_>, actor: Player, spell: &str, target: Id) {
    let mana: &[(&str, Mana)] = match spell {
        "Unable to Scream" => &[("Island", Mana::Blue)],
        "Swords to Plowshares" => &[("Plains", Mana::White)],
        INVERSION => &[("Swamp", Mana::Black), ("Island", Mana::Blue)],
        WINGS => &[("Island", Mana::Blue), ("Forest", Mana::Green)],
        _ => panic!("unknown response or preparation {spell}"),
    };
    let hand = find(&g.view(actor), spell, Hand);
    let funding = land_funding(g, actor, mana);
    let payment = payment_preview(g, actor, hand, target, &funding).available;
    g.act(staged(
        cast(hand.0, Target::Object(target), payment),
        funding,
    ));
    g.pair();
}

fn cast_sheriff(g: &mut Fixture<'_>, actor: Player, hand: Id, target: Id) -> (Id, Value) {
    let other = actor.opponent();
    let funding = land_funding(g, actor, &[("Swamp", Mana::Black), ("Island", Mana::Blue)]);
    let preview = payment_preview(g, actor, hand, target, &funding);
    assert_eq!(preview.actor, actor);
    assert_eq!(preview.available, BLUE_BLACK);
    assert_eq!(
        preview.cost,
        ManaCost {
            generic: 1,
            required: ONE_BLACK,
            ..Default::default()
        }
    );
    let announcement = staged(
        cast(hand.0, Target::Object(target), BLUE_BLACK),
        funding.clone(),
    );
    let rev = g.0.revision;
    g.reject(actor, rev, cast(hand.0, Target::Object(target), BLUE_BLACK));
    g.reject(
        actor,
        rev,
        staged(
            cast(hand.0, Target::Object(target), ONE_BLACK),
            funding.clone(),
        ),
    );
    g.reject(
        actor,
        rev,
        staged(cast(hand.0, Target::Player(other), BLUE_BLACK), funding),
    );
    g.reject(other, rev, announcement.clone());
    if rev > 0 {
        g.reject(actor, rev - 1, announcement.clone());
    }
    g.act(announcement.clone());
    let stack_id = g.top(actor);
    assert_ne!(hand, stack_id);
    g.reject(actor, g.0.revision, announcement);
    let a = g.view(actor);
    let b = g.view(other);
    assert_eq!(a.stack, b.stack);
    for view in [&a, &b] {
        let [spell] = &view.stack[..] else {
            panic!("expected only Sheriff")
        };
        assert_eq!(spell.controller, actor);
        assert!(matches!(
            spell.kind,
            SpellKind::Targeted { target: Target::Object(id), effect: Effect::DestroyNonOutlawCreature }
                if id == target
        ));
        assert_eq!(view.mana_values[&stack_id], 2);
        assert_eq!(
            view.characteristics[&stack_id].types,
            [CardType::Instant].into()
        );
        assert_eq!(
            view.characteristics[&stack_id].colors,
            [Color::Black].into()
        );
        assert!(!view.characteristics.contains_key(&hand));
    }
    for name in ["Swamp", "Island"] {
        assert!(a.state.public_objects.iter().any(|o| {
            o.card == name && o.controller == actor && o.zone == Battlefield && o.tapped
        }));
    }
    assert_eq!(a.mana[actor.index()], ZERO);
    let target = &a.characteristics[&target];
    (
        stack_id,
        json!({
            "target": target.name,
            "controller": if target.controller == actor { "caster" } else { "opponent" },
            "mana_value": a.mana_values[&stack_id],
            "mana_paid": BLUE_BLACK.into_iter().sum::<u16>(),
            "black_paid": BLUE_BLACK[2],
            "stack_size": a.stack.len(),
        }),
    )
}

fn board(g: &Fixture<'_>, a: Player, target: Id) -> Value {
    let view = g.view(a);
    let sides = [a, a.opponent()];
    let cards_in = |zone| {
        sides.map(|owner| {
            let mut cards = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == zone && o.owner == owner)
                .map(|o| o.card.clone())
                .collect::<Vec<_>>();
            cards.sort_unstable();
            cards
        })
    };
    let subject = view
        .characteristics
        .get(&target)
        .filter(|v| v.zone == Battlefield);
    json!({
        "target_present": subject.is_some(),
        "target_outlaw_types": subject.map(|v| OUTLAWS.into_iter().filter(|&t| v.subtypes.contains(t)).collect::<Vec<_>>()),
        "graveyard": cards_in(Graveyard),
        "exile": cards_in(Exile),
        "life": sides.map(|p| view.state.life[p.index()]),
        "stack_size": view.stack.len(),
    })
}

fn write(variable: &str, name: &str, bytes: &[u8]) {
    if let Some(directory) = std::env::var_os(variable) {
        std::fs::write(Path::new(&directory).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>, fixture_only: bool) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let libraries: Vec<_> = record
        .case
        .setup
        .as_ref()
        .unwrap()
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.zone == Library)
        .map(|(i, _)| Id(i as u64 + 1))
        .collect();
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.state.public_objects, two.state.public_objects);
        for (own, other) in [(one, two), (two, one)] {
            for id in libraries
                .iter()
                .copied()
                .chain(other.state.own_hand.iter().map(|o| o.id))
            {
                assert_no_private_id(own, id);
            }
        }
    }
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    let bytes = serde_json::to_vec(&record).unwrap();
    let decoded = serde_json::from_slice(&bytes).unwrap();
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    let directory = if fixture_only {
        "SHERIFF_FIXTURE_RECORDINGS"
    } else {
        "SHERIFF_RECORDINGS"
    };
    write(directory, &record.case.name, &bytes);
}

fn run_window(defs: &Definitions, a: Player, w: &Window) {
    let mut g = fixture(defs, a, w);
    let hand = find(&g.view(a), CARD, Hand);
    let target = find(&g.view(a), &w.target, Battlefield);
    let (_, initial) = cast_prompt(&g, a, hand);
    assert_eq!(initial, w.initial_targets);
    if let Some(before) = &w.before {
        let subject = w
            .before_target
            .as_ref()
            .map_or(target, |name| find(&g.view(a), name, Battlefield));
        other_spell(&mut g, a, before, subject);
    }
    let (prompt, ready) = cast_prompt(&g, a, hand);
    assert_eq!(
        &ready,
        w.ready_targets.as_ref().unwrap_or(&w.initial_targets)
    );
    assert!(prompt.targets.contains(&Target::Object(target)));
    let view = g.view(a);
    let funding = land_funding(&g, a, &[("Swamp", Mana::Black), ("Island", Mana::Blue)]);
    for o in view
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && !prompt.targets.contains(&Target::Object(o.id)))
    {
        let revision = g.0.revision;
        g.reject(
            a,
            revision,
            staged(
                cast(hand.0, Target::Object(o.id), BLUE_BLACK),
                funding.clone(),
            ),
        );
    }
    let (stack, announcement) = cast_sheriff(&mut g, a, hand, target);
    let after_response = w.response.as_ref().map(|response| {
        g.pass();
        other_spell(&mut g, a.opponent(), response, target);
        assert_eq!(g.top(a), stack);
        board(&g, a, target)
    });
    g.pair();
    let after = g.view(a);
    assert!(after.stack.is_empty());
    assert_ne!(
        find(
            &after,
            CARD,
            if w.name == "graveyard-replacement" {
                Exile
            } else {
                Graveyard
            }
        ),
        stack
    );
    let actual = find(&after, &w.target, w.end_zone);
    assert_eq!(actual == target, w.end_zone == Battlefield);
    if w.name == "graveyard-replacement" {
        for id in [actual, find(&after, CARD, Exile)] {
            let exiled = after
                .state
                .public_objects
                .iter()
                .find(|o| o.id == id)
                .unwrap();
            assert_eq!(exiled.counters.get(&CounterKind::Void), Some(&1));
        }
    }
    if w.name == "gains-outlaw-type" {
        assert_eq!(after.characteristics[&target].stats, Some((4, 4)));
        assert_eq!(
            after.characteristics[&target].subtypes,
            OUTLAWS.map(String::from).into()
        );
    }
    let projection = json!({
        "initial_targets": initial,
        "ready_targets": ready,
        "cast": announcement,
        "after_response": after_response,
        "settled": board(&g, a, target),
    });
    write(
        "SHERIFF_PROJECTIONS",
        &format!("{}-{a:?}", w.name),
        &serde_json::to_vec(&projection).unwrap(),
    );
    replay(&g, w.fixture_only);
}

#[test]
fn paired_native_windows_and_replays() {
    let base = mtg_cards::turn_scenario_definitions();
    if let Some(path) = std::env::var_os("SHERIFF_CATALOGUE") {
        std::fs::write(
            path,
            serde_json::to_vec(&base.keys().collect::<Vec<_>>()).unwrap(),
        )
        .unwrap();
    }
    let mut extended = base.clone();
    auxiliary_definitions(&mut extended);
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/shoot-the-sheriff/windows.json"
    ))
    .unwrap();
    for w in &windows {
        let defs = if w.fixture_only { &extended } else { &base };
        for a in SEATS {
            run_window(defs, a, w);
        }
    }
}

#[test]
fn paired_vehicle_becomes_a_legal_target_after_crew() {
    let defs = mtg_cards::turn_scenario_definitions();
    let hearse = "Unlicensed Hearse";
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("sheriff-crewed-vehicle-{actor:?}"),
            actor,
            [20; 2],
            vec![
                object(CARD, actor, Hand),
                object("Swamp", actor, Battlefield),
                object("Island", actor, Battlefield),
                object(hearse, actor, Battlefield),
                object(BEARS, actor, Battlefield),
                object("Forest", other, Graveyard),
                object("Mountain", other, Graveyard),
                object("Ponder", other, Hand),
            ],
        );
        let view = g.view(actor);
        let hand = find(&view, CARD, Hand);
        let vehicle = find(&view, hearse, Battlefield);
        let pilot = find(&view, BEARS, Battlefield);
        let cards = ["Forest", "Mountain"].map(|card| find(&view, card, Graveyard));
        assert_eq!(
            cast_prompt(&g, actor, hand).0.targets,
            [Target::Object(pilot)]
        );
        g.act(Action::ActivateArtifactExileCards {
            source: vehicle,
            cards: cards.into(),
        });
        g.pair();
        g.act(Action::Crew {
            source: vehicle,
            creatures: vec![pilot],
        });
        assert_eq!(
            cast_prompt(&g, actor, hand).0.targets,
            [Target::Object(pilot)]
        );
        g.pair();
        assert_eq!(
            cast_prompt(&g, actor, hand).0.targets,
            [Target::Object(vehicle), Target::Object(pilot)]
        );
        cast_sheriff(&mut g, actor, hand, vehicle);
        g.pair();
        let after = g.view(actor);
        assert_ne!(find(&after, hearse, Graveyard), vehicle);
        find(&after, BEARS, Battlefield);
        replay(&g, false);
    }
}

#[test]
fn paired_bots_fund_a_legal_cast_and_do_not_cast_without_targets() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        for legal in [true, false] {
            let other = actor.opponent();
            let mut objects = vec![
                object(CARD, actor, Hand),
                object("Swamp", actor, Battlefield),
                object("Island", actor, Battlefield),
                object(ROGUE, other, Battlefield),
                object("Forest", actor, Library),
                object("Ponder", other, Hand),
            ];
            if legal {
                objects.push(object(BEARS, other, Battlefield));
            }
            let mut g = Fixture::new(
                &defs,
                &format!(
                    "sheriff-bot-{}-{actor:?}",
                    if legal { "fund" } else { "pass" }
                ),
                other,
                [20; 2],
                objects,
            );
            g.pass();
            let hand = find(&g.view(actor), CARD, Hand);
            let (prompt, _) = cast_prompt(&g, actor, hand);
            if legal {
                let target = find(&g.view(actor), BEARS, Battlefield);
                assert_eq!(prompt.targets, [Target::Object(target)]);
                let abilities =
                    land_funding(&g, actor, &[("Swamp", Mana::Black), ("Island", Mana::Blue)]);
                g.bot(&staged(
                    cast(hand.0, Target::Object(target), BLUE_BLACK),
                    abilities,
                ));
                g.pair();
                find(&g.view(actor), BEARS, Graveyard);
                // The caster is the opponent of the Voidwalker's controller.
                find(&g.view(actor), CARD, Exile);
            } else {
                assert!(prompt.targets.is_empty());
                for mana in
                    land_funding(&g, actor, &[("Swamp", Mana::Black), ("Island", Mana::Blue)])
                {
                    g.bot(&Action::TapLand {
                        source: mana.source,
                        mana: mana.mana,
                    });
                }
                g.bot(&Action::Pass);
                assert_eq!(find(&g.view(actor), CARD, Hand), hand);
                assert!(g.view(actor).stack.is_empty());
            }
            replay(&g, false);
        }
    }
}
