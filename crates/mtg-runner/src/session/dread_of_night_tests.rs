//! Ordinary Session actions, pinned comparison windows and strict replay.
use super::*;
use mtg_core::PublicObject;
use mtg_core::game::{
    continuous::{Selection, StaticEffect},
    layers::Change,
};
use serde_json::{Value, json};
use std::path::Path;

const DREAD: &str = "Dread of Night";
const PAINTER: &str = "Painter's Servant";
const ENSOUL: &str = "Ensoul Artifact";
const ISAMARU: &str = "Isamaru, Hound of Konda";
const SPIRIT: &str = "Spirit of the Labyrinth";
const ZULAPORT: &str = "Zulaport Cutthroat";
const INPUT: &str = "fixtures/dread-of-night/windows.json";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const ZERO: [u16; 6] = [0; 6];
const BLACK: [u16; 6] = [0, 0, 1, 0, 0, 0];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    #[serde(default)]
    companions: bool,
    battlefield: [Vec<String>; 2],
    hands: [Vec<String>; 2],
    casts: Vec<Cast>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cast {
    spell: String,
    mana: Vec<String>,
    #[serde(default)]
    player: usize,
    target: Option<Recipient>,
    #[serde(default)]
    hold: bool,
    #[serde(default)]
    triggers: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Recipient {
    card: String,
    #[serde(default)]
    player: usize,
    zone: Option<Zone>,
}

fn companions() -> Definitions {
    let mut defs = mtg_cards::negation_pitch_color_definitions();
    // Select white for the prepared Rust Painter. The native tests use the
    // ordinary as-enters choice. None of these companions enter the live catalogue.
    defs.set_continuous_effects(
        PAINTER,
        vec![StaticEffect {
            selection: Selection::AllObjects,
            changes: vec![Change::AddColors([Color::White].into())],
        }],
    )
    .unwrap();
    for (name, generic, required, power, toughness, types, keywords) in [
        (
            "Darksteel Myr",
            3,
            ZERO,
            0,
            1,
            vec![CardType::Artifact],
            vec![Keyword::Indestructible],
        ),
        (
            "Gladecover Scout",
            0,
            [0, 0, 0, 0, 1, 0],
            1,
            1,
            vec![],
            vec![Keyword::Hexproof],
        ),
        ("Watchwolf", 0, [1, 0, 0, 0, 1, 0], 3, 3, vec![], vec![]),
    ] {
        defs.insert(
            name.into(),
            Definition::Creature {
                cost: ManaCost {
                    required,
                    generic,
                    ..Default::default()
                },
                stats: Stats::Fixed { power, toughness },
                additional_types: types.into_iter().collect(),
                keywords: keywords.into_iter().collect(),
                abilities: CreatureAbilities::default(),
            },
        );
    }
    defs.insert(
        ENSOUL.into(),
        Definition::Aura {
            cost: ManaCost {
                generic: 1,
                required: [0, 1, 0, 0, 0, 0],
                ..Default::default()
            },
            enchant: Enchant::Permanent(CardType::Artifact),
        },
    );
    defs.set_continuous_effects(
        ENSOUL,
        vec![StaticEffect {
            selection: Selection::AttachedPermanent,
            changes: vec![
                Change::Types {
                    add: [CardType::Creature].into(),
                    remove: Default::default(),
                },
                Change::BaseStats(5, 5),
            ],
        }],
    )
    .unwrap();
    defs
}

fn fixture<'a>(
    defs: &'a Definitions,
    first: Player,
    name: &str,
    source_file: &str,
    objects: Vec<SetupObject>,
) -> Fixture<'a> {
    Fixture::with_source(
        defs,
        first,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Dread of Night v1".into(),
            file: source_file.into(),
            method: format!("{name}-{first:?}"),
            license: "project".into(),
        },
    )
}

fn find(view: &View, owner: Player, zone: Zone, name: &str) -> Id {
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.owner == owner && o.zone == zone && o.card == name)
        .unwrap_or_else(|| panic!("missing {name} in {owner:?} {zone:?}"))
        .id
}

fn white(is_white: bool) -> &'static str {
    if is_white { "white" } else { "nonwhite" }
}

