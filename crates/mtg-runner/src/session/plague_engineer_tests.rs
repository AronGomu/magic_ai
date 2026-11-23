//! Paired ordinary Session decisions, cross-engine projections and strict replay.
use super::*;
use mtg_core::PublicObject;
use serde_json::{Value, json};
use std::path::Path;

const ENGINEER: &str = "Plague Engineer";
const DELVER: &str = "Delver of Secrets";
const TAMIYO: &str = "Tamiyo, Inquisitive Student";
const SQUELCHER: &str = "Hexing Squelcher";
const WINDOWS: &str = "fixtures/plague-engineer/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    battlefield: [Vec<String>; 2],
    hands: [Vec<String>; 2],
    casts: Vec<Cast>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cast {
    spell: String,
    mana: Vec<String>,
    choose: Option<String>,
    target: Option<Recipient>,
    #[serde(default)]
    player: usize,
    #[serde(default)]
    hold: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Recipient {
    card: String,
    #[serde(default)]
    player: usize,
    zone: Option<Zone>,
}

fn fixture<'a>(
    defs: &'a Definitions,
    a: Player,
    name: &str,
    source_file: &str,
    mut objects: Vec<SetupObject>,
) -> Fixture<'a> {
    for player in SEATS {
        objects.extend((0..2).map(|_| object("Forest", player, Library)));
    }
    objects.push(object("Ponder", a.opponent(), Hand));
    Fixture::with_source(
        defs,
        a,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Plague Engineer v1".into(),
            file: source_file.into(),
            method: format!("{name}-{a:?}"),
            license: "project".into(),
        },
    )
}

fn found(g: &Fixture<'_>, player: Player, name: &str, zone: Zone) -> Option<PublicObject> {
    let view = g.view(player);
    view.state
        .own_hand
        .into_iter()
        .chain(view.state.public_objects)
        .filter(|o| o.owner == player && o.card == name && o.zone == zone)
        .max_by_key(|o| o.id)
}

fn id(g: &Fixture<'_>, player: Player, name: &str, zone: Zone) -> Id {
    found(g, player, name, zone)
        .unwrap_or_else(|| panic!("missing {name} in {player:?}'s {zone:?}"))
        .id
}

fn board(g: &Fixture<'_>, a: Player) -> Value {
    let seats = [a, a.opponent()];
    let view = g.view(a);
    let sorted = |project: &dyn Fn(&PublicObject, Player) -> Option<String>| {
        seats.map(|seat| {
            let mut cards: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter_map(|card| project(card, seat))
                .collect();
            cards.sort_unstable();
            cards
        })
    };
    json!({
        "creatures": sorted(&|card, seat| {
            if card.zone != Battlefield || card.controller != seat {
                return None;
            }
            let (p, t) = view.characteristics[&card.id].stats?;
            let mut row = format!("{}:{p}/{t}", card.card);
            if let Some(chosen) = &card.chosen_creature_type {
                row.push_str(&format!(":{chosen}"));
            }
            Some(row)
        }),
        "graveyards": sorted(&|card, seat| (card.zone == Graveyard && card.owner == seat)
            .then(|| card.card.clone())),
        "life": seats.map(|seat| view.state.life[seat.index()]),
        "stack_size": view.stack.len(),
    })
}

fn fund(
    g: &Fixture<'_>,
    actor: Player,
    lands: &[&str],
    announce: impl FnOnce([u16; 6]) -> Action,
) -> Action {
    let view = g.view(actor);
    let mut uses: Vec<ManaUse> = vec![];
    let mut available = [0; 6];
    for land in lands {
        let source = view
            .state
            .public_objects
            .iter()
            .find(|o| {
                o.zone == Battlefield
                    && o.controller == actor
                    && !o.tapped
                    && o.card == *land
                    && !uses.iter().any(|used| used.source == o.id)
            })
            .unwrap()
            .id;
        let options = g.game().mana_prompt(actor, source).unwrap().choices;
        let [mana] = options.as_slice() else {
            panic!("expected a single mana ability on {land}");
        };
        available[mana.index()] += 1;
        uses.push(use_mana(source.0, *mana));
    }
    let action = announce(available);
    let before = g.0.inspect().unwrap();
    let Prompt::ManaPayment(funding) =
        g.0.query_for_payment(
            g.0.revision,
            actor,
            Query::ManaPayment {
                action: Box::new(action.clone()),
                abilities: uses.clone(),
            },
            true,
        )
        .unwrap()
    else {
        panic!("expected a staged mana payment");
    };
    assert_eq!(funding.available, available);
    assert_eq!(g.0.inspect().unwrap(), before);
    staged(action, uses)
}

