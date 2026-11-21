//! Brazen Borrower's two cast forms through paired Session seats.
use super::*;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;

const BORROWER: &str = "Brazen Borrower";
const THEFT: &str = "Petty Theft";
const GROUND: &str = "Grizzly Bears";
const FLIER: &str = "Ornithopter";
const PIKER: &str = "Goblin Piker";
const CRYPT: &str = "Tormod's Crypt";
const CARD: Id = Id(1);
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const TWO_BLUE: [u16; 6] = [0, 2, 0, 0, 0, 0];
const THREE_BLUE: [u16; 6] = [0, 3, 0, 0, 0, 0];
const SEATS: [Player; 2] = [Player::One, Player::Two];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Outcome {
    Availability,
    Resolve,
    Fizzle,
    Counter,
    Combat,
}

#[derive(Deserialize)]
struct Window {
    name: String,
    islands: usize,
    target: bool,
    result: Outcome,
}

fn fixture<'a>(defs: &'a Definitions, actor: Player, w: &Window) -> Fixture<'a> {
    let opponent = actor.opponent();
    let active = if w.result == Outcome::Combat {
        opponent
    } else {
        actor
    };
    let mut objects = vec![
        object(BORROWER, actor, Hand),
        object(GROUND, active, Battlefield),
        object("Forest", opponent, Battlefield),
    ];
    objects.extend((0..w.islands).map(|_| object("Island", actor, Battlefield)));
    if w.target {
        objects.push(object(PIKER, opponent, Battlefield));
    }
    if w.target && w.result != Outcome::Availability {
        objects.push(object(CRYPT, opponent, Battlefield));
    }
    match w.result {
        Outcome::Resolve => objects.push(object(BORROWER, actor, Exile)),
        Outcome::Fizzle => {
            objects.push(object("Mountain", opponent, Battlefield));
            objects.push(object(BOLT, opponent, Hand));
        }
        Outcome::Counter => {
            objects.extend((0..2).map(|_| object("Island", opponent, Battlefield)));
            objects.push(object("Counterspell", opponent, Hand));
        }
        Outcome::Combat => objects.push(object(FLIER, opponent, Battlefield)),
        Outcome::Availability => {}
    }
    Fixture::with_source(
        defs,
        active,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Brazen Borrower windows v1".into(),
            file: "fixtures/brazen-borrower/windows.json".into(),
            method: format!("{}-{actor:?}", w.name),
            license: "project".into(),
        },
    )
}

fn by_name(view: &View, name: &str, zone: Zone) -> Id {
    view.state
        .public_objects
        .iter()
        .chain(&view.state.own_hand)
        .find(|o| o.card == name && o.zone == zone)
        .unwrap_or_else(|| panic!("expected {name} in {zone:?}"))
        .id
}

fn sources(view: &View, owner: Player, card: &str, mana: Mana, count: usize) -> Vec<ManaUse> {
    let result: Vec<_> = view
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Battlefield && o.controller == owner && !o.tapped && o.card == card)
        .take(count)
        .map(|o| ManaUse { source: o.id, mana })
        .collect();
    assert_eq!(result.len(), count);
    result
}

fn target_names(view: &View, prompt: &CastPrompt) -> Vec<String> {
    let mut names: Vec<_> = prompt
        .targets
        .iter()
        .map(|target| {
            let Target::Object(id) = target else {
                panic!("expected a permanent")
            };
            let object = view
                .state
                .public_objects
                .iter()
                .find(|o| o.id == *id)
                .unwrap();
            assert_eq!(
                (object.zone, object.controller),
                (Battlefield, view.state.actor.opponent())
            );
            assert!(!view.characteristics[id].types.contains(&CardType::Land));
            object.card.clone()
        })
        .collect();
    names.sort();
    names
}

fn face(view: &View, id: Id) -> Value {
    let c = &view.characteristics[&id];
    json!({
        "name": c.name,
        "mana_value": view.mana_values[&id],
        "blue": c.colors == [Color::Blue].into(),
        "creature": c.types == [CardType::Creature].into(),
        "instant": c.types == [CardType::Instant].into(),
        "subtypes": c.subtypes,
    })
}

