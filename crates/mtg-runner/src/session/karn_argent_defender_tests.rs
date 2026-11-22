//! Frozen Karn through priority, battlefield entry and the ordinary Session log.
use super::*;
use mtg_core::PublicObject;
use serde_json::{Value, json};
use std::path::Path;

const KARN: &str = "Karn, Argent Defender";
const WARDEN: &str = "Essence Warden";
const WELLSPRING: &str = "Ichor Wellspring";
const SUPPLIER: &str = "Stitcher's Supplier";
const BEANSTALK: &str = "Up the Beanstalk";
const DRAKE: &str = "Gilded Drake";
const KARAKAS: &str = "Karakas";
const WINDOWS: &str = "fixtures/karn-argent-defender/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const RR: [u16; 6] = [0, 0, 0, 2, 0, 0];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    spell: String,
    lands: Vec<String>,
    removal: Option<String>,
}

fn fixture<'a>(
    defs: &'a Definitions,
    a: Player,
    name: &str,
    file: &str,
    mut objects: Vec<SetupObject>,
) -> Fixture<'a> {
    let b = a.opponent();
    objects.extend([
        object(KARN, a, Hand),
        object(WARDEN, b, Battlefield),
        object("Ponder", b, Hand),
        object("Mountain", a, Battlefield),
        object("Mountain", a, Battlefield),
    ]);
    for _ in 0..8 {
        objects.extend([object("Island", a, Library), object("Forest", b, Library)]);
    }
    Fixture::with_source(
        defs,
        a,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Karn v1".into(),
            file: file.into(),
            method: format!("{name}-{a:?}"),
            license: "project".into(),
        },
    )
}

fn card<'a>(view: &'a View, owner: Player, zone: Zone, name: &str) -> &'a PublicObject {
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.owner == owner && o.zone == zone && o.card == name)
        .unwrap_or_else(|| panic!("missing {name} in {owner:?} {zone:?}"))
}

fn priority(g: &Fixture<'_>, a: Player) -> PriorityPrompt {
    let Some(Prompt::Priority(prompt)) = g.0.observe(a).unwrap().prompt else {
        panic!("expected {a:?} priority");
    };
    prompt
}

fn fund(g: &mut Fixture<'_>, a: Player, lands: &[impl AsRef<str>]) -> [u16; 6] {
    let mut payment = [0; 6];
    for land in lands {
        let land = land.as_ref();
        let view = g.view(a);
        let source = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == land && o.zone == Battlefield && o.controller == a && !o.tapped)
            .unwrap_or_else(|| panic!("no untapped {land} for {a:?}"));
        let Definition::BasicLand { mana } = g.0.definitions[land] else {
            panic!("expected basic land")
        };
        g.act(Action::TapForMana { source: source.id });
        payment[mana.index()] += 1;
    }
    payment
}