fn play_creature(g: &mut Fixture<'_>, a: Player, card: &str, lands: &[&str]) -> Id {
    let spell = id(g, a, card, Hand);
    g.act(fund(g, a, lands, |payment| Action::CastCreature {
        spell,
        payment,
    }));
    let stack = g.top(a);
    assert_ne!(spell, stack);
    stack
}

fn play_targeted(g: &mut Fixture<'_>, a: Player, card: &str, target: Id, lands: &[&str]) {
    let spell = id(g, a, card, Hand);
    g.act(fund(g, a, lands, |payment| {
        cast(spell.0, Target::Object(target), payment)
    }));
}

fn choose_type(creature_type: &str) -> Action {
    Action::ChooseCreatureType {
        creature_type: creature_type.into(),
    }
}

fn choose_entry(g: &mut Fixture<'_>, actor: Player, source: Id, choice: &str, bot: bool) -> Id {
    let prompt = g.0.observe(actor).unwrap().prompt.unwrap();
    let Prompt::Replacement(p) = prompt else {
        panic!("expected the entry replacement, got {prompt:?}");
    };
    assert!(matches!(
        p.event,
        ReplacementEvent::EntryCreatureType { .. }
    ));
    assert_eq!(p.actor, actor);
    assert_eq!(p.effects.len(), 1);
    assert_eq!(p.effects[0].id.source, source);
    assert_eq!(p.effects[0].source_card, ENGINEER);
    assert!(g.0.observe(actor.opponent()).unwrap().prompt.is_none());
    for viewer in SEATS {
        assert!(!g.view(viewer).state.public_objects.iter().any(|o| {
            o.id == source && (o.zone == Battlefield || o.chosen_creature_type.is_some())
        }));
    }

    let rev = g.0.revision;
    for invalid in ["", "Swamp", "Creature", "Phyrexian Carrier", "Not A Type"] {
        g.reject(actor, rev, choose_type(invalid));
    }
    g.reject(actor, rev, Action::Pass);
    g.reject(
        actor,
        rev,
        Action::ChooseReplacement {
            effect: p.effects[0].id,
        },
    );
    g.reject(actor, rev, Action::ChooseEntryCopy { template: None });
    g.reject(actor.opponent(), rev, choose_type(choice));
    g.reject(actor, rev - 1, choose_type(choice));
    if bot {
        g.bot(&choose_type(choice));
    } else {
        g.act(choose_type(choice));
    }

    let permanent = id(g, actor, ENGINEER, Battlefield);
    assert_ne!(permanent, source);
    for viewer in SEATS {
        let view = g.view(viewer);
        let object = view
            .state
            .public_objects
            .iter()
            .find(|o| o.id == permanent)
            .unwrap();
        assert_eq!(object.chosen_creature_type.as_deref(), Some(choice));
        let value = &view.characteristics[&permanent];
        assert_eq!(value.stats, Some((2, 2)));
        assert_eq!(value.types, [CardType::Creature].into());
        assert_eq!(value.colors, [Color::Black].into());
        assert!(value.subtypes.contains("Phyrexian") && value.subtypes.contains("Carrier"));
        assert!(value.abilities.contains("Deathtouch"));
        assert_eq!(view.mana_values[&permanent], 3);
    }
    permanent
}

fn export(env: &str, name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os(env) {
        std::fs::write(Path::new(&dir).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>, companion: bool) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        for card in &one.state.public_objects {
            assert_eq!(one.characteristics[&card.id], two.characteristics[&card.id]);
        }
        for (own, other) in [(one, two), (two, one)] {
            for hidden in &other.state.own_hand {
                assert_no_private_id(own, hidden.id);
                assert!(!own.mana_values.contains_key(&hidden.id));
            }
        }
    }
    let env = if companion {
        "PLAGUE_COMPANIONS"
    } else {
        "PLAGUE_RECORDINGS"
    };
    export(env, &record.case.name, &bytes);
}

