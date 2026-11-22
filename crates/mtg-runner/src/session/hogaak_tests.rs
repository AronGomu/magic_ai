//! Frozen Hogaak casting windows through the ordinary seat and replay contracts.
use super::*;
use serde_json::{Value, json};

const HOGAAK: &str = "Hogaak, Arisen Necropolis";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const FLOATING: [u16; 6] = [0, 0, 1, 0, 1, 0];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    origin: Zone,
    convoke: Vec<String>,
    graveyard: Vec<String>,
    delve: Vec<String>,
    taxed: bool,
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    actor: Player,
    mut objects: Vec<SetupObject>,
) -> Fixture<'a> {
    objects.push(object("Brainstorm", actor.opponent(), Hand));
    objects.extend(
        SEATS
            .into_iter()
            .flat_map(|seat| vec![object("Swamp", seat, Library); 3]),
    );
    Fixture::with_source(
        defs,
        actor,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Hogaak windows v1".into(),
            file: file!().into(),
            method: format!("{name}-{actor:?}"),
            license: "project".into(),
        },
    )
}

fn ids(g: &Fixture<'_>, actor: Player, owner: Player, card: &str, zone: Zone) -> Vec<Id> {
    let view = g.view(actor);
    view.state
        .public_objects
        .iter()
        .chain(&view.state.own_hand)
        .filter(|o| o.owner == owner && o.zone == zone && o.card == card)
        .map(|o| o.id)
        .collect()
}

fn id(g: &Fixture<'_>, actor: Player, card: &str, zone: Zone) -> Id {
    let [id] = ids(g, actor, actor, card, zone).try_into().unwrap();
    id
}

fn announce(spell: Id) -> Action {
    Action::CastCreature {
        spell,
        payment: [0; 6],
    }
}

fn preview(
    g: &Fixture<'_>,
    actor: Player,
    spell: Id,
    abilities: Vec<ManaUse>,
) -> ManaPaymentPrompt {
    let revision = g.0.revision;
    let before = g.game().snapshot().clone();
    let query = Query::ManaPayment {
        action: Box::new(announce(spell)),
        abilities,
    };
    assert!(
        g.0.query(revision, actor.opponent(), query.clone())
            .is_err()
    );
    assert!(g.0.query(revision + 1, actor, query.clone()).is_err());
    let Prompt::ManaPayment(prompt) = g.0.query(revision, actor, query).unwrap() else {
        panic!("expected payment query");
    };
    assert_eq!(g.game().snapshot(), &before);
    assert_eq!(g.0.revision, revision);
    assert_eq!(prompt.available, [0; 6]);
    prompt
}

fn published(env: &str, name: &str, data: &impl Serialize) {
    if let Some(dir) = std::env::var_os(env) {
        let path = std::path::PathBuf::from(dir).join(format!("{name}.json"));
        std::fs::write(path, serde_json::to_vec_pretty(data).unwrap()).unwrap();
    }
}

fn replay(g: &Fixture<'_>, projection: Option<Value>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    rules::verify(
        &serde_json::from_slice(&serde_json::to_vec(&record).unwrap()).unwrap(),
        defs,
    )
    .unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        for (owner, opponent) in [(one, two), (two, one)] {
            for hidden in &owner.state.own_hand {
                assert_no_private_id(opponent, hidden.id);
                assert!(!opponent.mana_values.contains_key(&hidden.id));
            }
        }
    }
    published("HOGAAK_RECORDINGS", &record.case.name, &record);
    if let Some(projection) = projection {
        published("HOGAAK_PROJECTIONS", &record.case.name, &projection);
    }
}

fn effects(g: &Fixture<'_>, actor: Player) -> Value {
    let view = g.view(actor);
    let both = |zone: Zone, tapped: bool| {
        [actor, actor.opponent()].map(|owner| {
            let mut names: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| {
                    o.zone == zone
                        && o.owner == owner
                        && (!tapped
                            || o.tapped
                                && view.characteristics[&o.id]
                                    .types
                                    .contains(&CardType::Creature))
                })
                .map(|o| o.card.as_str())
                .collect();
            names.sort_unstable();
            names
        })
    };
    let pool = view.mana[actor.index()];
    json!({
        "tapped": both(Battlefield, true),
        "graveyard": both(Graveyard, false),
        "exile": both(Exile, false),
        "floating_black_green": [pool[Mana::Black.index()], pool[Mana::Green.index()]],
    })
}