fn verify(game: &Fixture<'_>, projection: Option<Value>) {
    let active = game.0.game.as_ref().unwrap();
    let defs = game.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    let decoded = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(record, decoded);
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    for (index, decision) in &game.1 {
        assert_eq!(record.case.decisions[*index], *decision);
    }
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| game.view(p))
    );
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.stack, two.stack);
    }
    assert!(game.game().recorded_random_outcomes().is_empty());
    let export = |dir: &str, bytes: &[u8]| {
        if let Some(dir) = std::env::var_os(dir) {
            let path = Path::new(&dir).join(format!("{}.json", record.case.name));
            std::fs::write(path, bytes).unwrap();
        }
    };
    export("BORROWER_RECORDINGS", &bytes);
    if let Some(projection) = projection {
        export(
            "BORROWER_PROJECTIONS",
            &serde_json::to_vec_pretty(&projection).unwrap(),
        );
    }
}

fn normal_cast(game: &mut Fixture<'_>, actor: Player, card: Id) -> (Id, Value) {
    let view = game.view(actor);
    let mana = sources(&view, actor, "Island", Mana::Blue, 3);
    let action = Action::CastCreature {
        spell: card,
        payment: THREE_BLUE,
    };
    let prompt = game
        .game()
        .creature_cast_prompt_for_payment(actor, card, true)
        .unwrap();
    assert_eq!((prompt.cost.generic, prompt.cost.required), (1, TWO_BLUE));
    game.reject(
        actor,
        game.0.revision,
        staged(action.clone(), mana[..2].to_vec()),
    );
    game.act(staged(action, mana));
    let spell = game.top(actor);
    assert_ne!(spell, card);
    assert!(game.view(actor).adventure_permissions.is_empty());
    assert_eq!(game.game().object_faces(spell).unwrap().effective, BORROWER);
    let face = face(&game.view(actor), spell);
    assert_eq!(face, normal_face());
    game.pair();
    let view = game.view(actor);
    let body = by_name(&view, BORROWER, Battlefield);
    let stats = view.creatures.iter().find(|c| c.object == body).unwrap();
    assert_ne!(body, spell);
    assert_eq!((stats.power, stats.toughness), (3, 1));
    let abilities = &view.characteristics[&body].abilities;
    assert!(abilities.contains("Flying") && abilities.contains("Flash"));
    (
        body,
        json!({
            "stack": face,
            "stats": [stats.power, stats.toughness],
            "flying": abilities.contains("Flying"),
            "flash": abilities.contains("Flash"),
            "payment": THREE_BLUE,
        }),
    )
}

fn normal_face() -> Value {
    json!({
        "name": BORROWER, "mana_value": 3, "blue": true,
        "creature": true, "instant": false, "subtypes": ["Faerie", "Rogue"],
    })
}

#[test]
fn borrower_paired_cast_availability_resolution_and_combat() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/brazen-borrower/windows.json"
    ))
    .unwrap();
    assert_eq!(defs.adventure(BORROWER), Some(THEFT));
    assert!(
        Game::with_turns(
            &defs,
            &Setup {
                active: Player::One,
                life: [20; 2],
                objects: vec![object(THEFT, Player::One, Hand)],
            }
        )
        .is_err()
    );
    for w in &windows {
        for actor in SEATS {
            window(&defs, w, actor);
        }
    }
}

