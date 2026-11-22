//! Frozen Lantern clauses through the ordinary Session and replay entry points.
use super::*;
use serde_json::{Value, json};
use std::path::PathBuf;

const LANTERN: &str = "Soul-Guide Lantern";
const INPUT: &str = "fixtures/soul-guide-lantern/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const EMPTY: [u16; 6] = [0; 6];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const RED: [u16; 6] = [0, 0, 0, 1, 0, 0];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    own: Vec<String>,
    opponent: Vec<String>,
    target: Option<String>,
    #[serde(default)]
    draw: bool,
    #[serde(default)]
    leyline: bool,
    #[serde(default)]
    thrull: bool,
    response: Option<String>,
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    active: Player,
    actor: Player,
    extra: impl IntoIterator<Item = SetupObject>,
) -> Fixture<'a> {
    let b = actor.opponent();
    let mut objects = vec![
        object("Counterspell", actor, Hand),
        object("Forest", b, Hand),
        object("Swamp", actor, Library),
        object("Plains", b, Library),
        object("Island", actor, Battlefield),
        object("Island", actor, Battlefield),
        object("Island", b, Battlefield),
        object("Mountain", b, Battlefield),
    ];
    objects.extend(extra);
    Fixture::with_source(
        defs,
        active,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Soul-Guide Lantern windows v1".into(),
            file: INPUT.into(),
            method: name.into(),
            license: "project".into(),
        },
    )
}

fn find(view: &View, owner: Player, zone: Zone, card: &str) -> Id {
    view.state
        .public_objects
        .iter()
        .chain(&view.state.own_hand)
        .find(|o| o.zone == zone && o.owner == owner && o.card == card)
        .unwrap_or_else(|| panic!("expected {card} in {owner:?}'s {zone:?}"))
        .id
}

fn funds(view: &View, card: &str, mana: Mana) -> ManaUse {
    let source = view
        .state
        .public_objects
        .iter()
        .find(|o| {
            o.zone == Battlefield && o.controller == view.state.actor && !o.tapped && o.card == card
        })
        .unwrap()
        .id;
    ManaUse { source, mana }
}

fn act(source: Id, ability: usize, payment: [u16; 6]) -> Action {
    Action::ActivateSacrificeOption {
        source,
        ability,
        sacrifice: source,
        payment,
    }
}

fn preview(
    g: &Fixture<'_>,
    actor: Player,
    action: Action,
    abilities: Vec<ManaUse>,
) -> ManaPaymentPrompt {
    let before = g.0.inspect().unwrap();
    let state = g.game().snapshot().clone();
    let revision = g.0.revision;
    let query = Query::ManaPayment {
        action: Box::new(action),
        abilities,
    };
    assert!(
        g.0.query_for_payment(revision, actor.opponent(), query.clone(), true)
            .is_err()
    );
    assert!(
        g.0.query_for_payment(revision + 1, actor, query.clone(), true)
            .is_err()
    );
    let Prompt::ManaPayment(payment) = g.0.query_for_payment(revision, actor, query, true).unwrap()
    else {
        panic!("expected a staged payment");
    };
    assert_eq!(g.0.inspect().unwrap(), before);
    assert_eq!(g.game().snapshot(), &state);
    payment
}

fn cast_lantern(g: &mut Fixture<'_>, actor: Player) -> Value {
    let view = g.view(actor);
    let hand = find(&view, actor, Hand, LANTERN);
    let land = funds(&view, "Island", Mana::Blue);
    let action = Action::CastSpell {
        spell: hand,
        payment: EMPTY,
    };
    let payment = preview(g, actor, action.clone(), vec![land]);
    assert_eq!(
        payment.cost,
        ManaCost {
            generic: 1,
            ..Default::default()
        }
    );
    assert_eq!(payment.available, BLUE);
    g.act(staged(
        action.with_mana_allocation(BLUE).unwrap(),
        vec![land],
    ));

    let stack = g.view(actor).stack.last().unwrap().object;
    assert_ne!(stack, hand);
    assert_eq!(g.view(actor).mana_values[&stack], 1);
    let cast = json!({"mana_paid": 1, "mana_value": g.view(actor).mana_values[&stack]});
    g.pair();
    let view = g.view(actor);
    assert_ne!(find(&view, actor, Battlefield, LANTERN), stack);
    cast
}

