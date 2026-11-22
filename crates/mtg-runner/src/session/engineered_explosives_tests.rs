//! Exercise the ordinary Session and verify its replay from both seat orders.
use super::*;
use mtg_core::{CounterKind, PublicObject};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const EXPLOSIVES: &str = "Engineered Explosives";
const INPUT: &str = "fixtures/engineered-explosives/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const EMPTY: [u16; 6] = [0; 6];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const BLACK_TWO: [u16; 6] = [0, 0, 2, 0, 0, 0];

#[derive(Deserialize)]
struct Window {
    name: String,
    x: u16,
    sources: Vec<(String, Mana)>,
    paid: [u16; 6],
    cast_first: Option<String>,
    caster_battlefield: Vec<String>,
    opponent_battlefield: Vec<String>,
    caster_graveyard: Vec<String>,
    opponent_graveyard: Vec<String>,
    #[serde(default)]
    caster_exile: Vec<String>,
    #[serde(default)]
    opponent_exile: Vec<String>,
}

fn prepare<'a>(
    defs: &'a Definitions,
    name: &str,
    actor: Player,
    extra: impl IntoIterator<Item = SetupObject>,
) -> Fixture<'a> {
    let opponent = actor.opponent();
    let mut objects = vec![
        object(EXPLOSIVES, actor, Hand),
        object("Lightning Bolt", opponent, Hand),
        object("Swamp", actor, Battlefield),
        object("Swamp", actor, Battlefield),
        object("Forest", opponent, Battlefield),
    ];
    objects.extend(extra);
    objects.extend([
        object("Swamp", actor, Library),
        object("Plains", opponent, Library),
    ]);
    Fixture::with_source(
        defs,
        actor,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "Engineered Explosives windows v1".into(),
            file: INPUT.into(),
            method: name.into(),
            license: "project".into(),
        },
    )
}

fn permanent(view: &View, name: &str, owner: Player) -> PublicObject {
    view.state
        .public_objects
        .iter()
        .find(|object| object.card == name && object.owner == owner && object.zone == Battlefield)
        .unwrap_or_else(|| panic!("expected {name} on the battlefield for {owner:?}"))
        .clone()
}

fn uses(
    g: &Fixture<'_>,
    actor: Player,
    sources: impl IntoIterator<Item = (String, Mana)>,
) -> Vec<ManaUse> {
    let view = g.view(actor);
    let mut used = BTreeSet::new();
    sources
        .into_iter()
        .map(|(name, mana)| {
            let source = view
                .state
                .public_objects
                .iter()
                .find(|object| {
                    object.card == name
                        && object.controller == actor
                        && object.zone == Battlefield
                        && !object.tapped
                        && !used.contains(&object.id)
                })
                .unwrap()
                .id;
            assert!(used.insert(source));
            ManaUse { source, mana }
        })
        .collect()
}

fn funded(action: &Action, abilities: Vec<ManaUse>, payment: [u16; 6]) -> Action {
    let action = action.clone().with_mana_allocation(payment).unwrap();
    if abilities.is_empty() {
        return action;
    }
    Action::PayWithManaAbilities {
        action: Box::new(action),
        abilities,
    }
}

fn preview(
    g: &Fixture<'_>,
    actor: Player,
    action: &Action,
    sources: &[ManaUse],
) -> ManaPaymentPrompt {
    let before = SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap());
    let snapshot = g.game().snapshot().clone();
    let revision = g.0.revision;
    let query = Query::ManaPayment {
        action: Box::new(action.clone()),
        abilities: sources.to_vec(),
    };
    assert!(
        g.0.query_for_payment(revision, actor.opponent(), query.clone(), true)
            .is_err()
    );
    let Prompt::ManaPayment(payment) = g.0.query_for_payment(revision, actor, query, true).unwrap()
    else {
        panic!("expected staged payment")
    };
    assert_eq!(payment.actor, actor);
    assert_eq!(
        before,
        SEATS.map(|p| g.0.observe_for_payment(p, true).unwrap())
    );
    assert_eq!(&snapshot, g.game().snapshot());
    payment
}