fn window(defs: &Definitions, w: &Window, actor: Player) {
    let opponent = actor.opponent();
    let mut game = fixture(defs, actor, w);
    if w.result == Outcome::Combat {
        assert_eq!(game.game().decision_actor(), Some(opponent));
        game.pass();
    }
    let view = game.view(actor);
    assert_eq!(face(&view, CARD), normal_face());
    assert!(!game.view(opponent).characteristics.contains_key(&CARD));
    let Prompt::Priority(priority) = game
        .0
        .observe_for_payment(actor, true)
        .unwrap()
        .prompt
        .unwrap()
    else {
        panic!("expected priority")
    };
    assert!(priority.creature_spells.contains(&CARD));
    let announcement_prompt = game.query_cast(actor, CARD);
    assert_eq!(announcement_prompt.adventure.as_deref(), Some(THEFT));
    assert_eq!(announcement_prompt.target_count, TargetCount::default());
    assert_eq!(
        (
            announcement_prompt.cost.generic,
            announcement_prompt.cost.required
        ),
        (1, BLUE)
    );
    let targets = target_names(&view, &announcement_prompt);
    let expected = match (w.target, w.result) {
        (true, Outcome::Availability) => vec![PIKER],
        (true, _) => vec![PIKER, CRYPT],
        (false, Outcome::Combat) => vec![GROUND, FLIER],
        _ => vec![],
    };
    assert_eq!(targets, expected);
    assert_eq!(priority.spells.contains(&CARD), !targets.is_empty());
    assert_eq!(
        priority.adventure_spells.get(&CARD).map(String::as_str),
        (!targets.is_empty()).then_some(THEFT)
    );
    assert!(!priority.untargeted_spells.contains(&CARD));
    assert!(
        game.game()
            .spell_cast_prompt_for_payment(actor, CARD, true)
            .is_err()
    );

    let mana = sources(&view, actor, "Island", Mana::Blue, w.islands);
    let available = [0, u16::try_from(w.islands).unwrap(), 0, 0, 0, 0];
    let creature_cost = game
        .game()
        .creature_cast_prompt_for_payment(actor, CARD, true)
        .unwrap()
        .cost;
    let payable = [
        creature_cost.mana_payment(available).is_some(),
        !targets.is_empty() && announcement_prompt.cost.mana_payment(available).is_some(),
    ];
    let mut trace =
        json!({ "initial": { "hand": face(&view, CARD), "targets": targets, "payable": payable } });

    match w.result {
        Outcome::Availability => {
            for source in mana {
                game.act(Action::TapForMana {
                    source: source.source,
                });
            }
            let funded = game.game().priority_prompt(actor).unwrap();
            assert_eq!(
                [
                    funded.creature_spells.contains(&CARD),
                    funded.spells.contains(&CARD)
                ],
                payable
            );
        }
        Outcome::Combat => {
            let (body, projection) = normal_cast(&mut game, actor, CARD);
            trace["creature"] = projection;
            let view = game.view(actor);
            let ground = by_name(&view, GROUND, Battlefield);
            let flier = by_name(&view, FLIER, Battlefield);
            game.pair(); // main to beginning of combat
            game.pair(); // declare attackers
            game.act(Action::DeclareAttackers {
                attackers: vec![ground, flier],
            });
            game.pair(); // declare blockers
            let Some(TurnPrompt::Blockers(blocks)) = game.game().turn_prompt(actor).unwrap() else {
                panic!("expected declare blockers")
            };
            let legal = Block {
                blocker: body,
                attacker: flier,
            };
            assert_eq!(blocks.legal_pairs.as_slice(), std::slice::from_ref(&legal));
            game.reject(
                actor,
                game.0.revision,
                Action::DeclareBlockers {
                    blocks: vec![Block {
                        blocker: body,
                        attacker: ground,
                    }],
                },
            );
            game.act(Action::DeclareBlockers {
                blocks: vec![legal],
            });
            trace["blockable_attackers"] = json!([FLIER]);
        }
        Outcome::Resolve | Outcome::Fizzle | Outcome::Counter => {
            let target = by_name(&view, PIKER, Battlefield);
            let old = if w.result == Outcome::Resolve {
                Some(by_name(&view, BORROWER, Exile))
            } else {
                None
            };
            let action = cast_theft(CARD, target);
            let announcement = action.clone().with_mana_allocation([0; 6]).unwrap();
            let query = Query::ManaPayment {
                action: Box::new(announcement),
                abilities: mana[..2].to_vec(),
            };
            let Prompt::ManaPayment(preview) = game
                .0
                .query_for_payment(game.0.revision, actor, query, true)
                .unwrap()
            else {
                panic!("expected mana payment")
            };
            assert_eq!(preview.cost, announcement_prompt.cost);
            assert_eq!(preview.available, TWO_BLUE);
            assert_eq!(preview.adventure.as_deref(), Some(THEFT));
            for illegal in [
                by_name(&view, GROUND, Battlefield),
                by_name(&view, "Forest", Battlefield),
                Id(99_999),
            ] {
                game.reject(
                    actor,
                    game.0.revision,
                    staged(cast_theft(CARD, illegal), mana[..2].to_vec()),
                );
            }
            game.reject(
                actor,
                game.0.revision,
                staged(action.clone(), mana[..1].to_vec()),
            );
            game.reject(
                opponent,
                game.0.revision,
                staged(action.clone(), mana[..2].to_vec()),
            );
            game.reject(
                actor,
                game.0.revision + 1,
                staged(action.clone(), mana[..2].to_vec()),
            );
            game.act(staged(action, mana[..2].to_vec()));
            let spell = game.top(actor);
            assert_ne!(spell, CARD);
            let faces = game.game().object_faces(spell).unwrap();
            assert_eq!(
                (faces.original, faces.underlying, faces.effective),
                (BORROWER, BORROWER, THEFT)
            );
            let stack = game.view(opponent);
            assert!(
                matches!(stack.stack.last().unwrap().kind, SpellKind::Targeted {
                target: Target::Object(t), effect: Effect::ReturnOpponentNonlandPermanent,
            } if t == target)
            );
            assert_eq!(
                face(&stack, spell),
                json!({
                    "name": THEFT, "mana_value": 2, "blue": true,
                    "creature": false, "instant": true, "subtypes": ["Adventure"],
                })
            );
            trace["adventure"] =
                json!({"stack": face(&stack, spell), "target": PIKER, "payment": TWO_BLUE});

            if w.result != Outcome::Resolve {
                game.pass();
                let view = game.view(opponent);
                let (name, target, payment, lands) = if w.result == Outcome::Fizzle {
                    (
                        BOLT,
                        target,
                        RED,
                        sources(&view, opponent, "Mountain", Mana::Red, 1),
                    )
                } else {
                    (
                        "Counterspell",
                        spell,
                        TWO_BLUE,
                        sources(&view, opponent, "Island", Mana::Blue, 2),
                    )
                };
                let id = by_name(&view, name, Hand);
                assert!(
                    game.query_cast(opponent, id)
                        .targets
                        .contains(&Target::Object(target))
                );
                game.act(staged(cast(id.0, Target::Object(target), payment), lands));
                game.pair();
            }
            if w.result != Outcome::Counter {
                game.pair();
            }
            let own = game.view(actor);
            let other = game.view(opponent);
            assert!(own.stack.is_empty());
            let success = w.result == Outcome::Resolve;
            let zone = if success { Exile } else { Graveyard };
            let departed = if success {
                let (&id, &permitted) = own.adventure_permissions.first_key_value().unwrap();
                assert_eq!(own.adventure_permissions.len(), 1);
                assert_eq!(permitted, actor);
                assert!(
                    own.state
                        .public_objects
                        .iter()
                        .any(|o| o.id == id && o.card == BORROWER && o.zone == Exile)
                );
                id
            } else {
                assert!(own.adventure_permissions.is_empty());
                by_name(&own, BORROWER, Graveyard)
            };
            assert_eq!(own.adventure_permissions, other.adventure_permissions);
            assert_ne!(departed, spell);
            assert_eq!(face(&own, departed), normal_face());
            let normal = game
                .game()
                .creature_cast_prompt_for_payment(actor, departed, true)
                .is_ok();
            let adventure = game
                .game()
                .cast_prompt_for_payment(actor, departed, true)
                .is_ok();
            assert_eq!([normal, adventure], [success, false]);
            let target_zone = match w.result {
                Outcome::Resolve => Hand,
                Outcome::Fizzle => Graveyard,
                _ => Battlefield,
            };
            let final_target = by_name(&other, PIKER, target_zone);
            if target_zone == Hand {
                assert!(!own.characteristics.contains_key(&final_target));
            }
            assert_eq!(target == final_target, target_zone == Battlefield);
            assert!(
                own.state
                    .public_objects
                    .iter()
                    .any(|o| o.card == CRYPT && o.zone == Battlefield)
            );
            trace["departed"] = json!({
                "face": face(&own, departed),
                "zone": zone, "playable": [normal, adventure], "target_zone": target_zone,
            });
            if let Some(old) = old {
                assert!(
                    game.game()
                        .creature_cast_prompt_for_payment(actor, old, true)
                        .is_err()
                );
                assert!(
                    game.game()
                        .cast_prompt_for_payment(actor, old, true)
                        .is_err()
                );
                game.reject(
                    actor,
                    game.0.revision,
                    staged(
                        cast_theft(departed, by_name(&own, CRYPT, Battlefield)),
                        mana[2..4].to_vec(),
                    ),
                );
                let (_, creature) = normal_cast(&mut game, actor, departed);
                trace["creature"] = creature;
                assert_eq!(by_name(&game.view(actor), BORROWER, Exile), old);
            }
        }
    }
    verify(&game, Some(trace));
}