fn cast_karn(g: &mut Fixture<'_>, a: Player, bot: bool) -> (Id, Value) {
    let hand = card(&g.view(a), a, Hand, KARN).id;
    assert!(!priority(g, a).creature_spells.contains(&hand));
    assert_eq!(fund(g, a, &["Mountain", "Mountain"]), RR);
    let menu = priority(g, a);
    assert!(menu.creature_spells.contains(&hand));
    assert!(!menu.untargeted_spells.contains(&hand));
    let query = Query::CreatureCast(hand);
    let revision = g.0.revision;
    assert!(g.0.query(revision, a.opponent(), query.clone()).is_err());
    let Prompt::CreatureCast(prompt) = g.0.query(revision, a, query).unwrap() else {
        panic!("expected a creature cast prompt");
    };
    assert_eq!(prompt.actor, a);
    assert_eq!(
        prompt.cost,
        ManaCost {
            generic: 2,
            ..Default::default()
        }
    );
    assert_eq!(prompt.available, RR);
    assert_eq!(prompt.spell, hand);
    assert!(prompt.adventure.is_none() && prompt.x.is_none() && prompt.delve.is_none());
    let action = Action::CastCreature {
        spell: hand,
        payment: RR,
    };
    g.reject(a.opponent(), revision, action.clone());
    g.reject(
        a,
        revision,
        Action::CastCreature {
            spell: hand,
            payment: RED,
        },
    );
    g.reject(
        a,
        revision,
        Action::CastSpell {
            spell: hand,
            payment: RR,
        },
    );
    if bot {
        g.bot(&action);
    } else {
        g.act(action.clone());
    }
    g.reject(a, revision, action);
    g.reject(
        a,
        g.0.revision,
        Action::CastCreature {
            spell: hand,
            payment: RR,
        },
    );
    let view = g.view(a);
    let [spell] = view.stack.as_slice() else {
        panic!("expected one spell");
    };
    assert_eq!(spell.controller, a);
    assert_eq!(spell.kind, SpellKind::Creature);
    assert_ne!(spell.object, hand);
    assert!(view.state.own_hand.iter().all(|o| o.id != hand));
    let mana_paid = 2 - view.mana[a.index()].iter().sum::<u16>();
    assert_eq!(mana_paid, 2);
    let cast = json!({
        "printed": printed(&view, spell.object),
        "mana_paid": mana_paid,
        "targets": 0,
    });
    (spell.object, cast)
}

fn printed(view: &View, id: Id) -> Value {
    let c = &view.characteristics[&id];
    assert_eq!(c.name, KARN);
    assert_eq!(c.types, [CardType::Artifact, CardType::Creature].into());
    assert_eq!(c.supertypes, ["Legendary".into()].into());
    assert_eq!(c.subtypes, ["Golem".into()].into());
    assert_eq!(c.stats, Some((1, 3)));
    assert!(c.colors.is_empty());
    assert_eq!(view.mana_values[&id], 2);
    json!({
        "types": c.types, "supertypes": c.supertypes, "subtypes": c.subtypes,
        "colorless": c.colors.is_empty(), "stats": c.stats,
        "mana_value": view.mana_values[&id],
    })
}

fn stack_triggers(g: &Fixture<'_>, a: Player) -> Vec<String> {
    let mut triggers: Vec<_> = g
        .view(a)
        .stack
        .iter()
        .map(|ability| {
            let SpellKind::TriggeredAbility { source_card, .. } = &ability.kind else {
                panic!("expected a triggered ability");
            };
            let role = if ability.controller == a {
                "caster"
            } else {
                "opponent"
            };
            format!("{role}:{source_card}")
        })
        .collect();
    triggers.sort();
    triggers
}

fn order_triggers(g: &mut Fixture<'_>) {
    while let Some(Prompt::Triggers(prompt)) =
        g.0.observe(g.game().decision_actor().unwrap())
            .unwrap()
            .prompt
    {
        assert!(prompt.abilities.len() > 1);
        g.act(Action::OrderTriggers {
            abilities: prompt.abilities.iter().map(|t| t.object).collect(),
        });
    }
}

fn resolve_triggers(g: &mut Fixture<'_>, a: Player, expected: &[&str]) -> Vec<String> {
    order_triggers(g);
    let triggers = stack_triggers(g, a);
    assert_eq!(triggers, expected);
    for _ in &triggers {
        g.pair();
    }
    assert!(g.view(a).stack.is_empty());
    triggers
}

fn checkpoint(g: &Fixture<'_>, a: Player, probe: &str) -> Value {
    let view = g.view(a);
    assert!(view.stack.is_empty());
    let count = |zone| {
        view.state
            .public_objects
            .iter()
            .filter(|o| o.card == probe && o.owner == a && o.zone == zone)
            .count()
    };
    json!({
        "life": [view.state.life[a.index()], view.state.life[a.opponent().index()]],
        "caster_library": view.state.library_sizes[a.index()],
        "probe_battlefield": count(Battlefield), "probe_graveyard": count(Graveyard),
    })
}