fn board(view: &View, first: Player) -> Value {
    let seats = [first, first.opponent()];
    let row = |zone, owner, project: &dyn Fn(&PublicObject) -> Option<String>| {
        let mut rows = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == zone && o.owner == owner)
            .filter_map(project)
            .collect::<Vec<_>>();
        rows.sort_unstable();
        rows
    };
    json!({
        "creatures": seats.map(|owner| row(Battlefield, owner, &|o| {
            let card = &view.characteristics[&o.id];
            card.types.contains(&CardType::Creature).then(|| {
                let (power, toughness) = card.stats.unwrap();
                let name = if o.token { "Soldier" } else { &o.card };
                assert_eq!(card.controller, owner);
                format!("{name}:{power}/{toughness}:{}", white(card.colors.contains(&Color::White)))
            })
        })),
        "noncreatures": seats.map(|owner| row(Battlefield, owner, &|o| {
            let card = &view.characteristics[&o.id];
            (!card.types.contains(&CardType::Land) && !card.types.contains(&CardType::Creature))
                .then(|| format!("{}:{}", o.card, white(card.colors.contains(&Color::White))))
        })),
        "graveyards": seats.map(|owner| row(Graveyard, owner, &|o| Some(o.card.clone()))),
        "life": seats.map(|p| view.state.life[p.index()]),
        "stack_size": view.stack.len(),
    })
}

fn mana_source(g: &Fixture<'_>, actor: Player, land: &str, used: &[ManaUse]) -> ManaUse {
    let view = g.view(actor);
    let source = view
        .state
        .public_objects
        .iter()
        .find(|o| {
            o.card == land
                && o.zone == Battlefield
                && o.controller == actor
                && !o.tapped
                && used.iter().all(|ability| ability.source != o.id)
        })
        .unwrap()
        .id;
    let choices = g.game().mana_prompt(actor, source).unwrap().choices;
    let [mana] = choices.as_slice() else {
        panic!("expected one mana ability on {land}")
    };
    use_mana(source.0, *mana)
}

fn query(g: &Fixture<'_>, player: Player, query: Query) -> Result<Prompt, String> {
    let before = g.0.inspect().unwrap();
    let snapshot = g.game().snapshot().clone();
    let result = g.0.query_for_payment(g.0.revision, player, query, true);
    assert_eq!(g.0.inspect().unwrap(), before);
    assert_eq!(g.game().snapshot(), &snapshot);
    result
}

fn reject_unavailable_dread(g: &mut Fixture<'_>, player: Player) {
    let hand = find(&g.view(player), player, Hand, DREAD);
    let Some(Prompt::Priority(menu)) = g.0.observe_for_payment(player, true).unwrap().prompt else {
        panic!("expected priority");
    };
    assert!(!menu.untargeted_spells.contains(&hand));
    assert!(query(g, player, Query::SpellCast(hand)).is_err());
    let action = staged(
        Action::CastSpell {
            spell: hand,
            payment: BLACK,
        },
        vec![mana_source(g, player, "Swamp", &[])],
    );
    g.reject(player, g.0.revision, action);
}