fn cast_theft(card: Id, target: Id) -> Action {
    cast(card.0, Target::Object(target), TWO_BLUE)
}

#[test]
fn borrower_bot_bounces_its_own_stolen_card_and_flashes_from_exile() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in SEATS {
        let opponent = actor.opponent();
        let mut objects = vec![
            object(BORROWER, actor, Hand),
            object(GROUND, actor, Battlefield),
            object("Gilded Drake", opponent, Hand),
            object("Island", opponent, Battlefield),
            object("Island", opponent, Battlefield),
        ];
        objects.extend((0..5).map(|_| object("Island", actor, Battlefield)));
        let mut game = Fixture::new(
            &defs,
            &format!("borrower-bot-stolen-{actor:?}"),
            opponent,
            [20; 2],
            objects,
        );
        game.act(staged(
            Action::CastCreature {
                spell: Id(3),
                payment: TWO_BLUE,
            },
            vec![use_mana(4, Mana::Blue), use_mana(5, Mana::Blue)],
        ));
        game.pair();
        let Some(Prompt::TriggerTarget(prompt)) = game.0.observe(opponent).unwrap().prompt else {
            panic!("expected Gilded Drake's trigger")
        };
        let stolen = Id(2);
        game.act(Action::ChooseTriggerTarget {
            ability: prompt.ability.object,
            target: Some(Target::Object(stolen)),
        });
        game.pair();
        game.pass();
        let view = game.view(actor);
        let permanent = view
            .state
            .public_objects
            .iter()
            .find(|o| o.id == stolen)
            .unwrap();
        assert_eq!((permanent.owner, permanent.controller), (actor, opponent));
        assert_eq!(
            game.query_cast(actor, CARD).targets,
            [Target::Object(stolen)]
        );
        game.bot(&staged(
            cast_theft(CARD, stolen),
            sources(&view, actor, "Island", Mana::Blue, 2),
        ));
        game.pair();
        let view = game.view(actor);
        let returned = by_name(&view, GROUND, Hand);
        assert_ne!(returned, stolen);
        assert!(!game.view(opponent).characteristics.contains_key(&returned));
        let exile = by_name(&view, BORROWER, Exile);
        assert_eq!(view.adventure_permissions.get(&exile), Some(&actor));
        assert_eq!(view.state.priority, opponent);
        game.pass();
        game.bot(&staged(
            Action::CastCreature {
                spell: exile,
                payment: THREE_BLUE,
            },
            sources(&game.view(actor), actor, "Island", Mana::Blue, 3),
        ));
        game.pair();
        assert_eq!(game.view(actor).state.priority, opponent);
        by_name(&game.view(actor), BORROWER, Battlefield);
        verify(&game, None);
    }
}

