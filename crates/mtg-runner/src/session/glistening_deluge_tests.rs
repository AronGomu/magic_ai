//! Frozen Glistening Deluge through ordinary casts and strict both-seat replay.
use super::*;
use serde_json::{Value, json};
use std::path::Path;

const CARD: &str = "Glistening Deluge";
const PAINTER: &str = "Painter's Servant";
const ENFORCER: &str = "Myr Enforcer";
const GARGOYLE: &str = "Darksteel Gargoyle";
const BEARS: &str = "Grizzly Bears";
const ZULAPORT: &str = "Zulaport Cutthroat";
const LATE: &str = "Ornithopter";
const COUNTER: &str = "Counterspell";
const HAND: Id = Id(1);
const ZERO: [u16; 6] = [0; 6];
const COST: [u16; 6] = [0, 0, 2, 1, 0, 0];
const SEATS: [Player; 2] = [Player::One, Player::Two];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    lands: Vec<String>,
    battlefield: [Vec<String>; 2],
}

fn companions() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // Prepared characteristics. Only Painter's continuous effect is exercised.
    for (name, generic, required, types, power, toughness) in [
        ("Fusion Elemental", 0, [1, 1, 1, 1, 1, 0], vec![], 8, 8),
        ("Siege Mastodon", 4, [1, 0, 0, 0, 0, 0], vec![], 3, 5),
        (ENFORCER, 7, ZERO, vec![CardType::Artifact], 4, 4),
        (PAINTER, 2, ZERO, vec![CardType::Artifact], 1, 3),
    ] {
        defs.insert(
            name.into(),
            Definition::Creature {
                cost: ManaCost {
                    generic,
                    required,
                    ..Default::default()
                },
                stats: Stats::Fixed { power, toughness },
                additional_types: types.into_iter().collect(),
                keywords: Default::default(),
                abilities: Default::default(),
            },
        );
    }
    defs.set_continuous_effects(
        PAINTER,
        vec![continuous::StaticEffect {
            selection: continuous::Selection::AllObjects,
            changes: vec![layers::Change::AddColors([Color::Green].into())],
        }],
    )
    .unwrap();
    defs
}

fn fixture<'a>(
    defs: &'a Definitions,
    caster: Player,
    name: &str,
    lands: &[String],
    mut extras: Vec<SetupObject>,
) -> Fixture<'a> {
    let opponent = caster.opponent();
    let mut objects = vec![
        object(CARD, caster, Hand),
        object("Ponder", opponent, Hand),
        object("Forest", caster, Library),
        object("Forest", opponent, Library),
    ];
    objects.extend(lands.iter().map(|land| object(land, caster, Battlefield)));
    objects.append(&mut extras);
    Fixture::with_source(
        defs,
        if name == "off-turn" { opponent } else { caster },
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Glistening Deluge v1".into(),
            file: file!().into(),
            method: format!("{name}-{caster:?}"),
            license: "project".into(),
        },
    )
}

fn object_id(g: &Fixture<'_>, owner: Player, card: &str, zone: Zone) -> Id {
    let view = g.view(owner);
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.zone == zone && o.owner == owner && o.card == card)
        .unwrap_or_else(|| panic!("missing {card} owned by {owner:?} in {zone:?}"))
        .id
}

fn mana(g: &Fixture<'_>, actor: Player, names: &[(&str, Mana)]) -> Vec<ManaUse> {
    g.view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && o.controller == actor && !o.tapped)
        .filter_map(|o| {
            names
                .iter()
                .find(|(name, _)| *name == o.card)
                .map(|(_, color)| use_mana(o.id.0, *color))
        })
        .collect()
}

fn query(g: &Fixture<'_>, actor: Player, query: Query) -> Result<Prompt, String> {
    let before = g.0.inspect().unwrap();
    let snapshot = g.game().snapshot().clone();
    let result = g.0.query_for_payment(g.0.revision, actor, query, true);
    assert_eq!(g.0.inspect().unwrap(), before);
    assert_eq!(g.game().snapshot(), &snapshot);
    result
}

