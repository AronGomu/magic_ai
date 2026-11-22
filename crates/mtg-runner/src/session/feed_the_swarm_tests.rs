//! Frozen Feed the Swarm through the ordinary cast and replay paths.
use super::*;
use mtg_core::game::{continuous::Duration, layers::Change};
use serde_json::{Value, json};
use std::path::Path;

const CARD: &str = "Feed the Swarm";
const BEARS: &str = "Grizzly Bears";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const MENDING_TOUCH: &str = "Mending Touch";
const CHANGE_CONTROL: &str = "Control response fixture";
const ANIMATE: &str = "Animate response fixture";
const DEANIMATE: &str = "Deanimate response fixture";
const BLACK: [u16; 6] = [0, 0, 1, 0, 0, 0];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const PRINTED: [u16; 6] = [1, 0, 1, 0, 0, 0];

#[derive(Deserialize)]
struct Window {
    name: String,
    caster: Vec<String>,
    opponent: Vec<String>,
    targets: Vec<String>,
    target: String,
    mana_value: u32,
    destination: Zone,
    life_loss: i32,
    response: Option<Reply>,
}

#[derive(Deserialize)]
struct Reply {
    card: String,
    lands: Vec<String>,
    targets_permanent: bool,
}

fn support_definitions() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        MENDING_TOUCH.into(),
        Definition::Instant {
            cost: ManaCost {
                required: [0, 0, 0, 0, 1, 0],
                ..Default::default()
            },
            effect: Effect::RegeneratePermanent,
        },
    );
    for (name, effect) in [
        (
            CHANGE_CONTROL,
            Effect::GainControlOfPermanent {
                types: [CardType::Creature].into(),
                untap: false,
            },
        ),
        (ANIMATE, change_creature_type(&[CardType::Creature], &[])),
        (DEANIMATE, change_creature_type(&[], &[CardType::Creature])),
    ] {
        defs.insert(
            name.into(),
            Definition::Instant {
                cost: ManaCost {
                    required: BLUE,
                    ..Default::default()
                },
                effect,
            },
        );
    }
    defs
}

fn change_creature_type(add: &[CardType], remove: &[CardType]) -> Effect {
    let mut changes = vec![Change::Types {
        add: add.iter().copied().collect(),
        remove: remove.iter().copied().collect(),
    }];
    if add.contains(&CardType::Creature) {
        changes.push(Change::BaseStats(2, 2));
    }
    Effect::ChangeCharacteristics {
        target_type: None,
        changes,
        duration: Duration::UntilCleanup,
    }
}

fn fixture<'a>(
    defs: &'a Definitions,
    name: &str,
    caster: Player,
    starting_life: i32,
    extra: impl IntoIterator<Item = SetupObject>,
) -> Fixture<'a> {
    let other = caster.opponent();
    let mut life = [20; 2];
    life[caster.index()] = starting_life;
    let setup = [
        object(CARD, caster, Hand),
        object("Forest", caster, Library),
        object("Mountain", other, Library),
        object("Ponder", other, Hand),
        object("Swamp", caster, Battlefield),
        object("Plains", caster, Battlefield),
    ]
    .into_iter()
    .chain(extra)
    .collect();
    Fixture::with_source(
        defs,
        caster,
        life,
        setup,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Feed the Swarm v1".into(),
            file: file!().into(),
            method: format!("{name}-{caster:?}"),
            license: "project".into(),
        },
    )
}

fn id(view: &View, card: &str, player: Player, zone: Zone) -> Id {
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .find(|o| o.card == card && o.zone == zone && o.controller == player)
        .unwrap_or_else(|| panic!("missing {card} in {player:?} {zone:?}"))
        .id
}

fn mana(g: &Fixture<'_>, actor: Player, lands: &[(&str, Mana)]) -> Vec<ManaUse> {
    let view = g.view(actor);
    lands
        .iter()
        .map(|&(land, mana)| ManaUse {
            source: id(&view, land, actor, Battlefield),
            mana,
        })
        .collect()
}