#[test]
fn hogaak_paired_ordinary_casts() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/hogaak/windows.json")).unwrap();
    for window in windows {
        for actor in SEATS {
            let other = actor.opponent();
            let mut objects = vec![
                object(HOGAAK, actor, window.origin),
                object("Grizzly Bears", other, Battlefield),
                object("Ponder", other, Graveyard),
                object("Swamp", actor, Battlefield),
                object("Forest", actor, Battlefield),
            ];
            objects.extend(window.convoke.iter().map(|c| object(c, actor, Battlefield)));
            objects.extend(window.graveyard.iter().map(|c| object(c, actor, Graveyard)));
            if window.taxed {
                objects.extend([
                    object("Damping Sphere", other, Battlefield),
                    object("Tormod's Crypt", actor, Hand),
                ]);
            }
            let mut g = fixture(&defs, &window.name, actor, objects);
            if window.taxed {
                g.act(Action::CastSpell {
                    spell: id(&g, actor, "Tormod's Crypt", Hand),
                    payment: [0; 6],
                });
                g.pair();
            }
            for (card, mana) in [("Swamp", Mana::Black), ("Forest", Mana::Green)] {
                g.act(Action::TapLand {
                    source: id(&g, actor, card, Battlefield),
                    mana,
                });
            }
            assert_eq!(g.view(actor).mana[actor.index()], FLOATING);
            let spell = id(&g, actor, HOGAAK, window.origin);
            assert!(
                g.game()
                    .priority_prompt(actor)
                    .unwrap()
                    .creature_spells
                    .contains(&spell)
            );
            let Prompt::CreatureCast(cast) =
                g.0.query(g.0.revision, actor, Query::CreatureCast(spell))
                    .unwrap()
            else {
                panic!("expected normal creature cast");
            };
            let payment = preview(&g, actor, spell, vec![]);
            assert_eq!(cast.cost, payment.cost);
            assert_eq!(payment.cost.generic, 5 + u16::from(window.taxed));
            assert_eq!(payment.cost.hybrid[8], 2);
            let taps: Vec<_> = payment
                .convoke
                .unwrap()
                .candidates
                .into_iter()
                .map(|c| c.creature)
                .collect();
            assert_eq!(taps.len(), window.convoke.len());
            let delve = payment.delve.unwrap();
            assert_eq!(delve.candidates.len(), window.graveyard.len());
            assert!(!delve.candidates.iter().any(|c| c.object == spell));
            let exiles: Vec<_> = window
                .delve
                .iter()
                .map(|c| id(&g, actor, c, Graveyard))
                .collect();
            let action = staged(
                announce(spell)
                    .with_convoke_payment(taps.clone(), exiles.clone())
                    .unwrap(),
                vec![],
            );
            g.reject(other, g.0.revision, action.clone());
            g.reject(actor, g.0.revision + 1, action.clone());
            g.act(action);

            let stack_id = g.top(actor);
            let state = g.view(actor);
            assert_ne!(spell, stack_id);
            assert!(!state.characteristics.contains_key(&spell));
            assert_eq!(state.stack.last().unwrap().controller, actor);
            assert_eq!(state.stack.last().unwrap().kind, SpellKind::Creature);
            assert_eq!(state.mana_values[&stack_id], 7);
            for (index, &old) in exiles.iter().enumerate() {
                assert!(!state.characteristics.contains_key(&old));
                assert_ne!(id(&g, actor, &window.delve[index], Exile), old);
            }
            let mut stacked = effects(&g, actor);
            stacked["mana_value"] = json!(state.mana_values[&stack_id]);
            let mut tapped = window.convoke.clone();
            tapped.sort_unstable();
            let mut exiled = window.delve.clone();
            exiled.sort_unstable();
            assert_eq!(stacked["tapped"], json!([tapped, []]));
            assert_eq!(stacked["exile"], json!([exiled, []]));
            assert_eq!(stacked["floating_black_green"], json!([1, 1]));

            g.pair();
            let entry = id(&g, actor, HOGAAK, Battlefield);
            let state = g.view(actor);
            assert_ne!(entry, stack_id);
            let value = &state.characteristics[&entry];
            let mut resolved = effects(&g, actor);
            let (power, toughness) = value.stats.unwrap();
            assert_eq!((power, toughness), (8, 8));
            assert!(value.abilities.contains("Trample"));
            assert_eq!(value.colors, [Color::Black, Color::Green].into());
            assert!(value.supertypes.contains("Legendary"));
            assert!(value.subtypes.contains("Avatar"));
            resolved["power"] = json!(power);
            resolved["toughness"] = json!(toughness);
            resolved["trample"] = json!(value.abilities.contains("Trample"));
            resolved["legendary"] = json!(value.supertypes.contains("Legendary"));
            resolved["avatar"] = json!(value.subtypes.contains("Avatar"));
            resolved["black_green"] = json!(value.colors == [Color::Black, Color::Green].into());
            replay(
                &g,
                Some(json!({"origin": window.origin, "stack": stacked, "resolved": resolved})),
            );
        }
    }
}