fn check_casts(g: &mut Fixture<'_>, a: Player, window: &Window) -> Vec<Value> {
    let seats = [a, a.opponent()];
    window
        .casts
        .iter()
        .map(|step| {
            let actor = seats[step.player];
            if actor != a {
                g.pass();
            }
            let hand = id(g, actor, &step.spell, Hand);
            assert_no_private_id(&g.view(actor.opponent()), hand);
            let tapped_lands = |view: &View| {
                view.state
                    .public_objects
                    .iter()
                    .filter(|o| {
                        o.zone == Battlefield
                            && o.controller == actor
                            && o.tapped
                            && view.characteristics[&o.id].types.contains(&CardType::Land)
                    })
                    .count()
            };
            let already_tapped = tapped_lands(&g.view(actor));
            let lands: Vec<_> = step.mana.iter().map(String::as_str).collect();
            if let Some(target) = &step.target {
                let target = id(
                    g,
                    seats[target.player],
                    &target.card,
                    target.zone.unwrap_or(Battlefield),
                );
                play_targeted(g, actor, &step.spell, target, &lands);
            } else {
                g.reject(actor, g.0.revision, choose_type("Human"));
                g.reject(
                    actor,
                    g.0.revision,
                    Action::CastCreature {
                        spell: hand,
                        payment: [0; 6],
                    },
                );
                play_creature(g, actor, &step.spell, &lands);
            }

            let stack_id = g.top(a);
            let view = g.view(actor.opponent());
            let current = &view.characteristics[&stack_id];
            assert_ne!(stack_id, hand);
            let slot = view
                .state
                .public_objects
                .iter()
                .find(|o| o.id == stack_id)
                .unwrap();
            assert!(slot.chosen_creature_type.is_none());
            let top = view.stack.last().unwrap();
            assert_eq!(top.controller, actor);
            let targets = usize::from(matches!(top.kind, SpellKind::Targeted { .. }));
            assert_eq!(targets, usize::from(step.target.is_some()));
            let mana_paid = tapped_lands(&view) - already_tapped;
            assert_eq!(mana_paid, lands.len());
            let mut row = json!({
                "spell": {
                    "mana_value": view.mana_values[&stack_id],
                    "mana_paid": mana_paid,
                    "targets": targets,
                    "black": current.colors.contains(&Color::Black),
                    "deathtouch": current.abilities.contains("Deathtouch"),
                    "stats": current.stats,
                },
                "on_stack": board(g, a),
            });
            if !step.hold {
                g.pair();
                if let Some(choice) = &step.choose {
                    assert_eq!(board(g, a)["creatures"], row["on_stack"]["creatures"]);
                    assert_eq!(board(g, a)["graveyards"], row["on_stack"]["graveyards"]);
                    choose_entry(g, actor, stack_id, choice, false);
                }
                assert!(g.view(a).stack.is_empty());
                row["resolved"] = board(g, a);
            }
            row
        })
        .collect()
}