fn target(g: &Fixture<'_>, actor: Player) -> TriggerTargetPrompt {
    let Some(Prompt::TriggerTarget(prompt)) = g.0.observe(actor).unwrap().prompt else {
        panic!("expected the mandatory entry trigger target");
    };
    assert!(g.0.observe(actor.opponent()).unwrap().prompt.is_none());
    assert_eq!(prompt.actor, actor);
    assert_eq!(prompt.minimum, 1);
    prompt
}

fn activation_prompt(g: &Fixture<'_>, actor: Player, source: Id) -> SacrificeActivationPrompt {
    let query = Query::SacrificeActivation(source);
    assert!(
        g.0.query(g.0.revision, actor.opponent(), query.clone())
            .is_err()
    );
    let Prompt::SacrificeActivation(p) = g.0.query(g.0.revision, actor, query).unwrap() else {
        panic!("expected the sacrifice activation choices");
    };
    p
}

fn priority(g: &mut Fixture<'_>, actor: Player) {
    if g.game().decision_actor() != Some(actor) {
        g.pass();
    }
    assert_eq!(g.game().decision_actor(), Some(actor));
}

fn zones(g: &Fixture<'_>, actor: Player) -> Value {
    let seats = [actor, actor.opponent()];
    let [own, other] = seats.map(|p| g.view(p));
    assert_eq!(own.stack, other.stack);
    assert_eq!(own.state.public_objects, other.state.public_objects);
    for (view, opponent) in [(&own, &other), (&other, &own)] {
        assert!(
            view.state
                .own_hand
                .iter()
                .all(|o| o.owner == view.state.actor)
        );
        for secret in &opponent.state.own_hand {
            assert!(view.state.public_objects.iter().all(|o| o.id != secret.id));
            assert!(!view.mana_values.contains_key(&secret.id));
        }
        assert!(view.state.public_objects.iter().all(|o| o.zone != Library));
    }
    let cards = |zone| {
        seats.map(|p| {
            let mut names = own
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == zone && o.owner == p)
                .map(|o| o.card.as_str())
                .collect::<Vec<_>>();
            names.sort_unstable();
            names
        })
    };
    json!({
        "graveyards": cards(Graveyard),
        "exile": cards(Exile),
        "hand_sizes": seats.map(|p| own.state.hand_sizes[p.index()]),
        "library_sizes": seats.map(|p| own.state.library_sizes[p.index()]),
        "life": seats.map(|p| own.state.life[p.index()]),
    })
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
    for (index, decision) in &g.1 {
        assert_eq!(&recording.case.decisions[*index], decision);
    }
    write("LANTERN_RECORDINGS", name, bytes);
    recording
}

fn write(env: &str, name: &str, contents: Vec<u8>) {
    if let Some(dir) = std::env::var_os(env) {
        std::fs::write(PathBuf::from(dir).join(format!("{name}.json")), contents).unwrap();
    }
}

fn targeted_reply(g: &mut Fixture<'_>, actor: Player, card: &str, target: Target, mana: Mana) {
    priority(g, actor);
    let view = g.view(actor);
    let (land, payment) = match mana {
        Mana::Blue => ("Island", BLUE),
        Mana::Red => ("Mountain", RED),
        _ => unreachable!(),
    };
    let spell = find(&view, actor, Hand, card);
    assert!(g.query_cast(actor, spell).targets.contains(&target));
    g.act(staged(
        cast(spell.0, target, payment),
        vec![funds(&view, land, mana)],
    ));
    assert_eq!(g.view(actor).stack.len(), 2);
    g.pair();
}