fn funding(
    g: &Fixture<'_>,
    caster: Player,
    action: &Action,
    abilities: &[ManaUse],
) -> ManaPaymentPrompt {
    let Prompt::ManaPayment(prompt) = query(
        g,
        caster,
        Query::ManaPayment {
            action: Box::new(action.clone()),
            abilities: abilities.to_vec(),
        },
    )
    .unwrap() else {
        panic!("expected staged funding")
    };
    prompt
}

fn board(g: &Fixture<'_>, caster: Player) -> Value {
    let view = g.view(caster);
    let seats = [caster, caster.opponent()];
    let creatures = seats.map(|player| {
        let mut rows = view
            .creatures
            .iter()
            .filter_map(|creature| {
                let current = &view.characteristics[&creature.object];
                (current.controller == player).then(|| {
                    let name = if current.name == "Soldier Token" {
                        "Soldier"
                    } else {
                        &current.name
                    };
                    let color = if current.colors.contains(&Color::Green)
                        || current.colors.contains(&Color::White)
                    {
                        "GW"
                    } else {
                        "other"
                    };
                    format!(
                        "{name}:{}/{}/{}:{color}",
                        creature.power, creature.toughness, creature.damage
                    )
                })
            })
            .collect::<Vec<_>>();
        rows.sort();
        rows
    });
    let cards = |zone, owner| {
        let mut names = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == zone && o.owner == owner)
            .filter(|o| {
                zone != Battlefield || {
                    let types = &view.characteristics[&o.id].types;
                    !types.contains(&CardType::Creature) && !types.contains(&CardType::Land)
                }
            })
            .map(|o| o.card.as_str())
            .collect::<Vec<_>>();
        names.sort_unstable();
        names
    };
    json!({
        "creatures": creatures,
        "noncreatures": seats.map(|p| cards(Battlefield, p)),
        "graveyards": seats.map(|p| cards(Graveyard, p)),
        "life": seats.map(|p| view.state.life[p.index()]),
        "stack_size": view.stack.len(),
    })
}

fn export(variable: &str, name: &str, data: &[u8]) {
    if let Some(out) = std::env::var_os(variable) {
        std::fs::write(Path::new(&out).join(format!("{name}.json")), data).unwrap();
    }
}

fn replay(g: &Fixture<'_>, stock: bool, projection: Option<&Value>) {
    let defs = g.0.definitions;
    let active = g.0.game.as_ref().unwrap();
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let encoded = serde_json::to_vec(&record).unwrap();
    rules::verify(&serde_json::from_slice(&encoded).unwrap(), defs).unwrap();
    assert_eq!(record, rules::execute(&record.case, defs).unwrap());
    assert!(record.case.random_outcomes.is_empty());
    for (index, decision) in &g.1 {
        assert_eq!(record.case.decisions[*index], *decision);
    }
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        for (viewer, other) in [(one, two), (two, one)] {
            for card in &other.state.own_hand {
                assert_no_private_id(viewer, card.id);
                assert!(!viewer.mana_values.contains_key(&card.id));
            }
        }
    }
    let output = if stock {
        "GLISTENING_RECORDINGS"
    } else {
        "GLISTENING_COMPANION_RECORDINGS"
    };
    export(output, &record.case.name, &encoded);
    if let Some(projection) = projection {
        export(
            "GLISTENING_PROJECTIONS",
            &record.case.name,
            &serde_json::to_vec(projection).unwrap(),
        );
    }
}

fn cleanup(g: &mut Fixture<'_>, caster: Player) {
    let before = board(g, caster);
    let mut saw_end = false;
    for _ in 0..30 {
        let turn = g.view(caster).turn.unwrap();
        if turn.number > 1 {
            assert!(saw_end);
            return;
        }
        if turn.step == Step::End {
            saw_end = true;
            assert_eq!(board(g, caster), before);
        }
        let actor = g.game().decision_actor().unwrap();
        match g.0.observe(actor).unwrap().prompt {
            Some(Prompt::Priority(_)) => g.pass(),
            Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                g.act(Action::DeclareAttackers { attackers: vec![] });
            }
            other => panic!("unexpected cleanup decision {other:?}"),
        }
    }
    panic!("next turn did not start");
}