#[test]
fn hogaak_requires_exact_eligible_nonmana_payment_and_timing() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut objects = vec![
            object(HOGAAK, actor, Graveyard),
            object(HOGAAK, other, Graveyard),
            object("Grizzly Bears", actor, Battlefield),
            object("Stitcher's Supplier", actor, Battlefield),
            object("Ornithopter", actor, Battlefield),
            object("Guardian Automaton", actor, Battlefield),
            object("Grizzly Bears", other, Battlefield),
            object("Ponder", other, Graveyard),
            object("Swamp", actor, Battlefield),
            object("Forest", actor, Battlefield),
        ];
        objects.extend((0..6).map(|_| object("Ponder", actor, Graveyard)));
        let mut g = fixture(&defs, "reject-cast", actor, objects);
        let spell = id(&g, actor, HOGAAK, Graveyard);
        for (card, mana) in [("Swamp", Mana::Black), ("Forest", Mana::Green)] {
            g.act(Action::TapLand {
                source: id(&g, actor, card, Battlefield),
                mana,
            });
        }
        let bear = id(&g, actor, "Grizzly Bears", Battlefield);
        let supplier = id(&g, actor, "Stitcher's Supplier", Battlefield);
        let ornithopter = id(&g, actor, "Ornithopter", Battlefield);
        let automaton = id(&g, actor, "Guardian Automaton", Battlefield);
        let enemy = ids(&g, actor, other, "Grizzly Bears", Battlefield)[0];
        let enemy_card = ids(&g, actor, other, "Ponder", Graveyard)[0];
        let enemy_hogaak = ids(&g, actor, other, HOGAAK, Graveyard)[0];
        let delves = ids(&g, actor, actor, "Ponder", Graveyard);
        let legal = delves[..5].to_vec();
        assert!(g.game().creature_cast_prompt(actor, enemy_hogaak).is_err());
        for (creatures, exile) in [
            (vec![bear], legal.clone()),
            (vec![bear, bear], legal.clone()),
            (vec![ornithopter, automaton], legal.clone()),
            (vec![bear, enemy], legal.clone()),
            (vec![bear, supplier], delves.clone()),
            (vec![bear, supplier], vec![legal[0]; 5]),
            (
                vec![bear, supplier],
                [vec![spell], legal[..4].to_vec()].concat(),
            ),
            (
                vec![bear, supplier],
                [vec![enemy_card], legal[..4].to_vec()].concat(),
            ),
            (vec![bear, supplier, ornithopter], legal.clone()),
        ] {
            g.reject(
                actor,
                g.0.revision,
                Action::CastCreatureWithConvoke {
                    spell,
                    creatures,
                    exile,
                },
            );
        }
        g.reject(
            actor,
            g.0.revision,
            Action::CastCreatureWithDelve {
                spell,
                exile: legal.clone(),
                payment: FLOATING,
            },
        );
        g.reject(
            actor,
            g.0.revision,
            Action::CastCreature {
                spell,
                payment: FLOATING,
            },
        );
        g.reject(
            actor,
            g.0.revision,
            Action::CastSpell {
                spell,
                payment: FLOATING,
            },
        );
        g.pass();
        assert!(g.game().creature_cast_prompt(other, enemy_hogaak).is_err());
        g.pass();
        assert_eq!(g.view(actor).turn.unwrap().step, Step::BeginningCombat);
        assert!(g.game().creature_cast_prompt(actor, spell).is_err());
        g.reject(
            actor,
            g.0.revision,
            Action::CastCreatureWithConvoke {
                spell,
                creatures: vec![bear, supplier],
                exile: legal,
            },
        );
    }
}