#[test]
fn paired_native_windows() {
    let base = mtg_cards::turn_scenario_definitions();
    let mut with_elf = base.clone();
    with_elf.insert(
        "Defiant Elf".into(),
        Definition::Creature {
            cost: ManaCost {
                required: [0, 0, 0, 0, 1, 0],
                ..Default::default()
            },
            stats: Stats::Fixed {
                power: 1,
                toughness: 1,
            },
            additional_types: Default::default(),
            abilities: CreatureAbilities::default(),
            keywords: [Keyword::Trample].into(),
        },
    );
    with_elf
        .set_creature_subtypes("Defiant Elf", ["Elf".into()])
        .unwrap();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/plague-engineer/windows.json"
    ))
    .unwrap();
    for window in windows {
        let companion = window.name == "original-elf";
        let defs = if companion { &with_elf } else { &base };
        for a in SEATS {
            let mut objects = vec![];
            for (index, player) in [a, a.opponent()].into_iter().enumerate() {
                for (zone, names) in [
                    (Battlefield, &window.battlefield[index]),
                    (Hand, &window.hands[index]),
                ] {
                    objects.extend(names.iter().map(|name| object(name, player, zone)));
                }
            }
            let mut g = fixture(defs, a, &window.name, WINDOWS, objects);
            let initial = board(&g, a);
            let casts = check_casts(&mut g, a, &window);
            match window.name.as_str() {
                "shrink-and-restore" => {
                    assert_eq!(
                        casts[0]["resolved"]["creatures"],
                        json!([
                            ["Delver of Secrets:1/1", "Plague Engineer:2/2:Wizard"],
                            ["Tamiyo, Inquisitive Student:-1/2"]
                        ])
                    );
                    assert_eq!(
                        casts[1]["resolved"]["creatures"][1],
                        json!(["Tamiyo, Inquisitive Student:0/3"])
                    );
                    assert_eq!(
                        casts[1]["resolved"]["graveyards"],
                        json!([[ENGINEER], [DELVER, BOLT]])
                    );
                }
                "cumulative" => {
                    assert_eq!(
                        casts[0]["resolved"]["creatures"][1],
                        json!(["Hexing Squelcher:1/1"])
                    );
                    assert_eq!(
                        casts[1]["resolved"]["creatures"],
                        json!([
                            [
                                "Hexing Squelcher:2/2",
                                "Plague Engineer:2/2:Goblin",
                                "Plague Engineer:2/2:Sorcerer"
                            ],
                            []
                        ])
                    );
                    assert_eq!(casts[1]["resolved"]["graveyards"][1], json!([SQUELCHER]));
                }
                "countered" => {
                    assert_eq!(casts[1]["resolved"]["creatures"], initial["creatures"]);
                    assert_eq!(
                        casts[1]["resolved"]["graveyards"],
                        json!([[ENGINEER], ["Counterspell"]])
                    );
                }
                "original-elf" => {
                    assert_eq!(
                        casts[0]["resolved"]["creatures"],
                        json!([
                            [
                                "Defiant Elf:1/1",
                                "Defiant Elf:1/1",
                                "Plague Engineer:2/2:Elf"
                            ],
                            []
                        ])
                    );
                    assert_eq!(
                        casts[0]["resolved"]["graveyards"][1],
                        json!(["Defiant Elf", "Defiant Elf"])
                    );
                }
                other => panic!("unhandled window {other}"),
            }

            let output = json!({"initial": initial, "casts": casts});
            export(
                "PLAGUE_PROJECTIONS",
                &format!("{}-{a:?}", window.name),
                &serde_json::to_vec(&output).unwrap(),
            );
            replay(&g, companion);
        }
    }
}

fn engineer_objects(a: Player) -> Vec<SetupObject> {
    let mut objects = vec![object(ENGINEER, a, Hand)];
    objects.extend((0..3).map(|_| object("Swamp", a, Battlefield)));
    objects
}

fn next_step(g: &mut Fixture<'_>, turn: u32, step: Step) {
    for _ in 0..80 {
        let actor = g.game().decision_actor().unwrap();
        let view = g.view(actor).turn.unwrap();
        if (view.number, view.step) == (turn, step) {
            return;
        }
        match g.0.observe(actor).unwrap().prompt.unwrap() {
            Prompt::Priority(_) => g.pass(),
            Prompt::Turn(TurnPrompt::Attackers(_)) => {
                g.act(Action::DeclareAttackers { attackers: vec![] })
            }
            other => panic!("unexpected turn decision {other:?}"),
        }
    }
    panic!("did not reach {step:?} in turn {turn}");
}

fn enter(g: &mut Fixture<'_>, a: Player, choice: &str, bot: bool) -> Id {
    let cast = play_creature(g, a, ENGINEER, &["Swamp"; 3]);
    g.pair();
    choose_entry(g, a, cast, choice, bot)
}