#[test]
fn borrower_rechecks_current_control_types_and_protection() {
    use mtg_core::game::continuous::Duration;
    use mtg_core::game::layers::Change;

    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Instant Control Fixture".into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::GainControlOfPermanent {
                types: [CardType::Creature].into(),
                untap: false,
            },
        },
    );
    defs.insert(
        "Land Type Fixture".into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::ChangeCharacteristics {
                target_type: Some(CardType::Creature),
                changes: vec![Change::Types {
                    add: [CardType::Land].into(),
                    remove: Default::default(),
                }],
                duration: Duration::UntilCleanup,
            },
        },
    );
    defs.set_targeting_restrictions(
        FLIER,
        vec![TargetingRestriction::ProtectionFromCardTypes(
            [CardType::Instant].into(),
        )],
    )
    .unwrap();
    defs.set_targeting_restrictions(
        PIKER,
        vec![TargetingRestriction::ProtectionFromCardTypes(
            [CardType::Creature].into(),
        )],
    )
    .unwrap();
    for actor in SEATS {
        let opponent = actor.opponent();
        for response in ["Instant Control Fixture", "Land Type Fixture"] {
            let mut game = Fixture::new(
                &defs,
                &format!("borrower-{response}-{actor:?}"),
                actor,
                [20; 2],
                vec![
                    object(BORROWER, actor, Hand),
                    object(PIKER, opponent, Battlefield),
                    object(FLIER, opponent, Battlefield),
                    object(response, actor, Hand),
                    object("Island", actor, Battlefield),
                    object("Island", actor, Battlefield),
                ],
            );
            let piker = Id(2);
            assert_eq!(
                game.query_cast(actor, CARD).targets,
                [Target::Object(piker)]
            );
            game.reject(
                actor,
                game.0.revision,
                staged(
                    cast_theft(CARD, Id(3)),
                    vec![use_mana(5, Mana::Blue), use_mana(6, Mana::Blue)],
                ),
            );
            game.act(staged(
                cast_theft(CARD, piker),
                vec![use_mana(5, Mana::Blue), use_mana(6, Mana::Blue)],
            ));
            game.act(cast(4, Target::Object(piker), [0; 6]));
            game.pair();
            let view = game.view(actor);
            let live = &view.characteristics[&piker];
            assert_eq!(
                live.controller == actor,
                response == "Instant Control Fixture"
            );
            assert_eq!(
                live.types.contains(&CardType::Land),
                response == "Land Type Fixture"
            );
            game.pair();
            let view = game.view(actor);
            assert!(view.adventure_permissions.is_empty());
            assert_eq!(by_name(&view, PIKER, Battlefield), piker);
            by_name(&view, BORROWER, Graveyard);
            verify(&game, None);
        }
    }
}