fn announce(g: &mut Fixture<'_>, first: Player, step: &Cast) -> (Id, Value) {
    let seats = [first, first.opponent()];
    let actor = seats[step.player];
    if g.game().decision_actor() != Some(actor) {
        g.pass();
    }
    assert_eq!(g.game().decision_actor(), Some(actor));
    let view = g.view(actor);
    let hand = find(&view, actor, Hand, &step.spell);
    let target = step.target.as_ref().map(|t| {
        Target::Object(find(
            &view,
            seats[t.player],
            t.zone.unwrap_or(Battlefield),
            &t.card,
        ))
    });
    let creature = view.characteristics[&hand]
        .types
        .contains(&CardType::Creature);
    let (action, cost) = if let Some(target) = target {
        let prompt = g.query_cast(actor, hand);
        assert_eq!((prompt.spell, prompt.actor), (hand, actor));
        assert!(prompt.targets.contains(&target));
        (cast(hand.0, target, ZERO), prompt.cost)
    } else {
        let prompt = if creature {
            Query::CreatureCast(hand)
        } else {
            Query::SpellCast(hand)
        };
        let cost = match query(g, actor, prompt).unwrap() {
            Prompt::CreatureCast(prompt) | Prompt::SpellCast(prompt) => {
                assert_eq!(
                    (prompt.spell, prompt.actor, prompt.available),
                    (hand, actor, ZERO)
                );
                if step.spell == DREAD {
                    assert!(prompt.alternative.is_none() && prompt.x.is_none());
                }
                prompt.cost
            }
            other => panic!("unexpected cast prompt {other:?}"),
        };
        let action = if creature {
            Action::CastCreature {
                spell: hand,
                payment: ZERO,
            }
        } else {
            Action::CastSpell {
                spell: hand,
                payment: ZERO,
            }
        };
        (action, cost)
    };

    let mut sources = vec![];
    for land in &step.mana {
        sources.push(mana_source(g, actor, land, &sources));
    }
    let Prompt::ManaPayment(funding) = query(
        g,
        actor,
        Query::ManaPayment {
            action: Box::new(action.clone()),
            abilities: sources.clone(),
        },
    )
    .unwrap() else {
        panic!("expected staged funding")
    };
    assert_eq!(funding.cost, cost);
    let payment = cost.mana_payment(funding.available).unwrap();
    let paid = staged(
        action.with_mana_allocation(payment).unwrap(),
        sources.clone(),
    );
    if step.spell == DREAD {
        let Some(Prompt::Priority(menu)) = g.0.observe_for_payment(actor, true).unwrap().prompt
        else {
            panic!("expected priority");
        };
        assert!(menu.untargeted_spells.contains(&hand));
        assert!(!menu.spells.contains(&hand));
        assert_eq!(
            view.characteristics[&hand].types,
            [CardType::Enchantment].into()
        );
        assert_eq!(view.characteristics[&hand].colors, [Color::Black].into());
        assert_eq!(view.mana_values[&hand], 1);
        assert_eq!(
            cost,
            ManaCost {
                required: BLACK,
                ..Default::default()
            }
        );
        assert!(query(g, actor, Query::TargetedCast(hand)).is_err());
        assert!(query(g, actor.opponent(), Query::SpellCast(hand)).is_err());
        let rev = g.0.revision;
        g.reject(actor.opponent(), rev, paid.clone());
        g.reject(actor, rev + 1, paid.clone());
        g.reject(
            actor,
            rev,
            Action::CastSpell {
                spell: hand,
                payment,
            },
        );
        g.reject(
            actor,
            rev,
            staged(
                cast(hand.0, Target::Player(actor.opponent()), payment),
                sources.clone(),
            ),
        );
    }
    g.act(paid);
    let state = g.view(actor);
    let top = state.stack.last().unwrap();
    assert_eq!(top.controller, actor);
    assert_ne!(top.object, hand);
    assert!(!state.characteristics.contains_key(&hand));
    assert_eq!(state.stack.len(), view.stack.len() + 1);
    assert_eq!(state.mana, [ZERO; 2]);
    assert!(sources.iter().all(|ability| {
        state
            .state
            .public_objects
            .iter()
            .any(|object| object.id == ability.source && object.tapped)
    }));
    if step.spell == DREAD {
        assert_eq!(top.kind, SpellKind::Permanent);
        assert!(top.cost_choice.is_none());
    }
    if let Some(target) = target {
        assert!(matches!(top.kind, SpellKind::Targeted { target: actual, .. } if actual == target));
    }
    let card = &state.characteristics[&top.object];
    assert_eq!(
        (card.zone, card.name.as_str()),
        (Stack, step.spell.as_str())
    );
    let state_on_stack = board(&state, first);
    assert_eq!(
        state_on_stack["creatures"],
        board(&view, first)["creatures"]
    );
    (
        top.object,
        json!({
            "spell": {
                "mana_value": state.mana_values[&top.object],
                "mana_paid": payment.iter().sum::<u16>(),
                "targets": usize::from(target.is_some()),
                "white": card.colors.contains(&Color::White),
                "enchantment": card.types.contains(&CardType::Enchantment),
                "stats": card.stats,
            },
            "on_stack": state_on_stack,
        }),
    )
}

fn export(dir: &str, name: &str, data: &[u8]) {
    if let Some(out) = std::env::var_os(dir) {
        std::fs::write(Path::new(&out).join(format!("{name}.json")), data).unwrap();
    }
}

fn replay(g: &Fixture<'_>, companion: bool, projection: Option<Value>) {
    let defs = g.0.definitions;
    let active = g.0.game.as_ref().unwrap();
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    let bytes = serde_json::to_vec(&record).unwrap();
    let loaded = serde_json::from_slice(&bytes).unwrap();
    rules::verify(&loaded, defs).unwrap();
    assert_eq!(rules::execute(&loaded.case, defs).unwrap(), record);
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
        for card in &one.state.public_objects {
            assert_eq!(one.characteristics[&card.id], two.characteristics[&card.id]);
        }
        for (viewer, opponent) in [(one, two), (two, one)] {
            for card in &opponent.state.own_hand {
                assert_no_private_id(viewer, card.id);
                assert!(!viewer.mana_values.contains_key(&card.id));
            }
        }
    }
    export(
        if companion {
            "DREAD_COMPANIONS"
        } else {
            "DREAD_RECORDINGS"
        },
        &record.case.name,
        &bytes,
    );
    if let Some(row) = projection {
        export(
            "DREAD_PROJECTIONS",
            &record.case.name,
            &serde_json::to_vec(&row).unwrap(),
        );
    }
}