fn play_window(stock: &Definitions, prepared: &Definitions, caster: Player, window: &Window) {
    let opponent = caster.opponent();
    let name = window.name.as_str();
    let uses_stock = !matches!(name, "mixed-colors" | "painted" | "unpainted");
    let mut extras = [caster, opponent]
        .into_iter()
        .zip(&window.battlefield)
        .flat_map(|(owner, names)| {
            names
                .iter()
                .map(move |name| object(name, owner, Battlefield))
        })
        .collect::<Vec<_>>();
    match name {
        "temporal" => extras.extend([
            object("Raise the Alarm", opponent, Hand),
            object("Plains", opponent, Battlefield),
            object("Plains", opponent, Battlefield),
            object(LATE, caster, Hand),
        ]),
        "painted" => extras.extend([
            object("Unholy Heat", opponent, Hand),
            object("Mountain", opponent, Battlefield),
        ]),
        "unpainted" => extras.extend([
            object("Disenchant", opponent, Hand),
            object("Plains", opponent, Battlefield),
            object("Plains", opponent, Battlefield),
        ]),
        "countered" => extras.extend([
            object(COUNTER, opponent, Hand),
            object("Island", opponent, Battlefield),
            object("Island", opponent, Battlefield),
        ]),
        _ => (),
    }
    let defs = if uses_stock { stock } else { prepared };
    let mut g = fixture(defs, caster, name, &window.lands, extras);
    if name == "off-turn" {
        g.pass();
    }
    let view = g.view(caster);
    let initial = board(&g, caster);
    assert_eq!(view.mana_values[&HAND], 3);
    assert_eq!(
        view.characteristics[&HAND].types,
        [CardType::Sorcery].into()
    );
    let spell_colors = if matches!(name, "painted" | "unpainted") {
        [Color::Black, Color::Green].into()
    } else {
        [Color::Black].into()
    };
    assert_eq!(view.characteristics[&HAND].colors, spell_colors);
    assert!(query(&g, opponent, Query::SpellCast(HAND)).is_err());
    assert!(query(&g, caster, Query::TargetedCast(HAND)).is_err());
    let priority = g.game().priority_prompt_for_payment(caster, true).unwrap();
    assert_eq!(
        priority.untargeted_spells.contains(&HAND),
        name != "off-turn"
    );
    assert!(!priority.spells.contains(&HAND));
    let sources = mana(
        &g,
        caster,
        &[("Swamp", Mana::Black), ("Mountain", Mana::Red)],
    );
    let announced = Action::CastSpell {
        spell: HAND,
        payment: ZERO,
    };
    let action = staged(
        announced.clone().with_mana_allocation(COST).unwrap(),
        sources.clone(),
    );
    let revision = g.0.revision;
    let payable = !matches!(name, "off-turn" | "wrong-colors");
    let mut projection = json!({"initial": {
        "mana_value": view.mana_values[&HAND],
        "black": view.characteristics[&HAND].colors.contains(&Color::Black),
        "sorcery": view.characteristics[&HAND].types.contains(&CardType::Sorcery),
        "mana_payable": payable,
        "state": initial,
    }});
    if name == "off-turn" {
        assert!(query(&g, caster, Query::SpellCast(HAND)).is_err());
        g.reject(caster, revision, action);
    } else {
        let Prompt::SpellCast(prompt) = query(&g, caster, Query::SpellCast(HAND)).unwrap() else {
            panic!("expected a sorcery announcement");
        };
        assert_eq!(
            prompt.cost,
            ManaCost {
                required: [0, 0, 2, 0, 0, 0],
                generic: 1,
                ..Default::default()
            }
        );
        assert_eq!(
            (prompt.actor, prompt.spell, prompt.available),
            (caster, HAND, ZERO)
        );
        assert!(prompt.x.is_none() && prompt.alternative.is_none());
        let funded = funding(&g, caster, &announced, &sources);
        let available = if payable { COST } else { [0, 0, 1, 2, 0, 0] };
        assert_eq!(funded.available, available);
        assert_eq!(funded.cost, prompt.cost);
        assert!(funded.life.is_none());
        g.reject(caster, revision, staged(announced, sources.clone()));
        g.reject(
            caster,
            revision,
            cast(HAND.0, Target::Player(opponent), COST),
        );
        g.reject(
            caster,
            revision,
            Action::CastSpell {
                spell: HAND,
                payment: COST,
            },
        );
        g.reject(opponent, revision, action.clone());
        g.reject(caster, revision + 1, action.clone());
        if !payable {
            g.reject(
                caster,
                revision,
                staged(
                    Action::CastSpell {
                        spell: HAND,
                        payment: available,
                    },
                    sources.clone(),
                ),
            );
        } else {
            g.act(action);
        }
    }
    if !payable {
        assert_eq!(object_id(&g, caster, CARD, Hand), HAND);
        assert_eq!(board(&g, caster), initial);
        projection["resolved"] = board(&g, caster);
        replay(&g, uses_stock, Some(&projection));
        return;
    }
    let view = g.view(caster);
    let [spell] = view.stack.as_slice() else {
        panic!("expected a stack spell")
    };
    let SpellKind::Instructions { x: None, .. } = spell.kind else {
        panic!("expected untargeted instructions")
    };
    assert_eq!(spell.controller, caster);
    assert!(spell.cost_choice.is_none());
    let stack = spell.object;
    assert_ne!(stack, HAND);
    assert_eq!(view.mana, [ZERO; 2]);
    assert!(sources.iter().all(|source| {
        view.state
            .public_objects
            .iter()
            .any(|o| o.id == source.source && o.tapped)
    }));
    let current = board(&g, caster);
    assert_eq!(current["creatures"], initial["creatures"]);
    projection["cast"] = json!({
        "mana_value": view.mana_values[&stack],
        "mana_paid": sources.len(),
        "targets": 0,
        "state": current,
    });

    if matches!(name, "temporal" | "painted" | "unpainted" | "countered") {
        g.pass();
        let response = match name {
            "temporal" => staged(
                Action::CastSpell {
                    spell: object_id(&g, opponent, "Raise the Alarm", Hand),
                    payment: [2, 0, 0, 0, 0, 0],
                },
                mana(&g, opponent, &[("Plains", Mana::White)]),
            ),
            "painted" => staged(
                cast(
                    object_id(&g, opponent, "Unholy Heat", Hand).0,
                    Target::Object(object_id(&g, caster, PAINTER, Battlefield)),
                    RED,
                ),
                mana(&g, opponent, &[("Mountain", Mana::Red)]),
            ),
            "unpainted" => staged(
                cast(
                    object_id(&g, opponent, "Disenchant", Hand).0,
                    Target::Object(object_id(&g, caster, PAINTER, Battlefield)),
                    [2, 0, 0, 0, 0, 0],
                ),
                mana(&g, opponent, &[("Plains", Mana::White)]),
            ),
            "countered" => staged(
                cast(
                    object_id(&g, opponent, COUNTER, Hand).0,
                    Target::Object(stack),
                    [0, 2, 0, 0, 0, 0],
                ),
                mana(&g, opponent, &[("Island", Mana::Blue)]),
            ),
            _ => unreachable!(),
        };
        g.act(response);
        assert_eq!(g.view(caster).stack.len(), 2);
        g.pair();
        if name != "countered" {
            assert_eq!(g.top(caster), stack);
            projection["before_resolution"] = board(&g, caster);
        }
    }
    if name != "countered" {
        g.pair();
    }
    let grave = object_id(&g, caster, CARD, Graveyard);
    assert_ne!(grave, HAND);
    assert_ne!(grave, stack);
    if name == "temporal" {
        let Some(Prompt::Triggers(order)) = g.0.observe(opponent).unwrap().prompt else {
            panic!("expected one death trigger for each creature that died");
        };
        assert_eq!(order.abilities.len(), 4);
        assert!(g.0.observe(caster).unwrap().prompt.is_none());
        g.act(Action::OrderTriggers {
            abilities: order
                .abilities
                .iter()
                .map(|ability| ability.object)
                .collect(),
        });
        assert!(g.view(caster).stack.iter().all(|ability|
            ability.controller == opponent && matches!(
                &ability.kind, SpellKind::TriggeredAbility { source_card, .. } if source_card == ZULAPORT
            )));
        projection["death_triggers"] = board(&g, caster);
        assert_eq!(
            projection["death_triggers"]["creatures"],
            json!([["Craw Wurm:3/1/0:GW"], []])
        );
        assert_eq!(projection["death_triggers"]["life"], json!([20, 20]));
        for _ in 0..4 {
            g.pair();
        }
        assert_eq!(board(&g, caster)["life"], json!([16, 24]));
    }
    let resolved = board(&g, caster);
    match name {
        "mixed-colors" => {
            assert_eq!(
                resolved["creatures"],
                json!([
                    [
                        "Darksteel Gargoyle:2/2/0:other",
                        "Fusion Elemental:5/5/0:GW"
                    ],
                    ["Craw Wurm:3/1/0:GW", "Siege Mastodon:0/2/0:GW"],
                ])
            );
            assert_eq!(resolved["graveyards"], json!([[CARD, BEARS], []]));
        }
        "painted" => {
            assert_eq!(
                projection["before_resolution"]["creatures"][0],
                json!(["Myr Enforcer:4/4/0:GW", "Painter's Servant:1/3/2:GW",])
            );
            assert_eq!(
                resolved["creatures"],
                json!([["Myr Enforcer:1/1/0:other"], []])
            );
            assert_eq!(
                resolved["graveyards"],
                json!([[CARD, PAINTER], [GARGOYLE, "Unholy Heat"]])
            );
        }
        "unpainted" => {
            assert_eq!(
                projection["cast"]["state"]["creatures"][0][0],
                "Myr Enforcer:4/4/0:GW"
            );
            assert_eq!(
                projection["before_resolution"]["creatures"][0][0],
                "Myr Enforcer:4/4/0:other"
            );
            assert_eq!(
                resolved["creatures"],
                json!([
                    ["Myr Enforcer:3/3/0:other"],
                    ["Darksteel Gargoyle:2/2/0:other"]
                ])
            );
            assert_eq!(
                resolved["graveyards"],
                json!([[CARD, PAINTER], ["Disenchant"]])
            );
        }
        "countered" | "empty-board" => assert_eq!(resolved["creatures"], initial["creatures"]),
        "temporal" => {
            assert_eq!(
                projection["before_resolution"]["creatures"][1],
                json!([
                    "Grizzly Bears:2/2/0:GW",
                    "Soldier:1/1/0:GW",
                    "Soldier:1/1/0:GW",
                    "Zulaport Cutthroat:1/1/0:other",
                ])
            );
            assert_eq!(
                resolved["graveyards"],
                json!([[CARD], [BEARS, "Raise the Alarm", ZULAPORT]])
            );
        }
        _ => unreachable!(),
    }
    assert_eq!(resolved["noncreatures"], initial["noncreatures"]);
    assert_eq!(resolved["stack_size"], 0);
    assert!(g.view(caster).resolving.is_none());
    projection["resolved"] = resolved;
    if name == "temporal" {
        let late = object_id(&g, caster, LATE, Hand);
        g.act(Action::CastCreature {
            spell: late,
            payment: ZERO,
        });
        g.pair();
        projection["later"] = board(&g, caster);
        assert_eq!(
            projection["later"]["creatures"],
            json!([["Craw Wurm:3/1/0:GW", "Ornithopter:0/2/0:other"], [],])
        );
        cleanup(&mut g, caster);
        projection["cleanup"] = board(&g, caster);
        assert_eq!(
            projection["cleanup"]["creatures"],
            json!([["Craw Wurm:6/4/0:GW", "Ornithopter:0/2/0:other"], [],])
        );
    }
    replay(&g, uses_stock, Some(&projection));
}