fn window(defs: &Definitions, w: &Window, actor: Player) {
    let b = actor.opponent();
    let name = format!("{}-{actor:?}", w.name);
    let mut cards = vec![object(LANTERN, actor, Hand)];
    for (owner, graveyard) in [(actor, &w.own), (b, &w.opponent)] {
        cards.extend(graveyard.iter().map(|name| object(name, owner, Graveyard)));
    }
    if w.leyline {
        cards.push(object("Leyline of the Void", b, Battlefield));
    }
    if w.thrull {
        cards.push(object("Doorkeeper Thrull", b, Battlefield));
    }
    match w.response.as_deref() {
        Some("vacuum") => cards.push(object("Ghost Vacuum", b, Battlefield)),
        Some("stifle") => cards.push(object("Stifle", b, Hand)),
        Some("bolt") => cards.push(object("Lightning Bolt", b, Hand)),
        None => {}
        _ => unreachable!(),
    }
    let mut g = fixture(defs, &name, actor, actor, cards);
    let cast = cast_lantern(&mut g, actor);
    let view = g.view(actor);
    let source = find(&view, actor, Battlefield, LANTERN);
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.id == source && !o.tapped)
    );
    assert!(view.stack.is_empty());
    let mut entry = zones(&g, actor);
    if let Some(target_name) = &w.target {
        let p = target(&g, actor);
        assert!(matches!(
            p.ability.kind,
            SpellKind::PendingTargetedTrigger { source: id, effect: Effect::ExileGraveyardCard, .. } if id == source
        ));
        let mut legal = w.own.iter().chain(&w.opponent).cloned().collect::<Vec<_>>();
        legal.sort_unstable();
        let mut offered = p
            .targets
            .iter()
            .map(|choice| {
                let Target::Object(id) = choice else {
                    panic!("expected a graveyard card");
                };
                let card = view
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.id == *id)
                    .unwrap();
                assert_eq!(card.zone, Graveyard);
                (card.card.as_str(), *id, card.owner)
            })
            .collect::<Vec<_>>();
        offered.sort_unstable_by_key(|(card, _, _)| *card);
        assert_eq!(
            offered.iter().map(|(name, _, _)| *name).collect::<Vec<_>>(),
            legal
        );
        let (_, picked, owner) = offered
            .iter()
            .copied()
            .find(|(name, _, _)| name == target_name)
            .unwrap();
        let choose = |target| Action::ChooseTriggerTarget {
            ability: p.ability.object,
            target,
        };
        for invalid in [
            None,
            Some(Target::Player(b)),
            Some(Target::Object(source)),
            Some(Target::Object(find(&g.view(b), b, Hand, "Forest"))),
        ] {
            g.reject(actor, g.0.revision, choose(invalid));
        }
        g.reject(b, g.0.revision, choose(Some(Target::Object(picked))));
        g.reject(
            actor,
            g.0.revision - 1,
            choose(Some(Target::Object(picked))),
        );
        g.act(choose(Some(Target::Object(picked))));
        let trigger = &g.view(actor).stack[0];
        assert_eq!(trigger.object, p.ability.object);
        assert!(matches!(
            trigger.kind,
            SpellKind::TargetedTrigger { source: id, target: Some(Target::Object(chosen)), .. } if id == source && chosen == picked
        ));
        entry["legal_targets"] = json!(legal);
        entry["target"] = json!(target_name);
        let exiled_before = if w.response.as_deref() == Some("vacuum") {
            priority(&mut g, b);
            g.act(Action::ActivateArtifactExile {
                source: find(&g.view(b), b, Battlefield, "Ghost Vacuum"),
                card: picked,
            });
            assert_eq!(g.view(actor).stack.len(), 2);
            g.pair();
            Some(find(&g.view(actor), owner, Exile, target_name))
        } else {
            None
        };
        g.pair();
        let exiled = find(&g.view(actor), owner, Exile, target_name);
        assert_ne!(exiled, picked);
        if let Some(already_exiled) = exiled_before {
            assert_eq!(already_exiled, exiled);
            assert!(
                g.view(actor)
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.id == exiled && o.exiled_with.is_some())
            );
        }
    } else {
        assert!(matches!(
            g.0.observe(actor).unwrap().prompt,
            Some(Prompt::Priority(_))
        ));
        entry["legal_targets"] = json!([]);
    }
    assert!(g.view(actor).stack.is_empty());
    let entry_final = zones(&g, actor);

    let pooled = g.game().sacrifice_activation_prompt(actor, source).unwrap();
    assert_eq!(
        pooled.options.iter().map(|o| o.index).collect::<Vec<_>>(),
        [0]
    );
    let options = activation_prompt(&g, actor, source).options;
    assert!(options.iter().all(|o| o.tap && o.candidates == [source]));
    assert_eq!(
        options[0].instructions,
        [Instruction::ExileOpponentsGraveyards]
    );
    assert_eq!(options[1].instructions, [Instruction::Draw { count: 1 }]);
    entry["activation_costs"] = json!(options.iter().map(|o| o.cost.generic).collect::<Vec<_>>());
    let land = funds(&g.view(actor), "Island", Mana::Blue);
    g.reject(actor, g.0.revision, act(source, 1, EMPTY));
    g.reject(actor, g.0.revision, act(source, 2, EMPTY));
    g.reject(
        actor,
        g.0.revision,
        Action::ActivateSacrifice {
            source,
            sacrifice: source,
            payment: EMPTY,
        },
    );
    g.reject(
        actor,
        g.0.revision,
        Action::ActivateSacrificeOption {
            source,
            ability: 0,
            sacrifice: land.source,
            payment: EMPTY,
        },
    );
    let action = if w.draw {
        assert_eq!(
            preview(&g, actor, act(source, 1, EMPTY), vec![land]).available,
            BLUE
        );
        g.reject(
            actor,
            g.0.revision,
            staged(act(source, 1, BLUE), vec![land, land]),
        );
        g.reject(
            actor,
            g.0.revision,
            staged(act(source, 1, EMPTY), vec![land]),
        );
        staged(act(source, 1, BLUE), vec![land])
    } else {
        g.reject(
            actor,
            g.0.revision,
            staged(act(source, 0, BLUE), vec![land]),
        );
        act(source, 0, EMPTY)
    };
    g.act(action.clone());
    g.reject(actor, g.0.revision, action.clone());
    let view = g.view(actor);
    assert_eq!(view.stack.len(), 1);
    let ability = &view.stack[0];
    assert_eq!(ability.controller, actor);
    assert_ne!(ability.object, source);
    assert!(matches!(
        &ability.kind,
        SpellKind::Ability { source: id, source_card, instructions } if
            *id == source && source_card == LANTERN && *instructions == options[usize::from(w.draw)].instructions
    ));
    let paid_zone = if w.leyline { Exile } else { Graveyard };
    assert_ne!(find(&view, actor, paid_zone, LANTERN), source);
    assert!(view.state.public_objects.iter().all(|o| o.id != source));
    let mut paid = zones(&g, actor);
    paid["mana_paid"] = json!(usize::from(w.draw));
    paid["targets"] = json!(0);
    paid["stack_size"] = json!(view.stack.len());

    match w.response.as_deref() {
        Some("stifle") => targeted_reply(
            &mut g,
            b,
            "Stifle",
            Target::Object(ability.object),
            Mana::Blue,
        ),
        Some("bolt") => targeted_reply(
            &mut g,
            b,
            "Lightning Bolt",
            Target::Player(actor),
            Mana::Red,
        ),
        _ => {}
    }
    let before_resolution = zones(&g, actor);
    let before = g.view(actor);
    if w.response.as_deref() != Some("stifle") {
        assert_eq!(before.stack.len(), 1);
        priority(&mut g, actor);
        g.pair();
    }
    let after = g.view(actor);
    assert!(after.stack.is_empty());
    if w.draw {
        let drawn = w.response.as_deref() != Some("stifle");
        assert_eq!(
            after.state.own_hand.iter().any(|o| o.card == "Swamp"),
            drawn
        );
        assert_eq!(
            after.state.library_sizes[actor.index()],
            usize::from(!drawn)
        );
        assert_eq!(
            before_resolution["graveyards"],
            zones(&g, actor)["graveyards"]
        );
    } else {
        for card in before
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == Graveyard && o.owner == b)
        {
            assert_ne!(find(&after, b, Exile, &card.card), card.id);
        }
        assert_eq!(after.state.own_hand.len(), before.state.own_hand.len());
        assert_eq!(
            before_resolution["graveyards"][0],
            zones(&g, actor)["graveyards"][0]
        );
        assert_eq!(zones(&g, actor)["graveyards"][1], json!([]));
    }
    let result = json!({
        "cast": cast, "entry": entry, "entry_final": entry_final,
        "activation": paid, "before_resolution": before_resolution, "final": zones(&g, actor),
    });
    let mut modified = record(&g, &name);
    let decision = modified
        .case
        .decisions
        .iter_mut()
        .find(|d| d.action == action)
        .unwrap();
    let announced = match &mut decision.action {
        Action::PayWithManaAbilities { action, .. } => action.as_mut(),
        action => action,
    };
    let Action::ActivateSacrificeOption { ability, .. } = announced else {
        unreachable!()
    };
    *ability = 2;
    assert!(rules::verify(&modified, defs).is_err());
    write(
        "LANTERN_PROJECTIONS",
        &name,
        serde_json::to_vec(&result).unwrap(),
    );
}