#[test]
fn later_entries_and_current_source_controller() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let objects = engineer_objects(a)
            .into_iter()
            .chain([
                object(DELVER, a, Battlefield),
                object(TAMIYO, b, Battlefield),
                object(DELVER, b, Battlefield),
                object(DELVER, b, Hand),
                object("Volatile Stormdrake", b, Hand),
                object("Island", b, Battlefield),
                object("Island", b, Battlefield),
                object("Island", b, Battlefield),
            ])
            .collect();
        let mut g = fixture(&defs, a, "control-and-later-entry", file!(), objects);
        let engineer = enter(&mut g, a, "Wizard", true);
        let tamiyo = id(&g, b, TAMIYO, Battlefield);
        assert_eq!(g.view(a).characteristics[&tamiyo].stats, Some((-1, 2)));
        next_step(&mut g, 2, Step::PrecombatMain);

        play_creature(&mut g, b, DELVER, &["Island"]);
        g.pair();
        assert!(found(&g, b, DELVER, Battlefield).is_none());
        id(&g, b, DELVER, Graveyard);
        assert!(found(&g, a, DELVER, Battlefield).is_some());

        play_creature(&mut g, b, "Volatile Stormdrake", &["Island"; 2]);
        g.pair();
        let Prompt::TriggerTarget(t) = g.0.observe(b).unwrap().prompt.unwrap() else {
            panic!("expected Stormdrake's trigger");
        };
        g.act(Action::ChooseTriggerTarget {
            ability: t.ability.object,
            target: Some(Target::Object(engineer)),
        });
        g.pair();
        g.act(Action::Resolve {
            choice: ResolutionChoice::PayEnergy { pay: true },
        });
        assert_eq!(g.view(a).characteristics[&tamiyo].stats, Some((0, 3)));
        let stolen = found(&g, a, ENGINEER, Battlefield).unwrap();
        assert_eq!((stolen.id, stolen.controller), (engineer, b));
        assert_eq!(stolen.chosen_creature_type.as_deref(), Some("Wizard"));
        assert!(found(&g, a, DELVER, Battlefield).is_none());
        id(&g, a, DELVER, Graveyard);
        replay(&g, false);
    }
}

#[test]
fn current_subtype_source_ability_and_deathtouch() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let objects = engineer_objects(a)
            .into_iter()
            .chain([
                object(TAMIYO, b, Battlefield),
                object("Craw Wurm", b, Battlefield),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
                object("Plains", a, Battlefield),
                object("Plains", a, Battlefield),
                object("Plains", a, Battlefield),
                object("Plains", a, Battlefield),
                object("Disenchant", a, Hand),
                object("Disenchant", a, Hand),
                object("Unable to Scream", a, Hand),
                object("Unable to Scream", a, Hand),
            ])
            .collect();
        let mut g = fixture(&defs, a, "layers-and-deathtouch", file!(), objects);
        let engineer = enter(&mut g, a, "Toy", false);
        let tamiyo = id(&g, b, TAMIYO, Battlefield);
        assert_eq!(g.view(a).characteristics[&tamiyo].stats, Some((0, 3)));
        for (target, stats) in [(tamiyo, (-1, 1)), (engineer, (0, 2))] {
            play_targeted(&mut g, a, "Unable to Scream", target, &["Island"]);
            g.pair();
            let view = g.view(a);
            assert!(view.characteristics[&target].subtypes.contains("Toy"));
            assert_eq!(view.characteristics[&tamiyo].stats, Some(stats));
            assert_eq!(
                view.characteristics[&engineer]
                    .abilities
                    .contains("Deathtouch"),
                target != engineer
            );
        }
        for stats in [(-1, 1), (0, 3)] {
            let aura = id(&g, a, "Unable to Scream", Battlefield);
            play_targeted(&mut g, a, "Disenchant", aura, &["Plains"; 2]);
            g.pair();
            assert_eq!(g.view(a).characteristics[&tamiyo].stats, Some(stats));
            assert!(
                g.view(a).characteristics[&engineer]
                    .abilities
                    .contains("Deathtouch")
            );
        }

        next_step(&mut g, 2, Step::DeclareAttackers);
        let wurm = id(&g, b, "Craw Wurm", Battlefield);
        g.act(Action::DeclareAttackers {
            attackers: vec![wurm],
        });
        g.pair();
        g.act(Action::DeclareBlockers {
            blocks: vec![Block {
                attacker: wurm,
                blocker: engineer,
            }],
        });
        g.pair();
        for actor in [b, a] {
            let Prompt::Turn(TurnPrompt::CombatDamage(p)) =
                g.0.observe(actor).unwrap().prompt.unwrap()
            else {
                panic!("expected combat damage assignment");
            };
            let [source] = p.sources.as_slice() else {
                panic!("expected exactly one combatant per seat");
            };
            assert_eq!(source.power, if actor == a { 2 } else { 6 });
            g.act(Action::AssignCombatDamage {
                assignments: vec![DamageAssignment {
                    source: source.source,
                    damage: vec![DamagePortion {
                        recipient: source.recipients[0],
                        amount: source.power,
                    }],
                }],
            });
        }
        assert!(
            found(&g, a, ENGINEER, Graveyard)
                .unwrap()
                .chosen_creature_type
                .is_none()
        );
        id(&g, b, "Craw Wurm", Graveyard);
        assert_eq!(g.view(a).characteristics[&tamiyo].stats, Some((0, 3)));
        assert_eq!(g.view(a).state.life, [20; 2]);
        replay(&g, false);
    }
}