#[test]
fn glistening_deluge_pinned_windows_in_both_seats() {
    let stock = mtg_cards::turn_scenario_definitions();
    let prepared = companions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/glistening-deluge/windows.json"
    ))
    .unwrap();
    for window in &windows {
        for caster in SEATS {
            play_window(&stock, &prepared, caster, window);
        }
    }
}

#[test]
fn glistening_deluge_later_color_and_type_changes_leave_the_snapshots_fixed() {
    let defs = companions();
    let lands = ["Swamp".into(), "Swamp".into(), "Mountain".into()];
    let hearse = "Unlicensed Hearse";
    for caster in SEATS {
        let mut g = fixture(
            &defs,
            caster,
            "late-changes",
            &lands,
            vec![
                object(PAINTER, caster, Hand),
                object(ENFORCER, caster, Battlefield),
                object(hearse, caster, Battlefield),
                object("Forest", caster, Battlefield),
                object("Forest", caster, Battlefield),
                object("Ponder", caster, Graveyard),
                object("Forest", caster, Graveyard),
            ],
        );
        let source = object_id(&g, caster, hearse, Battlefield);
        let pilot = object_id(&g, caster, ENFORCER, Battlefield);
        let cards = ["Ponder", "Forest"].map(|name| object_id(&g, caster, name, Graveyard));
        g.act(Action::ActivateArtifactExileCards {
            source,
            cards: cards.to_vec(),
        });
        g.pair();
        g.act(staged(
            Action::CastSpell {
                spell: HAND,
                payment: COST,
            },
            mana(
                &g,
                caster,
                &[("Swamp", Mana::Black), ("Mountain", Mana::Red)],
            ),
        ));
        g.pair();
        assert_eq!(g.view(caster).characteristics[&pilot].stats, Some((3, 3)));
        assert!(
            !g.view(caster).characteristics[&source]
                .types
                .contains(&CardType::Creature)
        );
        let painter = object_id(&g, caster, PAINTER, Hand);
        g.act(staged(
            Action::CastCreature {
                spell: painter,
                payment: [0, 0, 0, 0, 2, 0],
            },
            mana(&g, caster, &[("Forest", Mana::Green)]),
        ));
        g.pair();
        assert!(
            g.view(caster).characteristics[&pilot]
                .colors
                .contains(&Color::Green)
        );
        assert_eq!(g.view(caster).characteristics[&pilot].stats, Some((3, 3)));
        g.act(Action::Crew {
            source,
            creatures: vec![pilot],
        });
        g.pair();
        assert_eq!(
            board(&g, caster)["creatures"][0],
            json!([
                "Myr Enforcer:3/3/0:GW",
                "Painter's Servant:1/3/0:GW",
                "Unlicensed Hearse:2/2/0:GW",
            ])
        );
        replay(&g, false, None);
    }
}

#[test]
fn glistening_deluge_ordinary_development_bot_casts_from_either_seat() {
    let defs = mtg_cards::turn_scenario_definitions();
    let lands = ["Swamp".into(), "Swamp".into(), "Swamp".into()];
    let black = [0, 0, 3, 0, 0, 0];
    for caster in SEATS {
        let mut g = fixture(
            &defs,
            caster,
            "bot",
            &lands,
            vec![object(BEARS, caster.opponent(), Battlefield)],
        );
        let sources = mana(&g, caster, &[("Swamp", Mana::Black)]);
        g.bot(&staged(
            Action::CastSpell {
                spell: HAND,
                payment: black,
            },
            sources,
        ));
        g.pair();
        assert_eq!(board(&g, caster)["graveyards"], json!([[CARD], [BEARS]]));
        replay(&g, true, None);
    }
}