#[test]
fn ordinary_session_and_replay_cover_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/soul-guide-lantern/windows.json"
    ))
    .unwrap();
    for actor in SEATS {
        for w in &windows {
            window(&defs, w, actor);
        }
    }
}

#[test]
fn bot_targets_the_opposing_graveyard_and_chooses_a_useful_activation() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let b = actor.opponent();
        let name = format!("bot-entry-{actor:?}");
        let mut g = fixture(
            &defs,
            &name,
            actor,
            actor,
            [
                object(LANTERN, actor, Hand),
                object("Ponder", actor, Graveyard),
                object("Lightning Bolt", b, Graveyard),
            ],
        );
        cast_lantern(&mut g, actor);
        let p = target(&g, actor);
        let bolt = find(&g.view(actor), b, Graveyard, "Lightning Bolt");
        g.bot(&Action::ChooseTriggerTarget {
            ability: p.ability.object,
            target: Some(Target::Object(bolt)),
        });
        g.pair();
        record(&g, &name);

        for draw in [false, true] {
            let name = format!("bot-activation-{draw}-{actor:?}");
            let extras = std::iter::once(object(LANTERN, actor, Battlefield))
                .chain((!draw).then(|| object("Lightning Bolt", b, Graveyard)));
            // A noncreature Lantern can use either activation on the opponent's turn.
            let mut g = fixture(&defs, &name, b, actor, extras);
            g.pass();
            let view = g.view(actor);
            let source = find(&view, actor, Battlefield, LANTERN);
            let action = if draw {
                staged(
                    act(source, 1, BLUE),
                    vec![funds(&view, "Island", Mana::Blue)],
                )
            } else {
                act(source, 0, EMPTY)
            };
            g.bot(&action);
            g.pair();
            let view = g.view(actor);
            assert_eq!(view.state.own_hand.iter().any(|o| o.card == "Swamp"), draw);
            if !draw {
                find(&view, b, Exile, "Lightning Bolt");
            }
            record(&g, &name);
        }
    }
}