fn role_zones(view: &View, caster: Player) -> Value {
    let names = |zone| {
        [caster, caster.opponent()].map(|owner| {
            let mut names: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == zone && o.owner == owner)
                .map(|o| o.card.as_str())
                .collect();
            names.sort_unstable();
            names
        })
    };
    json!({ "battlefield": names(Battlefield), "graveyard": names(Graveyard), "exile": names(Exile) })
}

fn record(g: &Fixture<'_>, name: &str) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&recording).unwrap();
    assert_eq!(
        serde_json::from_slice::<rules::Recording>(&bytes).unwrap(),
        recording
    );
    rules::verify(&recording, defs).unwrap();
    assert_eq!(rules::execute(&recording.case, defs).unwrap(), recording);
    assert_eq!(
        recording.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    for (index, decision) in &g.1 {
        assert_eq!(&recording.case.decisions[*index], decision);
    }
    if let Some(dir) = std::env::var_os("EXPLOSIVES_RECORDINGS") {
        std::fs::write(
            std::path::PathBuf::from(dir).join(format!("{name}.json")),
            bytes,
        )
        .unwrap();
    }
    recording
}

fn cast(spell: Id, x: u16) -> Action {
    Action::CastSpellWithX {
        spell,
        x,
        payment: EMPTY,
    }
}

fn sacrifice(source: Id) -> Action {
    Action::ActivateSacrifice {
        source,
        sacrifice: source,
        payment: EMPTY,
    }
}

fn charge(object: &PublicObject) -> u16 {
    object
        .counters
        .get(&CounterKind::Charge)
        .copied()
        .unwrap_or(0)
}

fn window(defs: &Definitions, w: &Window, actor: Player) {
    let opponent = actor.opponent();
    let name = format!("{}-{actor:?}", w.name);
    let extra = w
        .sources
        .iter()
        .map(|(card, _)| object(card, actor, Battlefield))
        .chain(
            w.caster_battlefield
                .iter()
                .map(|card| object(card, actor, Battlefield)),
        )
        .chain(
            w.opponent_battlefield
                .iter()
                .map(|card| object(card, opponent, Battlefield)),
        )
        .chain(w.cast_first.iter().map(|card| object(card, actor, Hand)));
    let mut g = prepare(defs, &name, actor, extra);
    if let Some(first) = &w.cast_first {
        let spell = hidden(&g, actor, first);
        g.act(Action::CastSpell {
            spell,
            payment: EMPTY,
        });
        g.pair();
    }
    let hand = hidden(&g, actor, EXPLOSIVES);
    let hidden_bolt = hidden(&g, opponent, "Lightning Bolt");
    let initial = g.view(actor);
    assert_eq!(initial.mana_values[&hand], 0);
    assert_eq!(
        initial.characteristics[&hand].types,
        [CardType::Artifact].into()
    );
    assert!(initial.characteristics[&hand].colors.is_empty());
    assert!(!initial.characteristics.contains_key(&hidden_bolt));
    assert!(!g.view(opponent).mana_values.contains_key(&hand));
    let Some(Prompt::Priority(priority)) = g.0.observe_for_payment(actor, true).unwrap().prompt
    else {
        panic!("expected priority")
    };
    assert!(priority.untargeted_spells.contains(&hand));
    assert!(!priority.spells.contains(&hand));
    let revision = g.0.revision;
    let query = Query::SpellCast(hand);
    assert!(
        g.0.query_for_payment(revision, opponent, query.clone(), true)
            .is_err()
    );
    assert!(
        g.0.query_for_payment(revision.wrapping_sub(1), actor, query.clone(), true)
            .is_err()
    );
    let Prompt::SpellCast(p) = g.0.query_for_payment(revision, actor, query, true).unwrap() else {
        panic!("expected X announcement")
    };
    let announcement = cast(hand, w.x);
    let lands = uses(&g, actor, w.sources.clone());
    let total = w.paid.iter().sum::<u16>();
    if total != 0 {
        let payment = preview(&g, actor, &announcement, &lands);
        assert_eq!(payment.cost, p.x.unwrap().total(&p.cost, w.x).unwrap());
        assert_eq!(payment.cost.generic, total);
        assert_eq!(payment.available, w.paid);
        g.reject(actor, revision, funded(&announcement, lands.clone(), EMPTY));
        let mut invalid = lands.clone();
        invalid.push(lands[0]);
        g.reject(actor, revision, funded(&announcement, invalid, w.paid));
    } else {
        assert!(p.x.unwrap().total(&p.cost, w.x).unwrap().is_zero());
    }
    g.reject(
        actor,
        revision,
        Action::CastSpell {
            spell: hand,
            payment: w.paid,
        },
    );
    g.reject(opponent, revision, announcement.clone());
    let action = funded(&announcement, lands, w.paid);
    g.act(action.clone());
    let after_cast = g.view(actor);
    let [stacked] = after_cast.stack.as_slice() else {
        panic!("expected the spell alone")
    };
    let stack_id = stacked.object;
    assert_ne!(stack_id, hand);
    assert_eq!(stacked.announced_x(), Some(w.x));
    assert_eq!(after_cast.mana_values[&stack_id], u32::from(w.x));
    assert_eq!(stacked.controller, actor);
    assert_eq!(after_cast.mana[actor.index()], EMPTY);
    assert_eq!(g.view(opponent).stack, after_cast.stack);
    assert_eq!(
        g.view(opponent).mana_values[&stack_id],
        after_cast.mana_values[&stack_id]
    );
    let expected_colors: BTreeSet<_> = Color::ALL
        .into_iter()
        .filter(|&color| w.paid[Mana::from(color).index()] != 0)
        .collect();
    assert_eq!(
        stacked.kind,
        SpellKind::VariableArtifact {
            x: w.x,
            colors_spent: expected_colors.clone()
        }
    );
    let mut projection = json!({
        "cast": {
            "x": stacked.announced_x(),
            "mana_value": after_cast.mana_values[&stack_id],
            "mana_paid": total,
            "life": after_cast.state.life[actor.index()],
            "zones": role_zones(&after_cast, actor),
        }
    });
    g.pair();
    let entered = g.view(actor);
    let source = permanent(&entered, EXPLOSIVES, actor);
    assert_ne!(source.id, stack_id);
    assert_eq!(charge(&source), expected_colors.len() as u16);
    assert_eq!(entered.mana_values[&source.id], 0);
    assert_eq!(source, permanent(&g.view(opponent), EXPLOSIVES, actor));
    projection["entry"] = json!({
        "charge": charge(&source), "mana_value": entered.mana_values[&source.id],
        "tapped": source.tapped, "zones": role_zones(&entered, actor)
    });

    let revision = g.0.revision;
    let query = Query::SacrificeActivation(source.id);
    let Prompt::SacrificeActivation(p) =
        g.0.query_for_payment(revision, actor, query.clone(), true)
            .unwrap()
    else {
        panic!("expected sacrifice announcement")
    };
    assert_eq!(p.candidates, [source.id]);
    assert_eq!(p.cost.generic, 2);
    assert!(
        g.0.query_for_payment(revision, opponent, query, true)
            .is_err()
    );
    for id in [hidden_bolt, Id(u64::MAX)] {
        assert_eq!(
            g.0.query_for_payment(revision, actor, Query::SacrificeActivation(id), true),
            Err(Error::IllegalObject.to_string())
        );
    }
    let ability = sacrifice(source.id);
    let lands = uses(
        &g,
        actor,
        [("Swamp".into(), Mana::Black), ("Swamp".into(), Mana::Black)],
    );
    let payment = preview(&g, actor, &ability, &lands);
    assert_eq!(payment.cost, p.cost);
    assert_eq!(payment.available, BLACK_TWO);
    let other_permanent = permanent(&entered, "Swamp", actor).id;
    g.reject(
        actor,
        revision,
        funded(
            &Action::ActivateSacrifice {
                source: source.id,
                sacrifice: other_permanent,
                payment: EMPTY,
            },
            lands.clone(),
            BLACK_TWO,
        ),
    );
    g.reject(actor, revision, funded(&ability, lands.clone(), BLUE));
    let activate = funded(&ability, lands, BLACK_TWO);
    g.act(activate.clone());
    let after_activation = g.view(actor);
    let [item] = after_activation.stack.as_slice() else {
        panic!("expected the ability alone")
    };
    let SpellKind::Ability {
        source: sacrificed,
        instructions,
        ..
    } = &item.kind
    else {
        panic!("expected an untargeted ability")
    };
    assert_eq!(*sacrificed, source.id);
    assert_eq!(
        *instructions,
        [
            Instruction::DestroyNonlandsWithManaValueEqualToSourceCounters {
                counter: CounterKind::Charge,
                last_known: Some(charge(&source))
            }
        ]
    );
    assert!(!after_activation.mana_values.contains_key(&source.id));
    assert!(
        after_activation
            .state
            .public_objects
            .iter()
            .all(|object| object.id != source.id)
    );
    assert_eq!(g.view(opponent).stack, after_activation.stack);
    g.reject(actor, g.0.revision, activate.clone());
    projection["activation"] = json!({
        "targets": 0, "stack_size": after_activation.stack.len(), "zones": role_zones(&after_activation, actor)
    });
    g.pair();
    let result = g.view(actor);
    assert!(result.stack.is_empty());
    let zones = role_zones(&result, actor);
    assert_eq!(
        zones["graveyard"],
        json!([w.caster_graveyard, w.opponent_graveyard])
    );
    assert_eq!(zones["exile"], json!([w.caster_exile, w.opponent_exile]));
    assert_eq!(zones, role_zones(&g.view(opponent), actor));
    assert!(
        zones["battlefield"][1]
            .as_array()
            .unwrap()
            .contains(&json!("Forest"))
    );
    projection["final"] = zones;
    let mut forged = record(&g, &name);
    let decision = forged
        .case
        .decisions
        .iter_mut()
        .find(|d| d.action == activate)
        .unwrap();
    let Action::PayWithManaAbilities { action, .. } = &mut decision.action else {
        unreachable!()
    };
    let Action::ActivateSacrifice { sacrifice, .. } = action.as_mut() else {
        unreachable!()
    };
    *sacrifice = other_permanent;
    assert!(rules::verify(&forged, defs).is_err());
    if let Some(dir) = std::env::var_os("EXPLOSIVES_PROJECTIONS") {
        std::fs::write(
            std::path::PathBuf::from(dir).join(format!("{name}.json")),
            serde_json::to_vec(&projection).unwrap(),
        )
        .unwrap();
    }
}

fn hidden(g: &Fixture<'_>, actor: Player, name: &str) -> Id {
    g.view(actor)
        .state
        .own_hand
        .into_iter()
        .find(|object| object.card == name)
        .unwrap()
        .id
}

#[test]
fn ordinary_session_and_replay_cover_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/engineered-explosives/windows.json"
    ))
    .unwrap();
    for actor in SEATS {
        for w in &windows {
            window(&defs, w, actor);
        }
    }
}