fn swarm_mana(g: &Fixture<'_>, actor: Player) -> Vec<ManaUse> {
    mana(g, actor, &[("Swamp", Mana::Black), ("Plains", Mana::White)])
}

fn confirm_cast(g: &mut Fixture<'_>, caster: Player, hand: Id, target: Id) -> Id {
    let abilities = swarm_mana(g, caster);
    let action = cast(hand.0, Target::Object(target), PRINTED);
    let before = g.game().snapshot().clone();
    let frame = g.0.inspect().unwrap();
    let rev = g.0.revision;
    let query = Query::ManaPayment {
        action: Box::new(cast(hand.0, Target::Object(target), [0; 6])),
        abilities: abilities.clone(),
    };
    assert!(
        g.0.query_for_payment(rev, caster.opponent(), query.clone(), true)
            .is_err()
    );
    let Prompt::ManaPayment(funding) = g.0.query_for_payment(rev, caster, query, true).unwrap()
    else {
        panic!("expected locked funding prompt");
    };
    assert_eq!(
        funding.cost,
        ManaCost {
            generic: 1,
            required: BLACK,
            ..Default::default()
        }
    );
    assert_eq!(funding.available, PRINTED);
    assert_eq!(funding.life, None);
    assert_eq!(g.game().snapshot(), &before);
    assert_eq!(g.0.inspect().unwrap(), frame);
    g.reject(caster, rev, action.clone());
    g.reject(
        caster,
        rev,
        staged(
            cast(hand.0, Target::Object(target), BLACK),
            abilities.clone(),
        ),
    );
    g.reject(
        caster,
        rev,
        staged(action.clone(), vec![abilities[1], abilities[1]]),
    );
    let funded = staged(action, abilities.clone());
    g.reject(caster.opponent(), rev, funded.clone());
    if rev > 0 {
        g.reject(caster, rev - 1, funded.clone());
    }
    g.act(funded);
    let stack = g.top(caster);
    assert_ne!(hand, stack);
    for seat in SEATS {
        let view = g.view(seat);
        let [spell] = &view.stack[..] else {
            panic!("expected Feed the Swarm")
        };
        assert_eq!(spell.controller, caster);
        assert!(matches!(&spell.kind,
            SpellKind::Targeted { target: Target::Object(selected), effect: Effect::DestroyOpponentPermanentAndLoseLife { .. } }
                if *selected == target));
        assert_eq!(view.mana_values[&stack], 2);
        assert_eq!(
            view.characteristics[&stack].types,
            [CardType::Sorcery].into()
        );
        assert_eq!(view.characteristics[&stack].colors, [Color::Black].into());
        assert_eq!(view.mana[caster.index()], [0; 6]);
        assert!(!view.characteristics.contains_key(&hand));
        for source in &abilities {
            assert!(
                view.state
                    .public_objects
                    .iter()
                    .find(|o| o.id == source.source)
                    .unwrap()
                    .tapped
            );
        }
    }
    stack
}

fn checkpoint(g: &Fixture<'_>, caster: Player, target: Id, target_name: &str) -> Value {
    let view = g.view(caster);
    let target_object = view
        .state
        .public_objects
        .iter()
        .find(|o| o.id == target || (o.card == target_name && o.owner == caster.opponent()))
        .unwrap();
    json!({
        "life": [view.state.life[caster.index()], view.state.life[caster.opponent().index()]],
        "stack_size": view.stack.len(),
        "target_zone": target_object.zone,
        "same_target": target_object.id == target,
        "target_tapped": target_object.zone == Battlefield && target_object.tapped,
        "target_mana_value": (target_object.zone == Battlefield).then(|| view.mana_values[&target]),
    })
}