#[test]
fn hogaak_counter_leaves_costs_paid_and_allows_a_fresh_graveyard_cast() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut objects = vec![
            object(HOGAAK, actor, Hand),
            object("Counterspell", other, Hand),
            object("Island", other, Battlefield),
            object("Island", other, Battlefield),
        ];
        objects.extend((0..4).map(|_| object("Grizzly Bears", actor, Battlefield)));
        objects.extend((0..10).map(|_| object("Ponder", actor, Graveyard)));
        let mut g = fixture(&defs, "counter-and-recast", actor, objects);
        let hand = id(&g, actor, HOGAAK, Hand);
        let creatures = ids(&g, actor, actor, "Grizzly Bears", Battlefield);
        let delves = ids(&g, actor, actor, "Ponder", Graveyard);
        g.act(Action::CastCreatureWithConvoke {
            spell: hand,
            creatures: creatures[..2].to_vec(),
            exile: delves[..5].to_vec(),
        });
        let stack_id = g.top(actor);
        g.pass();
        let counter = id(&g, other, "Counterspell", Hand);
        let mana = ids(&g, other, other, "Island", Battlefield)
            .into_iter()
            .map(|source| ManaUse {
                source,
                mana: Mana::Blue,
            })
            .collect();
        g.act(staged(
            cast(counter.0, Target::Object(stack_id), [0, 2, 0, 0, 0, 0]),
            mana,
        ));
        g.pair();
        assert_eq!(g.game().decision_actor(), Some(actor));
        assert!(g.view(actor).stack.is_empty());
        let graveyard = id(&g, actor, HOGAAK, Graveyard);
        assert_ne!(graveyard, hand);
        assert_ne!(graveyard, stack_id);
        assert_eq!(ids(&g, actor, actor, "Ponder", Exile).len(), 5);
        let fresh = preview(&g, actor, graveyard, vec![]);
        assert_eq!(
            fresh
                .convoke
                .unwrap()
                .candidates
                .iter()
                .map(|c| c.creature)
                .collect::<Vec<_>>(),
            creatures[2..],
        );
        g.reject(
            actor,
            g.0.revision,
            Action::CastCreatureWithConvoke {
                spell: graveyard,
                creatures: creatures[..2].to_vec(),
                exile: delves[5..].to_vec(),
            },
        );
        g.act(Action::CastCreatureWithConvoke {
            spell: graveyard,
            creatures: creatures[2..].to_vec(),
            exile: delves[5..].to_vec(),
        });
        g.pair();
        assert_eq!(ids(&g, actor, actor, "Ponder", Exile).len(), 10);
        assert_eq!(ids(&g, actor, actor, HOGAAK, Battlefield).len(), 1);
        replay(&g, None);
    }
}