fn enter_probe(g: &mut Fixture<'_>, a: Player, w: &Window) -> Id {
    let before = g.view(a);
    let hand = card(&before, a, Hand, &w.spell).id;
    let payment = fund(g, a, &w.lands);
    let menu = priority(g, a);
    let action = if g.0.definitions[&w.spell]
        .card_types()
        .contains(&CardType::Creature)
    {
        assert!(menu.creature_spells.contains(&hand));
        Action::CastCreature {
            spell: hand,
            payment,
        }
    } else {
        assert!(menu.untargeted_spells.contains(&hand));
        Action::CastSpell {
            spell: hand,
            payment,
        }
    };
    g.act(action);
    let stack = g.top(a);
    g.pair();
    let id = g
        .view(a)
        .state
        .public_objects
        .into_iter()
        .find(|o| {
            o.card == w.spell
                && o.owner == a
                && o.zone == Battlefield
                && !before.characteristics.contains_key(&o.id)
        })
        .expect("new probe permanent")
        .id;
    assert!(id != hand && id != stack && hand != stack);
    id
}

fn targeted(g: &mut Fixture<'_>, a: Player, name: &str, lands: &[&str], target: Id) {
    let spell = card(&g.view(a), a, Hand, name).id;
    let payment = fund(g, a, lands);
    assert!(
        g.query_cast(a, spell)
            .targets
            .contains(&Target::Object(target))
    );
    g.act(cast(spell.0, Target::Object(target), payment));
    g.pair();
}

fn bounce(g: &mut Fixture<'_>, a: Player, karn: Id, probe: Id) -> Value {
    let karakas = card(&g.view(a), a, Battlefield, KARAKAS).id;
    let query = Query::Activation(karakas);
    assert!(
        g.0.query(g.0.revision, a.opponent(), query.clone())
            .is_err()
    );
    let Prompt::Activation(prompt) = g.0.query(g.0.revision, a, query).unwrap() else {
        panic!("expected a Karakas target prompt");
    };
    assert_eq!(prompt.targets, [Target::Object(karn)]);
    g.reject(
        a,
        g.0.revision,
        Action::ActivateLand {
            source: karakas,
            target: Target::Object(probe),
        },
    );
    g.act(Action::ActivateLand {
        source: karakas,
        target: Target::Object(karn),
    });
    let view = g.view(a);
    assert_eq!(card(&view, a, Battlefield, KARN).id, karn);
    assert!(
        matches!(view.stack[0].kind, SpellKind::TargetedAbility { target: Target::Object(id), .. } if id == karn)
    );
    let tapped = card(&view, a, Battlefield, KARAKAS).tapped;
    assert!(tapped);
    g.pair();
    let returned = g.view(a);
    let hand = card(&returned, a, Hand, KARN).id;
    assert_ne!(hand, karn);
    assert!(!g.view(a.opponent()).characteristics.contains_key(&hand));
    assert!(returned.stack.is_empty());
    assert!(returned.state.public_objects.iter().all(|o| o.id != karn));
    json!({"target": KARN, "karakas_tapped": tapped, "karn_returned": true})
}

fn write(variable: &str, name: &str, bytes: &[u8]) {
    if let Some(directory) = std::env::var_os(variable) {
        std::fs::write(Path::new(&directory).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.state.public_objects, two.state.public_objects);
        for (own, other) in [(one, two), (two, one)] {
            for hidden in &other.state.own_hand {
                assert!(!own.characteristics.contains_key(&hidden.id));
                assert!(!own.state.own_hand.iter().any(|o| o.id == hidden.id));
            }
        }
    }
    let bytes = serde_json::to_vec(&record).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    for seat in 0..2 {
        let mut altered = record.clone();
        altered.checkpoints.last_mut().unwrap().observations[seat]
            .state
            .life[seat] += 1;
        assert!(rules::verify(&altered, defs).is_err());
    }
    write("KARN_RECORDINGS", &record.case.name, &bytes);
}