#[test]
fn unspent_color_and_countered_activation_stay_independent_of_the_source() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let opponent = actor.opponent();
        let name = format!("unspent-and-stifle-{actor:?}");
        let mut g = prepare(
            &defs,
            &name,
            actor,
            [
                object("Island", actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object("Island", opponent, Battlefield),
                object("Delver of Secrets", opponent, Battlefield),
                object("Stifle", opponent, Hand),
            ],
        );
        let lands = uses(
            &g,
            actor,
            [
                ("Island".into(), Mana::Blue),
                ("Mountain".into(), Mana::Red),
            ],
        );
        let spell = hidden(&g, actor, EXPLOSIVES);
        let announcement = cast(spell, 1);
        assert_eq!(
            preview(&g, actor, &announcement, &lands).available,
            [0, 1, 0, 1, 0, 0]
        );
        g.act(funded(&announcement, lands, BLUE));
        assert_eq!(g.view(actor).mana[actor.index()], [0, 0, 0, 1, 0, 0]);
        g.pair();
        let source = permanent(&g.view(actor), EXPLOSIVES, actor);
        assert_eq!(charge(&source), 1);
        let lands = uses(
            &g,
            actor,
            [("Swamp".into(), Mana::Black), ("Swamp".into(), Mana::Black)],
        );
        g.act(funded(&sacrifice(source.id), lands, BLACK_TWO));
        let activation = g.top(actor);
        g.pass();
        let stifle = hidden(&g, opponent, "Stifle");
        let lands = uses(&g, opponent, [("Island".into(), Mana::Blue)]);
        let response = Action::Cast {
            spell: stifle,
            target: Target::Object(activation),
            payment: BLUE,
        };
        g.act(funded(&response, lands, BLUE));
        g.pair();
        let settled = g.view(actor);
        assert!(settled.stack.is_empty());
        assert_eq!(
            role_zones(&settled, actor)["graveyard"],
            json!([[EXPLOSIVES], ["Stifle"]])
        );
        permanent(&settled, "Delver of Secrets", opponent);
        record(&g, &name);
    }
}