fn play_window(defs: &Definitions, first: Player, window: &Window) {
    let other = first.opponent();
    let mut objects = vec![object("Ponder", other, Hand)];
    for (index, owner) in [first, other].into_iter().enumerate() {
        objects.extend(
            window.battlefield[index]
                .iter()
                .map(|name| object(name, owner, Battlefield)),
        );
        objects.extend(
            window.hands[index]
                .iter()
                .map(|name| object(name, owner, Hand)),
        );
        objects.extend((0..2).map(|_| object("Forest", owner, Library)));
    }
    let mut g = fixture(defs, first, &window.name, INPUT, objects);
    let initial = board(&g.view(first), first);
    let mut steps = Vec::new();
    let mut dread_ids = Vec::new();
    for step in &window.casts {
        let (stack, mut row) = announce(&mut g, first, step);
        if step.hold {
            reject_unavailable_dread(&mut g, first);
            steps.push(row);
            continue;
        }
        g.pair();
        let mut view = g.view(first);
        assert!(!view.characteristics.contains_key(&stack));
        if step.spell == DREAD {
            let fresh = view
                .state
                .public_objects
                .iter()
                .find(|o| o.zone == Battlefield && o.card == DREAD && !dread_ids.contains(&o.id))
                .unwrap();
            assert_ne!(fresh.id, stack);
            assert_eq!((fresh.controller, fresh.owner), (first, first));
            assert!(fresh.counters.is_empty());
            dread_ids.push(fresh.id);
        }
        if step.triggers != 0 {
            assert!(view.stack.is_empty());
            let controller = [first, other][step.player];
            let Some(Prompt::Triggers(order)) = g.0.observe(controller).unwrap().prompt else {
                panic!("expected a death trigger for each token");
            };
            assert_eq!(order.abilities.len(), step.triggers);
            let order = Action::OrderTriggers {
                abilities: order.abilities.iter().map(|spell| spell.object).collect(),
            };
            g.reject(controller.opponent(), g.0.revision, order.clone());
            g.reject(
                controller,
                g.0.revision,
                Action::OrderTriggers { abilities: vec![] },
            );
            g.act(order);
            view = g.view(first);
            assert_eq!(view.stack.len(), step.triggers);
            assert!(view.stack.iter().all(|spell| {
                spell.controller == controller
                    && matches!(&spell.kind,
                    SpellKind::TriggeredAbility { source_card, .. } if source_card == ZULAPORT)
            }));
            row["after_spell"] = board(&view, first);
            for _ in 0..step.triggers {
                g.pair();
            }
        }
        let view = g.view(first);
        assert!(view.stack.is_empty() && view.resolving.is_none());
        row["resolved"] = board(&view, first);
        steps.push(row);
    }

    let resolved = |index: usize| &steps[index]["resolved"];
    match window.name.as_str() {
        "stack-and-restore" => {
            let sentry = |state: &Value, stats: &str| {
                assert!(
                    state["creatures"][0]
                        .as_array()
                        .unwrap()
                        .contains(&json!(format!("Dragon's Eye Sentry:{stats}:white")))
                );
            };
            assert_eq!(
                resolved(0)["creatures"][0],
                json!([
                    "Child of Night:2/1:nonwhite",
                    "Dragon's Eye Sentry:0/2:white",
                    "Isamaru, Hound of Konda:1/1:white"
                ])
            );
            assert_eq!(
                resolved(0)["creatures"][1],
                json!([
                    "Grizzly Bears:2/2:nonwhite",
                    "Isamaru, Hound of Konda:1/1:white",
                    "Ornithopter:0/2:nonwhite"
                ])
            );
            assert_eq!(resolved(0)["graveyards"], json!([[], [SPIRIT]]));
            sentry(resolved(1), "-1/1");
            assert_eq!(
                resolved(1)["graveyards"],
                json!([[ISAMARU], [ISAMARU, SPIRIT]])
            );
            assert_eq!(
                resolved(1)["noncreatures"][0],
                json!(["Dread of Night:nonwhite", "Dread of Night:nonwhite"])
            );
            sentry(resolved(2), "0/2");
            sentry(resolved(3), "1/3");
            assert_eq!(
                resolved(3)["creatures"][1],
                json!(["Grizzly Bears:2/2:nonwhite", "Ornithopter:0/2:nonwhite"])
            );
            assert_eq!(
                resolved(3)["graveyards"][0],
                json!(["Disenchant", "Disenchant", DREAD, DREAD, ISAMARU])
            );
        }
        "later-entrants-and-recast" => {
            assert_eq!(steps[1]["spell"]["stats"], json!([2, 2]));
            assert_eq!(
                resolved(1)["creatures"][0],
                json!([
                    "Isamaru, Hound of Konda:1/1:white",
                    "Zulaport Cutthroat:1/1:nonwhite"
                ])
            );
            assert_eq!(steps[2]["after_spell"]["life"], json!([20, 20]));
            assert_eq!(steps[2]["after_spell"]["stack_size"], 2);
            assert_eq!(resolved(2)["life"], json!([22, 18]));
            assert_eq!(resolved(2)["creatures"][0], resolved(1)["creatures"][0]);
            assert_eq!(resolved(2)["graveyards"][0], json!(["Raise the Alarm"]));
            assert_eq!(
                resolved(3)["creatures"][0],
                json!([
                    "Isamaru, Hound of Konda:2/2:white",
                    "Zulaport Cutthroat:1/1:nonwhite"
                ])
            );
            assert_eq!(resolved(4)["creatures"][0], resolved(1)["creatures"][0]);
            assert!(!g.view(first).characteristics.contains_key(&dread_ids[0]));
            assert!(
                g.view(first)
                    .state
                    .own_hand
                    .iter()
                    .any(|o| o.card == "Forest")
            );
            let surviving = find(&g.view(first), first, Battlefield, ISAMARU);
            for _ in 0..32 {
                let actor = g.game().decision_actor().unwrap();
                if g.view(actor).turn.unwrap().active == other {
                    break;
                }
                match g.0.observe(actor).unwrap().prompt {
                    Some(Prompt::Priority(_)) => g.pass(),
                    Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                        g.act(Action::DeclareAttackers { attackers: vec![] });
                    }
                    prompt => panic!("unexpected turn decision {prompt:?}"),
                }
            }
            let next_turn = g.view(first);
            assert_eq!(next_turn.turn.unwrap().active, other);
            assert_eq!(next_turn.characteristics[&surviving].stats, Some((1, 1)));
        }
        "countered" => {
            assert_eq!(resolved(1)["creatures"], initial["creatures"]);
            assert_eq!(
                resolved(1)["graveyards"],
                json!([[DREAD], ["Counterspell"]])
            );
            let hand = find(&g.view(first), first, Hand, DREAD);
            let wrong_color = staged(
                Action::CastSpell {
                    spell: hand,
                    payment: [1, 0, 0, 0, 0, 0],
                },
                vec![mana_source(&g, first, "Plains", &[])],
            );
            g.reject(first, g.0.revision, wrong_color);
            g.pass();
            reject_unavailable_dread(&mut g, other);
        }
        "current-color-and-type" => {
            assert_eq!(
                resolved(0)["creatures"][1],
                json!([
                    "Gladecover Scout:1/1:nonwhite",
                    "Grizzly Bears:2/2:nonwhite",
                    "Watchwolf:2/2:white"
                ])
            );
            assert_eq!(
                resolved(1)["creatures"][0],
                json!(["Ornithopter:-1/1:white", "Painter's Servant:0/2:white"])
            );
            assert_eq!(
                resolved(1)["creatures"][1],
                json!(["Grizzly Bears:1/1:white", "Watchwolf:2/2:white"])
            );
            assert_eq!(
                resolved(1)["graveyards"],
                json!([["Darksteel Myr"], ["Gladecover Scout"]])
            );
            assert_eq!(
                resolved(1)["noncreatures"],
                json!([["Dread of Night:white"], ["Torpor Orb:white"]])
            );
            assert_eq!(
                resolved(2)["creatures"][1],
                json!([
                    "Grizzly Bears:1/1:white",
                    "Torpor Orb:4/4:white",
                    "Watchwolf:2/2:white"
                ])
            );
            assert_eq!(resolved(3)["creatures"][1], resolved(1)["creatures"][1]);
            assert_eq!(resolved(3)["noncreatures"][1], json!(["Torpor Orb:white"]));
            assert_eq!(
                resolved(4)["creatures"][1],
                json!(["Grizzly Bears:2/2:nonwhite", "Watchwolf:2/2:white"])
            );
            assert_eq!(
                resolved(4)["noncreatures"],
                json!([["Dread of Night:nonwhite"], ["Torpor Orb:nonwhite"]])
            );
        }
        name => panic!("unknown Dread of Night window {name}"),
    }
    replay(
        &g,
        window.companions,
        Some(json!({"initial": initial, "casts": steps})),
    );
}