#[test]
fn paired_entry_and_restoration_windows() {
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/karn-argent-defender/windows.json"
    ))
    .unwrap();
    for w in windows {
        let mut defs = mtg_cards::turn_scenario_definitions();
        if w.spell == WELLSPRING {
            // The pinned Ichor Wellspring is used only for its entry clause.
            // Its graveyard clause cannot occur in this window.
            defs.insert(
                WELLSPRING.into(),
                Definition::Artifact {
                    cost: ManaCost {
                        generic: 2,
                        ..Default::default()
                    },
                    static_abilities: Default::default(),
                    enter_triggers: vec![TriggeredAbility {
                        instructions: vec![Instruction::Draw { count: 1 }],
                    }],
                    mana_ability: None,
                    ability: None,
                },
            );
        }
        for a in SEATS {
            let mut objects = vec![
                object(KARAKAS, a, Battlefield),
                object(WARDEN, a, Battlefield),
                object(&w.spell, a, Hand),
                object(&w.spell, a, Hand),
            ];
            for land in &w.lands {
                objects.extend([object(land, a, Battlefield), object(land, a, Battlefield)]);
            }
            if let Some(removal) = &w.removal {
                objects.extend([object(removal, a, Hand), object("Mountain", a, Battlefield)]);
            }
            let mut g = fixture(&defs, a, &w.name, WINDOWS, objects);
            let (stack, cast) = cast_karn(&mut g, a, false);
            g.pair();
            let entered = g.view(a);
            let karn = card(&entered, a, Battlefield, KARN).id;
            assert_ne!(karn, stack);
            assert_eq!(entered.characteristics[&karn].controller, a);
            assert!(entered.characteristics[&karn].abilities.contains("printed"));
            assert!(entered.stack.is_empty());
            assert_eq!(entered.state.life, [20; 2]);
            let resolved =
                json!({"printed": printed(&entered, karn), "state": checkpoint(&g, a, &w.spell)});

            let probe = enter_probe(&mut g, a, &w);
            let under_triggers = resolve_triggers(
                &mut g,
                a,
                if w.spell == BEANSTALK {
                    &["caster:Up the Beanstalk"]
                } else {
                    &[]
                },
            );
            let under = json!({"triggers": under_triggers, "state": checkpoint(&g, a, &w.spell)});
            let mut result = json!({"cast": cast, "resolved": resolved, "under": under});

            if let Some(removal) = &w.removal {
                targeted(&mut g, a, removal, &["Mountain"], probe);
                assert_ne!(card(&g.view(a), a, Graveyard, &w.spell).id, probe);
                let triggers = resolve_triggers(&mut g, a, &["caster:Stitcher's Supplier"]);
                assert_eq!(g.view(a).state.library_sizes[a.index()], 5);
                assert_eq!(card(&g.view(a), a, Battlefield, KARN).id, karn);
                result["death"] =
                    json!({"triggers": triggers, "state": checkpoint(&g, a, &w.spell)});
            }
            result["return"] = bounce(&mut g, a, karn, probe);
            enter_probe(&mut g, a, &w);
            let restored = match w.spell.as_str() {
                SUPPLIER => &[
                    "caster:Essence Warden",
                    "caster:Stitcher's Supplier",
                    "opponent:Essence Warden",
                ][..],
                WELLSPRING => &["caster:Ichor Wellspring"],
                BEANSTALK => &["caster:Up the Beanstalk"],
                _ => panic!("unexpected entry probe"),
            };
            let triggers = resolve_triggers(&mut g, a, restored);
            let view = g.view(a);
            assert_eq!(
                view.state.library_sizes[a.index()],
                if w.spell == SUPPLIER {
                    2
                } else if w.spell == BEANSTALK {
                    6
                } else {
                    7
                }
            );
            assert_eq!(
                view.state.life,
                [if w.spell == SUPPLIER { 21 } else { 20 }; 2]
            );
            result["restored"] =
                json!({"triggers": triggers, "state": checkpoint(&g, a, &w.spell)});
            write(
                "KARN_PROJECTIONS",
                &format!("{}-{a:?}", w.name),
                &serde_json::to_vec(&result).unwrap(),
            );
            replay(&g);
        }
    }
}