#[test]
fn counterbalance_sees_announced_x_and_null_rod_blocks_the_activated_ability() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let opponent = actor.opponent();
        let name = format!("counterbalance-and-null-rod-{actor:?}");
        let mut g = prepare(
            &defs,
            &name,
            actor,
            [
                object(EXPLOSIVES, actor, Hand),
                object("Ancient Tomb", actor, Battlefield),
                object("Null Rod", opponent, Battlefield),
                object("Counterbalance", opponent, Battlefield),
                object("Grizzly Bears", opponent, Library),
            ],
        );
        let lands = uses(&g, actor, [("Ancient Tomb".into(), Mana::Colorless)]);
        g.act(funded(
            &cast(hidden(&g, actor, EXPLOSIVES), 2),
            lands,
            [0, 0, 0, 0, 0, 2],
        ));
        let target = g.view(actor).stack[0].object;
        g.pair();
        assert_eq!(
            g.0.observe(opponent).unwrap().prompt,
            Some(Prompt::Resolution(
                ResolutionPrompt::MayRevealTopToCounterSpell {
                    actor: opponent,
                    spell: target
                }
            ))
        );
        g.act(Action::Resolve {
            choice: ResolutionChoice::RevealTop { reveal: true },
        });
        assert_eq!(
            role_zones(&g.view(actor), actor)["graveyard"],
            json!([[EXPLOSIVES], []])
        );
        g.act(cast(hidden(&g, actor, EXPLOSIVES), 0));
        g.pair();
        g.act(Action::Resolve {
            choice: ResolutionChoice::RevealTop { reveal: false },
        });
        g.pair();
        let entered = permanent(&g.view(actor), EXPLOSIVES, actor);
        assert_eq!(charge(&entered), 0);
        let revision = g.0.revision;
        assert_eq!(
            g.0.query_for_payment(
                revision,
                actor,
                Query::SacrificeActivation(entered.id),
                true
            ),
            Err(Error::IllegalObject.to_string())
        );
        let lands = uses(
            &g,
            actor,
            [("Swamp".into(), Mana::Black), ("Swamp".into(), Mana::Black)],
        );
        g.reject(
            actor,
            revision,
            funded(&sacrifice(entered.id), lands, BLACK_TWO),
        );
        record(&g, &name);
    }
}