#[test]
fn borrower_copied_adventure_targets_for_its_controller_and_grants_no_permission() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let copy_spell = "Copy Adventure Fixture";
    defs.insert(
        copy_spell.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::CopyInstantOrSorcery {
                count: 1,
                may_choose_new_targets: true,
            },
        },
    );
    for actor in SEATS {
        let opponent = actor.opponent();
        let mut game = Fixture::new(
            &defs,
            &format!("borrower-copied-{actor:?}"),
            actor,
            [20; 2],
            vec![
                object(BORROWER, actor, Hand),
                object(PIKER, opponent, Battlefield),
                object(GROUND, actor, Battlefield),
                object(copy_spell, opponent, Hand),
                object("Island", actor, Battlefield),
                object("Island", actor, Battlefield),
            ],
        );
        game.act(staged(
            cast_theft(CARD, Id(2)),
            vec![use_mana(5, Mana::Blue), use_mana(6, Mana::Blue)],
        ));
        let physical = game.top(actor);
        game.pass();
        game.act(cast(4, Target::Object(physical), [0; 6]));
        game.pair();
        let Some(ResolutionPrompt::CopyTarget {
            original, targets, ..
        }) = game.game().resolution_prompt(opponent).unwrap()
        else {
            panic!("expected a copy target choice")
        };
        assert_eq!(original.object, physical);
        assert_eq!(targets, [Target::Object(Id(3))]);
        game.act(Action::Resolve {
            choice: ResolutionChoice::CopyTarget {
                target: Some(Target::Object(Id(3))),
            },
        });
        let copy = game.top(actor);
        assert_ne!(copy, physical);
        let view = game.view(actor);
        assert_eq!(view.stack.last().unwrap().controller, opponent);
        assert_eq!(view.characteristics[&copy].name, THEFT);
        assert_eq!(
            view.characteristics[&copy].subtypes,
            ["Adventure".into()].into()
        );
        game.pair();
        let view = game.view(actor);
        assert!(view.adventure_permissions.is_empty());
        assert!(
            !view
                .state
                .public_objects
                .iter()
                .any(|o| o.card == THEFT && o.id != physical)
        );
        by_name(&view, GROUND, Hand);
        game.pair();
        let view = game.view(actor);
        assert_eq!(
            view.adventure_permissions,
            [(by_name(&view, BORROWER, Exile), actor)].into()
        );
        by_name(&game.view(opponent), PIKER, Hand);
        verify(&game, None);
    }
}