#[test]
fn paying_for_draw_in_response_does_not_remove_the_entry_trigger() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let name = format!("draw-above-entry-{actor:?}");
        let mut g = fixture(
            &defs,
            &name,
            actor,
            actor,
            [
                object(LANTERN, actor, Hand),
                object("Ponder", actor.opponent(), Graveyard),
            ],
        );
        cast_lantern(&mut g, actor);
        let prompt = target(&g, actor);
        g.act(Action::ChooseTriggerTarget {
            ability: prompt.ability.object,
            target: Some(prompt.targets[0]),
        });
        let view = g.view(actor);
        let source = find(&view, actor, Battlefield, LANTERN);
        g.act(staged(
            act(source, 1, BLUE),
            vec![funds(&view, "Island", Mana::Blue)],
        ));
        assert_eq!(g.view(actor).stack.len(), 2);
        g.pair();
        let view = g.view(actor);
        assert_eq!(view.stack[0].object, prompt.ability.object);
        find(&view, actor, Hand, "Swamp");
        find(&view, actor, Graveyard, LANTERN);
        g.pair();
        find(&g.view(actor), actor.opponent(), Exile, "Ponder");
        record(&g, &name);
    }
}

#[test]
fn null_rod_blocks_both_activations_and_leaves_the_entry_trigger() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let b = actor.opponent();
        let name = format!("null-rod-{actor:?}");
        let mut g = fixture(
            &defs,
            &name,
            actor,
            actor,
            [
                object(LANTERN, actor, Hand),
                object("Ponder", b, Graveyard),
                object("Null Rod", b, Battlefield),
            ],
        );
        cast_lantern(&mut g, actor);
        let p = target(&g, actor);
        g.act(Action::ChooseTriggerTarget {
            ability: p.ability.object,
            target: Some(p.targets[0]),
        });
        g.pair();
        let view = g.view(actor);
        find(&view, b, Exile, "Ponder");
        let source = find(&view, actor, Battlefield, LANTERN);
        assert!(
            !g.game()
                .priority_prompt_for_payment(actor, true)
                .unwrap()
                .sacrifice_ability_sources
                .contains(&source)
        );
        let mana = vec![funds(&view, "Island", Mana::Blue)];
        g.reject(actor, g.0.revision, act(source, 0, EMPTY));
        g.reject(actor, g.0.revision, staged(act(source, 1, BLUE), mana));
        record(&g, &name);
    }
}