fn write(env: &str, name: &str, bytes: &[u8]) {
    if let Some(output) = std::env::var_os(env) {
        std::fs::write(Path::new(&output).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>, stock_catalogue: bool) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    assert!(recording.case.random_outcomes.is_empty());
    for checkpoint in &recording.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.state.public_objects, two.state.public_objects);
        for (view, opponent) in [(one, two), (two, one)] {
            for hidden in [Id(2), Id(3)]
                .into_iter()
                .chain(opponent.state.own_hand.iter().map(|o| o.id))
            {
                assert_no_private_id(view, hidden);
                assert!(!view.mana_values.contains_key(&hidden));
            }
        }
    }
    for (index, decision) in &g.1 {
        assert_eq!(recording.case.decisions[*index], *decision);
    }
    assert_eq!(
        recording.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    let bytes = serde_json::to_vec(&recording).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&recording.case, defs).unwrap(), recording);
    let output = if stock_catalogue {
        "SWARM_RECORDINGS"
    } else {
        "SWARM_FIXTURE_RECORDINGS"
    };
    write(output, &recording.case.name, &bytes);
    recording
}

fn run_window(caster: Player, window: &Window) {
    let other = caster.opponent();
    let stock = window
        .response
        .as_ref()
        .is_none_or(|reply| reply.card != MENDING_TOUCH);
    let defs = if stock {
        mtg_cards::turn_scenario_definitions()
    } else {
        support_definitions()
    };
    let mut objects = [(caster, &window.caster), (other, &window.opponent)]
        .into_iter()
        .flat_map(|(owner, entries)| {
            entries
                .iter()
                .map(move |name| object(name, owner, Battlefield))
        })
        .collect::<Vec<_>>();
    if let Some(reply) = &window.response {
        objects.push(object(&reply.card, other, Hand));
        objects.extend(
            reply
                .lands
                .iter()
                .map(|land| object(land, other, Battlefield)),
        );
    }
    let mut g = fixture(&defs, &window.name, caster, 20, objects);
    let view = g.view(caster);
    let hand = id(&view, CARD, caster, Hand);
    let target = id(&view, &window.target, other, Battlefield);
    let prompt = g.query_cast(caster, hand);
    assert!(!prompt.mana_payable);
    assert_eq!(prompt.target_count, TargetCount::default());
    assert_eq!(prompt.cost.generic, 1);
    assert_eq!(prompt.cost.required, BLACK);
    let mut targets = prompt
        .targets
        .iter()
        .map(|target| {
            let Target::Object(id) = target else {
                panic!("expected a permanent")
            };
            view.characteristics[id].name.clone()
        })
        .collect::<Vec<_>>();
    targets.sort_unstable();
    assert_eq!(targets, window.targets);
    assert_eq!(view.mana_values[&target], window.mana_value);

    let revision = g.0.revision;
    let abilities = swarm_mana(&g, caster);
    for illegal in [
        Target::Player(other),
        Target::Object(Id(4)),
        Target::Object(Id(3)),
    ]
    .into_iter()
    .chain(
        view.state
            .public_objects
            .iter()
            .map(|o| Target::Object(o.id))
            .filter(|t| !prompt.targets.contains(t)),
    ) {
        g.reject(
            caster,
            revision,
            staged(cast(hand.0, illegal, PRINTED), abilities.clone()),
        );
    }
    let stack = confirm_cast(&mut g, caster, hand, target);
    let mut announced = checkpoint(&g, caster, target, &window.target);
    assert_eq!(announced["life"], json!([20, 20]));
    announced["candidates"] = json!(targets);
    announced["target"] = json!(window.target);
    announced["spell_mana_value"] = json!(g.view(caster).mana_values[&stack]);
    announced["mana_paid"] = json!(PRINTED.iter().sum::<u16>());
    announced["black_paid"] = json!(PRINTED[Mana::Black.index()]);

    let mut after_response = Value::Null;
    if let Some(reply) = &window.response {
        g.pass();
        let view = g.view(other);
        let spell = id(&view, &reply.card, other, Hand);
        let lands: Vec<_> = reply
            .lands
            .iter()
            .map(|land| {
                let mana = match land.as_str() {
                    "Forest" => Mana::Green,
                    "Mountain" => Mana::Red,
                    "Island" => Mana::Blue,
                    "Plains" => Mana::White,
                    _ => panic!("unexpected reply land"),
                };
                (land.as_str(), mana)
            })
            .collect();
        let mut payment = [0; 6];
        for &(_, color) in &lands {
            payment[color.index()] += 1;
        }
        let action = if reply.targets_permanent {
            cast(spell.0, Target::Object(target), payment)
        } else {
            Action::CastSpell { spell, payment }
        };
        g.act(staged(action, mana(&g, other, &lands)));
        g.pair();
        assert_eq!(g.top(caster), stack);
        after_response = checkpoint(&g, caster, target, &window.target);
        assert_eq!(after_response["life"], json!([20, 20]));
    }

    g.pair();
    let view = g.view(caster);
    assert!(view.stack.is_empty());
    assert_ne!(id(&view, CARD, caster, Graveyard), stack);
    let end = checkpoint(&g, caster, target, &window.target);
    assert_eq!(end["target_zone"], json!(window.destination));
    assert_eq!(end["life"], json!([20 - window.life_loss, 20]));
    assert_eq!(
        view.turn.unwrap().life_lost_this_turn[caster.index()],
        window.life_loss > 0
    );
    assert_eq!(end["same_target"], json!(window.destination == Battlefield));
    assert_eq!(end["target_tapped"], json!(window.name == "regeneration"));

    let recording = replay(&g, stock);
    write(
        "SWARM_PROJECTIONS",
        &recording.case.name,
        &serde_json::to_vec(
            &json!({ "cast": announced, "after_response": after_response, "final": end }),
        )
        .unwrap(),
    );
}