#[test]
fn copy_gets_its_own_choice_and_recast_forgets_the_old_choice() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let objects = engineer_objects(a)
            .into_iter()
            .chain([
                object("Mockingbird", a, Hand),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
                object("Dryad Arbor", a, Battlefield),
                object(SQUELCHER, b, Battlefield),
                object("Submerge", b, Hand),
                object("Island", b, Battlefield),
            ])
            .collect();
        let mut g = fixture(&defs, a, "copy-and-recast", file!(), objects);
        let engineer = enter(&mut g, a, "Goblin", false);
        let squelcher = id(&g, b, SQUELCHER, Battlefield);
        assert_eq!(g.view(a).characteristics[&squelcher].stats, Some((1, 1)));
        let spell = id(&g, a, "Mockingbird", Hand);
        g.act(fund(&g, a, &["Island"; 3], |payment| {
            Action::CastSpellWithX {
                spell,
                x: 2,
                payment,
            }
        }));
        let mockingbird = g.top(a);
        g.pair();
        assert!(matches!(
            g.0.observe(a).unwrap().prompt,
            Some(Prompt::Replacement(ReplacementPrompt {
                event: ReplacementEvent::EntryCopy { ref entry_copy, .. }, ..
            })) if entry_copy.contains(&engineer)
        ));
        g.act(Action::ChooseEntryCopy {
            template: Some(engineer),
        });
        let copy = choose_entry(&mut g, a, mockingbird, "Elf", false);
        let copied = found(&g, a, ENGINEER, Battlefield).unwrap();
        assert_eq!(copied.uncopied_face.as_deref(), Some("Mockingbird"));
        assert_eq!(copied.permanent_copy.unwrap().template, engineer);
        assert_eq!(g.view(a).characteristics[&squelcher].stats, Some((1, 1)));

        g.pass();
        let submerge = id(&g, b, "Submerge", Hand);
        g.act(alternative(
            submerge.0,
            engineer,
            AlternativePayment::WithoutManaCost,
        ));
        g.pair();
        assert!(found(&g, a, ENGINEER, Battlefield).is_some_and(|o| o.id == copy));
        assert_eq!(g.view(a).characteristics[&squelcher].stats, Some((2, 2)));

        next_step(&mut g, 3, Step::PrecombatMain);
        assert!(
            found(&g, a, ENGINEER, Hand)
                .unwrap()
                .chosen_creature_type
                .is_none()
        );
        let returned = enter(&mut g, a, "Time Lord", false);
        assert_ne!(returned, engineer);
        assert_eq!(g.view(a).characteristics[&squelcher].stats, Some((2, 2)));
        assert_eq!(
            g.view(b)
                .state
                .public_objects
                .iter()
                .find(|o| o.id == copy)
                .unwrap()
                .chosen_creature_type
                .as_deref(),
            Some("Elf")
        );
        replay(&g, false);
    }
}