#[test]
fn hogaak_respects_cage_then_uses_the_legend_rule_and_trample() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut objects = vec![
            object(HOGAAK, actor, Hand),
            object(HOGAAK, actor, Graveyard),
            object(HOGAAK, actor, Battlefield),
            object("Grafdigger's Cage", other, Battlefield),
            object("Grizzly Bears", other, Battlefield),
            object("Stitcher's Supplier", actor, Battlefield),
            object("Grizzly Bears", actor, Battlefield),
        ];
        objects.extend((0..5).map(|_| object("Island", actor, Graveyard)));
        let mut g = fixture(&defs, "cage-legend-trample", actor, objects);
        let hand = id(&g, actor, HOGAAK, Hand);
        let graveyard = id(&g, actor, HOGAAK, Graveyard);
        let legend = id(&g, actor, HOGAAK, Battlefield);
        let creatures = ["Stitcher's Supplier", "Grizzly Bears"]
            .map(|name| id(&g, actor, name, Battlefield))
            .to_vec();
        let exile = ids(&g, actor, actor, "Island", Graveyard);
        assert_eq!(
            g.game().priority_prompt(actor).unwrap().creature_spells,
            [hand]
        );
        g.reject(
            actor,
            g.0.revision,
            Action::CastCreatureWithConvoke {
                spell: graveyard,
                creatures: creatures.clone(),
                exile: exile.clone(),
            },
        );
        g.act(Action::CastCreatureWithConvoke {
            spell: hand,
            creatures,
            exile,
        });
        g.pair();
        let Some(Prompt::Legend(choice)) = g.0.observe(actor).unwrap().prompt else {
            panic!("expected legend rule");
        };
        assert_eq!(choice.candidates.len(), 2);
        assert!(choice.candidates.contains(&legend));
        g.act(Action::KeepLegend { object: legend });
        assert_eq!(id(&g, actor, HOGAAK, Battlefield), legend);
        g.pair();
        g.pair();
        g.act(Action::DeclareAttackers {
            attackers: vec![legend],
        });
        g.pair();
        let blocker = id(&g, other, "Grizzly Bears", Battlefield);
        g.act(Action::DeclareBlockers {
            blocks: vec![Block {
                blocker,
                attacker: legend,
            }],
        });
        g.pair();
        let damage = |lethal| Action::AssignCombatDamage {
            assignments: vec![DamageAssignment {
                source: legend,
                damage: vec![
                    DamagePortion {
                        recipient: Target::Object(blocker),
                        amount: lethal,
                    },
                    DamagePortion {
                        recipient: Target::Player(other),
                        amount: 8 - lethal,
                    },
                ],
            }],
        };
        g.reject(actor, g.0.revision, damage(1));
        g.act(damage(2));
        g.act(Action::AssignCombatDamage {
            assignments: vec![DamageAssignment {
                source: blocker,
                damage: vec![DamagePortion {
                    recipient: Target::Object(legend),
                    amount: 2,
                }],
            }],
        });
        assert_eq!(g.view(actor).state.life[other.index()], 14);
        assert_eq!(ids(&g, actor, other, "Grizzly Bears", Graveyard).len(), 1);
        replay(&g, None);
    }
}

#[test]
fn hogaak_can_delve_a_staged_sacrifice_and_convokes_a_new_creature() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let mut objects = vec![
            object(HOGAAK, actor, Graveyard),
            object("Grizzly Bears", actor, Battlefield),
            object("Stitcher's Supplier", actor, Battlefield),
            object("Ornithopter", actor, Hand),
            object("Lotus Petal", actor, Battlefield),
            object("Cursed Totem", actor.opponent(), Battlefield),
        ];
        objects.extend((0..3).map(|_| object("Island", actor, Graveyard)));
        let mut g = fixture(&defs, "staged-sacrifice", actor, objects);
        let ornithopter_card = id(&g, actor, "Ornithopter", Hand);
        g.act(announce(ornithopter_card));
        g.pair();
        let ornithopter = id(&g, actor, "Ornithopter", Battlefield);
        let spell = id(&g, actor, HOGAAK, Graveyard);
        let petal = id(&g, actor, "Lotus Petal", Battlefield);
        assert!(g.game().creature_cast_prompt(actor, spell).is_err());
        assert!(
            g.game()
                .creature_cast_prompt_for_payment(actor, spell, true)
                .is_ok()
        );
        let abilities = vec![use_mana(petal.0, Mana::White)];
        let payment = preview(&g, actor, spell, abilities.clone());
        let convoke = payment.convoke.unwrap();
        assert!(
            convoke
                .candidates
                .iter()
                .any(|c| c.creature == ornithopter && c.colors.is_empty())
        );
        let delve = payment.delve.unwrap();
        let petal_exile = delve
            .candidates
            .iter()
            .find(|c| c.card == "Lotus Petal")
            .unwrap()
            .object;
        assert_ne!(petal, petal_exile);
        let chosen = mtg_policy::controlled::choose_convoke_payment(
            &convoke,
            Some(&delve),
            &payment.cost,
            &mut WorkBudget { remaining: 10_000 },
        )
        .unwrap()
        .unwrap();
        let bot_action = staged(
            announce(spell)
                .with_convoke_payment(chosen.creatures, chosen.exile)
                .unwrap(),
            abilities,
        );
        g.bot(&bot_action);
        assert_eq!(g.view(actor).mana[actor.index()], [1, 0, 0, 0, 0, 0]);
        assert_eq!(ids(&g, actor, actor, "Lotus Petal", Exile).len(), 1);
        assert_eq!(
            effects(&g, actor)["tapped"][0],
            json!(["Grizzly Bears", "Ornithopter", "Stitcher's Supplier"])
        );
        g.pair();
        assert_eq!(ids(&g, actor, actor, HOGAAK, Battlefield).len(), 1);
        replay(&g, None);
    }
}