#[test]
fn paired_printed_cast_and_resolution_windows() {
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/feed-the-swarm/windows.json"
    ))
    .unwrap();
    for caster in SEATS {
        for window in &windows {
            run_window(caster, window);
        }
    }
}

#[test]
fn sorcery_timing_no_target_and_generalist_staged_cast() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            "ordinary-bot",
            actor,
            20,
            [object(BEARS, other, Battlefield), object(CARD, actor, Hand)],
        );
        let view = g.view(actor);
        let target = id(&view, BEARS, other, Battlefield);
        let spell = id(&view, CARD, actor, Hand);
        let abilities = swarm_mana(&g, actor);
        g.bot(&staged(
            cast(spell.0, Target::Object(target), PRINTED),
            abilities.clone(),
        ));
        assert_eq!(g.view(actor).state.life, [20; 2]);
        let spell = id(&g.view(actor), CARD, actor, Hand);
        let second = staged(cast(spell.0, Target::Object(target), PRINTED), abilities);
        assert!(matches!(
            g.game().cast_prompt_for_payment(actor, spell, true),
            Err(Error::Timing)
        ));
        g.reject(actor, g.0.revision, second);
        g.pair();
        assert_eq!(g.view(actor).state.life[actor.index()], 18);
        assert!(
            !g.game()
                .priority_prompt_for_payment(actor, true)
                .unwrap()
                .spells
                .contains(&spell)
        );
        g.bot(&Action::Pass);
        replay(&g, true);

        let mut g = fixture(
            &defs,
            "off-turn",
            actor,
            20,
            [
                object(CARD, other, Hand),
                object(BEARS, actor, Battlefield),
                object("Swamp", other, Battlefield),
                object("Plains", other, Battlefield),
            ],
        );
        g.pass();
        let view = g.view(other);
        let spell = id(&view, CARD, other, Hand);
        let target = id(&view, BEARS, actor, Battlefield);
        assert!(matches!(
            g.game().cast_prompt_for_payment(other, spell, true),
            Err(Error::Timing)
        ));
        g.reject(
            other,
            g.0.revision,
            staged(
                cast(spell.0, Target::Object(target), PRINTED),
                swarm_mana(&g, other),
            ),
        );
        replay(&g, true);
    }
}