#[test]
fn bot_cast_and_opponent_tokens_before_and_after_karn_resolves() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut objects = vec![object(KARN, b, Hand), object(WARDEN, a, Battlefield)];
        for _ in 0..2 {
            objects.push(object("Raise the Alarm", b, Hand));
            objects.extend([
                object("Plains", b, Battlefield),
                object("Plains", b, Battlefield),
            ]);
        }
        let mut g = fixture(&defs, a, "timing-and-tokens", file!(), objects);
        let (karn, _) = cast_karn(&mut g, a, true);
        for i in 1..=2 {
            g.pass();
            assert_eq!(g.game().decision_actor(), Some(b));
            let payment = fund(&mut g, b, &["Plains", "Plains"]);
            let hand = card(&g.view(b), b, Hand, KARN).id;
            assert!(!priority(&g, b).creature_spells.contains(&hand));
            g.reject(
                b,
                g.0.revision,
                Action::CastCreature {
                    spell: hand,
                    payment,
                },
            );
            let alarm = card(&g.view(b), b, Hand, "Raise the Alarm").id;
            g.act(Action::CastSpell {
                spell: alarm,
                payment,
            });
            g.pair();
            assert_eq!(
                g.view(a)
                    .state
                    .public_objects
                    .iter()
                    .filter(|o| o.card == "Soldier Token"
                        && o.controller == b
                        && o.token
                        && o.zone == Battlefield)
                    .count(),
                i * 2
            );
            if i == 1 {
                let Some(Prompt::Triggers(prompt)) = g.0.observe(a).unwrap().prompt else {
                    panic!("two simultaneous creatures enter while Karn is still a spell");
                };
                assert_eq!(prompt.abilities.len(), 2);
                assert_eq!(g.top(a), karn);
                g.reject(
                    a,
                    g.0.revision,
                    Action::OrderTriggers {
                        abilities: vec![prompt.abilities[0].object; 2],
                    },
                );
                order_triggers(&mut g);
                assert_eq!(
                    g.view(a).stack[1..]
                        .iter()
                        .map(|t| t.controller)
                        .collect::<Vec<_>>(),
                    [a, a, b, b]
                );
                for _ in 0..4 {
                    g.pair();
                }
                assert_eq!(g.top(a), karn);
                g.pair();
            }
            assert!(g.view(a).stack.is_empty());
            assert_eq!(g.view(a).state.life, [22; 2]);
            card(&g.view(a), a, Battlefield, KARN);
        }
        replay(&g);
    }
}

