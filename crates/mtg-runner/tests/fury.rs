use mtg_core::{
    ObjectId as Id, Player, Zone,
    game::{
        Action, AlternativePayment, AlternativePrompt, CastPayment, DamageAllocation, Game, Mana,
        Setup, SetupObject, SpellKind, Target,
    },
};

use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

fn act(game: &mut Game<'_>, decisions: &mut Vec<Decision>, actor: Player, action: Action) {
    game.act(actor, &action).unwrap();
    decisions.push(Decision { actor, action });
}

#[test]
fn fury_casts_for_mana_or_evoke_and_respects_entry_suppression() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for (evoke, suppressed, sacrifice_first) in [
            (false, false, false),
            (true, false, false),
            (true, false, true),
            (true, true, false),
        ] {
            let mut setup = Setup {
                active: actor,
                life: [20, 20],
                objects: [
                    ("Fury", actor, Zone::Hand),
                    ("Lightning Bolt", actor, Zone::Hand),
                    ("Ponder", actor, Zone::Hand),
                    ("Grizzly Bears", opponent, Zone::Battlefield),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            };
            if suppressed {
                setup.objects.push(SetupObject {
                    card: "Torpor Orb".into(),
                    owner: opponent,
                    zone: Zone::Battlefield,
                });
            }
            if !evoke {
                setup.objects.extend((0..5).map(|_| SetupObject {
                    card: "Mountain".into(),
                    owner: actor,
                    zone: Zone::Battlefield,
                }));
            }
            let mut game = Game::with_turns(&defs, &setup).unwrap();
            let mut decisions = Vec::new();
            let resolve = |game: &mut Game<'_>, decisions: &mut Vec<Decision>| {
                act(game, decisions, actor, Action::Pass);
                act(game, decisions, opponent, Action::Pass);
            };
            if evoke {
                let offer = game.creature_cast_prompt(actor, Id(1)).unwrap();
                assert!(matches!(offer.alternative.unwrap().choice,
                    AlternativePrompt::ExileCard { life: 0, candidates } if candidates == [Id(2)]));
                assert!(
                    game.priority_prompt(actor)
                        .unwrap()
                        .creature_spells
                        .contains(&Id(1))
                );
                let cast = |card| Action::CastSpellPaid {
                    spell: Id(1),
                    payment: CastPayment::Alternative(AlternativePayment::ExileCard { card }),
                };
                let before = game.observe(actor);
                assert!(game.act(actor, &cast(Id(3))).is_err());
                assert_eq!(game.observe(actor), before);
                act(&mut game, &mut decisions, actor, cast(Id(2)));
                assert!(
                    game.observe(actor)
                        .state
                        .public_objects
                        .iter()
                        .any(|o| o.card == "Lightning Bolt" && o.zone == Zone::Exile)
                );
            } else {
                for source in (5..10).map(Id) {
                    act(
                        &mut game,
                        &mut decisions,
                        actor,
                        Action::TapLand {
                            source,
                            mana: Mana::Red,
                        },
                    );
                }
                act(
                    &mut game,
                    &mut decisions,
                    actor,
                    Action::CastCreature {
                        spell: Id(1),
                        payment: [0, 0, 0, 5, 0, 0],
                    },
                );
            }
            assert_eq!(game.observe(actor).stack.len(), 1);
            resolve(&mut game, &mut decisions);
            if suppressed {
                assert!(game.observe(actor).stack.is_empty());
                assert!(game.trigger_target_prompt(actor).unwrap().is_none());
            } else {
                if evoke {
                    let prompt = game.trigger_prompt(actor).unwrap().unwrap();
                    assert_eq!(prompt.abilities.len(), 2);
                    let mut order = prompt.abilities;
                    order.sort_by_key(|item| {
                        matches!(item.kind, SpellKind::PendingTargetedTrigger { .. })
                            != sacrifice_first
                    });
                    act(
                        &mut game,
                        &mut decisions,
                        actor,
                        Action::OrderTriggers {
                            abilities: order.iter().map(|item| item.object).collect(),
                        },
                    );
                }
                let prompt = game.trigger_target_prompt(actor).unwrap().unwrap();
                assert_eq!(prompt.divided_damage, Some(4));
                assert!(prompt.targets.contains(&Target::Object(Id(4))));
                act(
                    &mut game,
                    &mut decisions,
                    actor,
                    Action::ChooseTriggerDamage {
                        ability: prompt.ability.object,
                        assignments: vec![DamageAllocation {
                            target: Id(4),
                            amount: 4,
                        }],
                    },
                );
                assert_eq!(game.observe(actor).stack.len(), if evoke { 2 } else { 1 });
                if sacrifice_first {
                    resolve(&mut game, &mut decisions);
                    let view = game.observe(actor);
                    assert!(
                        view.state
                            .public_objects
                            .iter()
                            .any(|o| o.card == "Fury" && o.zone == Zone::Graveyard)
                    );
                    assert!(
                        view.state
                            .public_objects
                            .iter()
                            .any(|o| o.id == Id(4) && o.zone == Zone::Battlefield)
                    );
                }
                resolve(&mut game, &mut decisions);
                assert!(
                    game.observe(actor)
                        .state
                        .public_objects
                        .iter()
                        .any(|o| o.card == "Grizzly Bears" && o.zone == Zone::Graveyard)
                );
                if evoke && !sacrifice_first {
                    resolve(&mut game, &mut decisions);
                }
            }
            let end = game.observe(actor);
            assert!(end.stack.is_empty());
            assert!(end.state.public_objects.iter().any(|o| o.card == "Fury"
                && o.zone
                    == if evoke && !suppressed {
                        Zone::Graveyard
                    } else {
                        Zone::Battlefield
                    }));
            let case = Case {
                schema: 5,
                flow: Flow::Turns,
                name: format!("fury-{actor:?}-{evoke}-{suppressed}-{sacrifice_first}"),
                source: Source {
                    engine: "official-rules".into(),
                    revision: "2026-11-06".into(),
                    file: "data/rules/MagicCompRules-20261106.txt".into(),
                    method: "603.3, 608.2, 702.74".into(),
                    license: "Rules referenced; project-owned scenario".into(),
                },
                setup: Some(setup),
                opening: None,
                random_outcomes: vec![],
                assertions: vec![Expected {
                    checkpoint: decisions.len(),
                    life: [20, 20],
                    stack_size: 0,
                    progress: mtg_core::game::Progress::Active,
                    step: None,
                    creatures: None,
                    hand_sizes: None,
                    library_sizes: None,
                }],
                decisions,
            };
            let recording = rules::execute(&case, &defs).unwrap();
            rules::verify(&recording, &defs).unwrap();
            assert_eq!(recording, rules::execute(&case, &defs).unwrap());
            assert_eq!(
                recording.checkpoints.last().unwrap().observations,
                [game.observe(Player::One), game.observe(Player::Two)]
            );
            if !suppressed {
                let mut changed = recording.clone();
                let assignments = changed
                    .case
                    .decisions
                    .iter_mut()
                    .find_map(|decision| match &mut decision.action {
                        Action::ChooseTriggerDamage { assignments, .. } => Some(assignments),
                        _ => None,
                    })
                    .unwrap();
                assignments.clear();
                assert!(rules::verify(&changed, &defs).is_err());
            }
            if let Some(dir) = std::env::var_os("MAGIC_FURY_REPLAYS") {
                use std::io::Write;
                let path = std::path::PathBuf::from(dir).join(format!("{}.json", case.name));
                std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(path)
                    .unwrap()
                    .write_all(&serde_json::to_vec(&recording).unwrap())
                    .unwrap();
            }
        }
    }
}