#[test]
fn opponent_control_is_checked_in_both_directions_independently_of_ownership() {
    let defs = support_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            "changed-controller",
            actor,
            20,
            [
                object(BEARS, actor, Battlefield),
                object(CHANGE_CONTROL, actor, Hand),
                object("Island", actor, Battlefield),
                object(CHANGE_CONTROL, other, Hand),
                object("Island", other, Battlefield),
            ],
        );
        let view = g.view(actor);
        let target = id(&view, BEARS, actor, Battlefield);
        let hand = id(&view, CARD, actor, Hand);
        assert!(
            !g.game()
                .priority_prompt_for_payment(actor, true)
                .unwrap()
                .spells
                .contains(&hand)
        );
        g.pass();
        let theft = id(&g.view(other), CHANGE_CONTROL, other, Hand);
        g.act(staged(
            cast(theft.0, Target::Object(target), BLUE),
            mana(&g, other, &[("Island", Mana::Blue)]),
        ));
        g.pair();
        assert_eq!(g.query_cast(actor, hand).targets, [Target::Object(target)]);
        confirm_cast(&mut g, actor, hand, target);
        let repossess = id(&g.view(actor), CHANGE_CONTROL, actor, Hand);
        g.act(staged(
            cast(repossess.0, Target::Object(target), BLUE),
            mana(&g, actor, &[("Island", Mana::Blue)]),
        ));
        g.pair();
        assert_eq!(id(&g.view(actor), BEARS, actor, Battlefield), target);
        g.pair();
        assert_eq!(id(&g.view(actor), BEARS, actor, Battlefield), target);
        assert_eq!(g.view(actor).state.life, [20; 2]);
        assert_eq!(public(&g.view(actor), CARD, Graveyard), 1);
        replay(&g, false);
    }
}

#[test]
fn type_changes_open_and_close_the_target_window() {
    let defs = support_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            "changed-type",
            actor,
            20,
            [
                object("Forest", other, Battlefield),
                object("Island", actor, Battlefield),
                object("Island", other, Battlefield),
                object(ANIMATE, actor, Hand),
                object(DEANIMATE, other, Hand),
            ],
        );
        let view = g.view(actor);
        let target = id(&view, "Forest", other, Battlefield);
        let hand = id(&view, CARD, actor, Hand);
        assert!(
            !g.game()
                .priority_prompt_for_payment(actor, true)
                .unwrap()
                .spells
                .contains(&hand)
        );
        let animate = id(&view, ANIMATE, actor, Hand);
        g.act(staged(
            cast(animate.0, Target::Object(target), BLUE),
            mana(&g, actor, &[("Island", Mana::Blue)]),
        ));
        g.pair();
        assert_eq!(g.query_cast(actor, hand).targets, [Target::Object(target)]);
        confirm_cast(&mut g, actor, hand, target);
        g.pass();
        let deanimate = id(&g.view(other), DEANIMATE, other, Hand);
        g.act(staged(
            cast(deanimate.0, Target::Object(target), BLUE),
            mana(&g, other, &[("Island", Mana::Blue)]),
        ));
        g.pair();
        assert_eq!(
            g.view(actor).characteristics[&target].types,
            [CardType::Land].into()
        );
        g.pair();
        assert_eq!(id(&g.view(actor), "Forest", other, Battlefield), target);
        assert_eq!(g.view(actor).state.life, [20; 2]);
        assert_eq!(public(&g.view(actor), CARD, Graveyard), 1);
        replay(&g, false);
    }
}

#[test]
fn lethal_loss_is_not_a_payment_and_uses_the_normal_game_end() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let other = actor.opponent();
        let mut g = fixture(
            &defs,
            "lethal-loss",
            actor,
            1,
            [object(BEARS, other, Battlefield)],
        );
        let view = g.view(actor);
        confirm_cast(
            &mut g,
            actor,
            id(&view, CARD, actor, Hand),
            id(&view, BEARS, other, Battlefield),
        );
        assert_eq!(g.view(actor).state.life[actor.index()], 1);
        g.pair();
        let view = g.view(actor);
        assert_eq!(view.state.life[actor.index()], -1);
        assert_eq!(view.progress, Progress::Winner(other));
        assert!(g.game().decision_actor().is_none());
        assert_eq!(public(&view, BEARS, Graveyard), 1);
        assert_eq!(public(&view, CARD, Graveyard), 1);
        replay(&g, true);
    }
}