#[test]
fn a_stolen_lantern_moves_to_its_owners_graveyard_then_exiles_with_it() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let b = actor.opponent();
        let name = format!("stolen-sweep-{actor:?}");
        let extras = [
            object(LANTERN, b, Battlefield),
            object("Invoke the Winds", actor, Hand),
            object("Ponder", actor, Graveyard),
            object("Lightning Bolt", b, Graveyard),
        ]
        .into_iter()
        .chain((0..3).map(|_| object("Island", actor, Battlefield)));
        let mut g = fixture(&defs, &name, actor, actor, extras);
        let view = g.view(actor);
        let spell = find(&view, actor, Hand, "Invoke the Winds");
        let source = find(&view, b, Battlefield, LANTERN);
        let mana = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.controller == actor && o.zone == Battlefield && o.card == "Island")
            .map(|o| ManaUse {
                source: o.id,
                mana: Mana::Blue,
            })
            .collect();
        g.act(staged(
            cast(spell.0, Target::Object(source), [0, 5, 0, 0, 0, 0]),
            mana,
        ));
        g.pair();
        assert!(
            g.view(actor)
                .state
                .public_objects
                .iter()
                .any(|o| o.id == source && o.controller == actor)
        );
        g.act(act(source, 0, EMPTY));
        let paid = find(&g.view(actor), b, Graveyard, LANTERN);
        assert_ne!(paid, source);
        g.pair();
        let view = g.view(actor);
        assert_ne!(find(&view, b, Exile, LANTERN), paid);
        find(&view, b, Exile, "Lightning Bolt");
        find(&view, actor, Graveyard, "Ponder");
        record(&g, &name);
    }
}