#[test]
fn one_charge_destroys_the_transformed_delver_as_in_the_xmage_original() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let opponent = actor.opponent();
        let name = format!("transformed-delver-{actor:?}");
        let mut g = Fixture::with_source(
            &defs,
            actor,
            [20; 2],
            vec![
                object(EXPLOSIVES, actor, Hand),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
                object("Forest", actor, Library),
                object("Delver of Secrets", opponent, Battlefield),
                object("Lightning Bolt", opponent, Library),
            ],
            rules::Source {
                engine: "project-original".into(),
                revision: "Engineered Explosives windows v1".into(),
                file: file!().into(),
                method: name.clone(),
                license: "project".into(),
            },
        );
        // Move from the prepared main phase through the opponent's upkeep to
        // the caster's next main phase. The Delver starts on its front face.
        for _ in 0..50 {
            let chooser = g.game().decision_actor().unwrap();
            let turn = g.view(chooser).turn.unwrap();
            if (turn.number, turn.step) == (3, Step::PrecombatMain) {
                break;
            }
            match g.0.observe(chooser).unwrap().prompt.unwrap() {
                Prompt::Priority(_) => g.pass(),
                Prompt::Turn(TurnPrompt::Attackers(_)) => {
                    g.act(Action::DeclareAttackers { attackers: vec![] })
                }
                Prompt::Resolution(ResolutionPrompt::RevealTop { ref card, .. }) => {
                    assert_eq!(chooser, opponent);
                    assert_eq!(card.card, "Lightning Bolt");
                    g.act(Action::Resolve {
                        choice: ResolutionChoice::RevealTop { reveal: true },
                    });
                }
                other => panic!("unexpected prompt advancing to the sweep: {other:?}"),
            }
        }
        let start = g.view(actor);
        let turn = start.turn.as_ref().unwrap();
        assert_eq!((turn.number, turn.step), (3, Step::PrecombatMain));
        let insect = permanent(&start, "Insectile Aberration", opponent);
        assert_eq!(start.mana_values[&insect.id], 1);
        let lands = uses(&g, actor, [("Island".into(), Mana::Blue)]);
        g.act(funded(&cast(hidden(&g, actor, EXPLOSIVES), 1), lands, BLUE));
        g.pair();
        let source = permanent(&g.view(actor), EXPLOSIVES, actor);
        let lands = uses(
            &g,
            actor,
            [("Island".into(), Mana::Blue), ("Island".into(), Mana::Blue)],
        );
        g.act(funded(&sacrifice(source.id), lands, [0, 2, 0, 0, 0, 0]));
        g.pair();
        assert_eq!(
            role_zones(&g.view(actor), actor)["graveyard"],
            json!([[EXPLOSIVES], ["Delver of Secrets"]])
        );
        record(&g, &name);
    }
}

#[test]
fn ordinary_bot_sweeps_an_opposing_token_and_passes_on_an_empty_sweep() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        for target in [false, true] {
            let name = format!("bot-{target}-{actor:?}");
            let token = target.then(|| object("Goblin Token", actor.opponent(), Battlefield));
            let mut g = prepare(&defs, &name, actor, token);
            g.bot(&cast(hidden(&g, actor, EXPLOSIVES), 0));
            g.pair();
            let source = permanent(&g.view(actor), EXPLOSIVES, actor);
            let expected = if target {
                let lands = uses(
                    &g,
                    actor,
                    [("Swamp".into(), Mana::Black), ("Swamp".into(), Mana::Black)],
                );
                funded(&sacrifice(source.id), lands, BLACK_TWO)
            } else {
                Action::Pass
            };
            g.bot(&expected);
            if target {
                g.pair();
                assert!(
                    !g.view(actor)
                        .state
                        .public_objects
                        .iter()
                        .any(|o| o.card == "Goblin Token")
                );
            }
            record(&g, &name);
        }
    }
}