#[test]
fn paired_reference_windows_and_strict_replay() {
    let stock = mtg_cards::turn_scenario_definitions();
    let companions = companions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/dread-of-night/windows.json"
    ))
    .unwrap();
    for window in windows {
        let defs = if window.companions {
            &companions
        } else {
            &stock
        };
        for first in SEATS {
            play_window(defs, first, &window);
        }
    }
}

#[test]
fn development_bot_casts_through_the_shared_payment_path() {
    let defs = mtg_cards::turn_scenario_definitions();
    for first in SEATS {
        let mut g = fixture(
            &defs,
            first,
            "bot",
            file!(),
            vec![
                object(DREAD, first, Hand),
                object("Swamp", first, Battlefield),
                object(SPIRIT, first.opponent(), Battlefield),
                object("Ponder", first.opponent(), Hand),
            ],
        );
        g.bot(&staged(
            Action::CastSpell {
                spell: Id(1),
                payment: BLACK,
            },
            vec![use_mana(2, Mana::Black)],
        ));
        assert_eq!(g.view(first).stack.len(), 1);
        g.pair();
        assert_eq!(
            board(&g.view(first), first)["graveyards"],
            json!([[], [SPIRIT]])
        );
        replay(&g, false, None);
    }
}

#[test]
fn zero_and_lethal_toughness_checks_use_the_shared_graveyard_replacement() {
    let defs = mtg_cards::turn_scenario_definitions();
    for first in SEATS {
        let other = first.opponent();
        let mut g = fixture(
            &defs,
            first,
            "marked-damage-and-replacement",
            file!(),
            vec![
                object(DREAD, first, Hand),
                object("Orcish Bowmasters", first, Hand),
                object("Swamp", first, Battlefield),
                object("Swamp", first, Battlefield),
                object("Swamp", first, Battlefield),
                object("Dauthi Voidwalker", first, Battlefield),
                object(ISAMARU, other, Battlefield),
                object(SPIRIT, other, Battlefield),
                object(ZULAPORT, other, Battlefield),
                object("Ponder", other, Hand),
            ],
        );
        let step = |spell: &str, count| Cast {
            spell: spell.into(),
            mana: vec!["Swamp".into(); count],
            player: 0,
            target: None,
            hold: false,
            triggers: 0,
        };
        announce(&mut g, first, &step("Orcish Bowmasters", 2));
        g.pair();
        let marked_creature = find(&g.view(first), other, Battlefield, ISAMARU);
        let Some(Prompt::TriggerTarget(prompt)) = g.0.observe(first).unwrap().prompt else {
            panic!("expected Bowmasters' entry trigger");
        };
        assert!(prompt.targets.contains(&Target::Object(marked_creature)));
        g.act(Action::ChooseTriggerTarget {
            ability: prompt.ability.object,
            target: Some(Target::Object(marked_creature)),
        });
        g.pair();
        let marked = g.view(first);
        assert!(
            marked
                .creatures
                .iter()
                .any(|card| card.object == marked_creature
                    && card.toughness == 2
                    && card.damage == 1)
        );
        let one_toughness = find(&marked, other, Battlefield, SPIRIT);
        announce(&mut g, first, &step(DREAD, 1));
        g.pair();
        let view = g.view(first);
        assert!(view.stack.is_empty() && view.resolving.is_none());
        assert_eq!(view.state.life, [20; 2]);
        assert!(!view.characteristics.contains_key(&marked_creature));
        assert!(!view.characteristics.contains_key(&one_toughness));
        for card in [ISAMARU, SPIRIT] {
            let id = find(&view, other, Exile, card);
            let exiled = view
                .state
                .public_objects
                .iter()
                .find(|o| o.id == id)
                .unwrap();
            assert_eq!(exiled.counters[&mtg_core::CounterKind::Void], 1);
            assert_eq!(view.characteristics[&id].colors, [Color::White].into());
        }
        assert_eq!(board(&view, first)["graveyards"], json!([[], []]));
        replay(&g, false, None);
    }
}