#[test]
fn copy_replacement_and_legend_rule_work_and_ability_loss_restores_entry() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = fixture(
            &defs,
            a,
            "copy-and-ability-loss",
            file!(),
            vec![
                object("Mockingbird", a, Hand),
                object("Unable to Scream", a, Hand),
                object("Disenchant", a, Hand),
                object(DRAKE, a, Hand),
                object(DRAKE, a, Hand),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
                object("Plains", a, Battlefield),
                object("Plains", a, Battlefield),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
                object("Island", a, Battlefield),
            ],
        );
        cast_karn(&mut g, a, false);
        g.pair();
        let karn = card(&g.view(a), a, Battlefield, KARN).id;
        let bird = card(&g.view(a), a, Hand, "Mockingbird").id;
        let payment = fund(&mut g, a, &["Island", "Island"]);
        g.act(Action::CastSpellWithX {
            spell: bird,
            x: 1,
            payment,
        });
        g.pair();
        let Some(Prompt::Replacement(prompt)) = g.0.observe(a).unwrap().prompt else {
            panic!("expected the as-enters copy choice with Karn on the battlefield");
        };
        assert!(
            matches!(prompt.event, ReplacementEvent::EntryCopy { entry_copy, maximum_mana_value: Some(2), .. } if entry_copy.contains(&karn))
        );
        g.reject(
            a,
            g.0.revision,
            Action::ChooseEntryCopy {
                template: Some(bird),
            },
        );
        g.act(Action::ChooseEntryCopy {
            template: Some(karn),
        });
        let Some(Prompt::Legend(prompt)) = g.0.observe(a).unwrap().prompt else {
            panic!("same controller must choose a Karn to keep");
        };
        assert_eq!(prompt.name, KARN);
        let [original, copy] = prompt.candidates.as_slice() else {
            panic!("expected two Karns")
        };
        assert_eq!(*original, karn);
        let copy = *copy;
        let view = g.view(a);
        assert!(view.stack.is_empty());
        let copied = &view.characteristics[&copy];
        assert_eq!(copied.subtypes, ["Bird".into(), "Golem".into()].into());
        assert_eq!(
            copied.types,
            [CardType::Artifact, CardType::Creature].into()
        );
        assert_eq!(copied.stats, Some((1, 3)));
        assert!(copied.abilities.contains("Flying"));
        g.reject(
            a.opponent(),
            g.0.revision,
            Action::KeepLegend { object: copy },
        );
        g.act(Action::KeepLegend { object: copy });
        assert_ne!(card(&g.view(a), a, Graveyard, KARN).id, karn);
        resolve_triggers(&mut g, a, &[]);

        targeted(&mut g, a, "Unable to Scream", &["Island"], copy);
        let view = g.view(a);
        let aura = card(&view, a, Battlefield, "Unable to Scream");
        assert_eq!(aura.attached_to, Some(copy));
        let aura_id = aura.id;
        let blanked = &view.characteristics[&copy];
        assert_eq!(
            blanked.types,
            [CardType::Artifact, CardType::Creature].into()
        );
        assert!(blanked.abilities.is_empty());
        assert_eq!(blanked.stats, Some((0, 2)));
        let drake = Window {
            name: "targeted-entry".into(),
            spell: DRAKE.into(),
            lands: vec!["Island".into(); 2],
            removal: None,
        };
        let first_drake = enter_probe(&mut g, a, &drake);
        let warden = card(&g.view(a), b, Battlefield, WARDEN).id;
        let Some(Prompt::TriggerTarget(prompt)) = g.0.observe(a).unwrap().prompt else {
            panic!("expected Drake's targeted entry trigger while Karn has lost its ability");
        };
        assert_eq!(prompt.targets, [Target::Object(warden)]);
        g.reject(
            a,
            g.0.revision,
            Action::ChooseTriggerTarget {
                ability: prompt.ability.object,
                target: Some(Target::Object(copy)),
            },
        );
        g.act(Action::ChooseTriggerTarget {
            ability: prompt.ability.object,
            target: Some(Target::Object(warden)),
        });
        assert_eq!(g.view(a).stack.len(), 2);
        assert_eq!(g.view(a).stack[0].object, prompt.ability.object);
        g.pair();
        g.pair();
        assert_eq!(g.view(a).characteristics[&first_drake].controller, b);
        assert_eq!(g.view(b).characteristics[&warden].controller, a);

        targeted(&mut g, a, "Disenchant", &["Plains", "Plains"], aura_id);
        assert!(
            g.view(a).characteristics[&copy]
                .abilities
                .contains("printed")
        );
        let second_drake = enter_probe(&mut g, a, &drake);
        assert!(matches!(
            g.0.observe(a).unwrap().prompt,
            Some(Prompt::Priority(_))
        ));
        resolve_triggers(&mut g, a, &[]);
        assert_eq!(g.view(a).characteristics[&second_drake].controller, a);
        assert_eq!(g.view(a).state.life[b.index()], 21);
        assert_eq!(g.view(a).state.life[a.index()], 20);
        replay(&g);
    }
}
