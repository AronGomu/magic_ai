use super::super::*;
use Player::{One as A, Two as B};

#[test]
fn in_place_transform_keeps_counters_damage_control_and_layers() {
    let front = "Front";
    let back = "Back";
    let mut defs = Definitions::from([
        (
            front.into(),
            Definition::Creature {
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                additional_types: BTreeSet::new(),
                keywords: BTreeSet::new(),
                abilities: CreatureAbilities::default(),
            },
        ),
        (
            back.into(),
            Definition::CreatureBackFace {
                front_face: front.into(),
                stats: Stats::Fixed {
                    power: 3,
                    toughness: 2,
                },
                keywords: [Keyword::Flying].into(),
            },
        ),
        (
            "Hit".into(),
            Definition::Spell {
                timing: SpellTiming::Sorcery,
                cost: ManaCost::default(),
                instructions: vec![],
            },
        ),
    ]);
    defs.set_phase_watchers(
        front,
        vec![PhaseWatcher {
            event: PhaseEvent::Upkeep,
            ability: PhaseAbility::Instructions(vec![
                Instruction::LookAtTopMayRevealAndTransformSource,
            ]),
        }],
    )
    .unwrap();
    let setup = Setup {
        active: B,
        life: [20; 2],
        objects: vec![
            SetupObject {
                card: front.into(),
                owner: A,
                zone: Zone::Battlefield,
            },
            SetupObject {
                card: "Hit".into(),
                owner: B,
                zone: Zone::Library,
            },
        ],
    };
    let mut game = Game::with_turns(&defs, &setup).unwrap();
    let s = &mut game.snapshot;
    let source = ObjectId(1);
    continuous::install(
        &defs,
        s,
        source,
        B,
        continuous::Selection::Source,
        vec![
            layers::Change::Control(B),
            layers::Change::ModifyStats(1, 1),
        ],
        continuous::Duration::Indefinite,
    )
    .unwrap();
    continuous::refresh(&defs, s).unwrap();
    s.state.objects.get_mut(&source).unwrap().tapped = true;
    s.state
        .add_permanent_counters(source, crate::CounterKind::PlusOnePlusOne, 1)
        .unwrap();
    s.damage.insert(source, 1);
    let mut expected = s.state.objects[&source].clone();
    assert_eq!(expected.controller, B);
    assert_eq!(expected.owner, A);
    expected.card = back.into();
    turns::start_upkeep_or_draw(&defs, s).unwrap();
    triggers::prepare(&defs, s).unwrap();
    assert_eq!(game.snapshot.stack[0].controller, B);
    resolve(&mut game);
    assert!(matches!(
        game.resolution_prompt(B).unwrap(),
        Some(ResolutionPrompt::RevealTop { card, would_transform: true, .. })
            if card.card == "Hit"
    ));
    game.act(
        B,
        &Action::Resolve {
            choice: ResolutionChoice::RevealTop { reveal: true },
        },
    )
    .unwrap();
    assert_eq!(game.snapshot.state.objects[&source], expected);
    assert_eq!(game.snapshot.damage[&source], 1);
    let view = game.observe(B);
    assert_eq!(
        view.creatures,
        [CreatureState {
            object: source,
            power: 5,
            toughness: 4,
            damage: 1
        }]
    );
    assert!(view.characteristics[&source].abilities.contains("Flying"));
    assert_eq!(view.revealed_cards, ["Hit"]);
}

fn defs() -> Definitions {
    let mut defs = Definitions::from([
        (
            "hunt".into(),
            Definition::Enchantment {
                static_abilities: [StaticAbility::PlayersCantGainLife].into(),
                cost: ManaCost::default(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        ),
        ("land".into(), Definition::BasicLand { mana: Mana::Blue }),
        (
            "stifle".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::CounterAbility,
            },
        ),
        (
            "sweep".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::DestroyArtifactsAndEnchantments {
                    life_per_destroyed: 2,
                }],
            },
        ),
    ]);
    defs.set_phase_watchers(
        "hunt",
        vec![
            PhaseWatcher {
                event: PhaseEvent::Upkeep,
                ability: PhaseAbility::DamageController { amount: 4 },
            },
            PhaseWatcher {
                event: PhaseEvent::EndStep,
                ability: PhaseAbility::RandomOpponentGainsControl,
            },
        ],
    )
    .unwrap();
    defs
}
fn setup(owner: Player, card: &str) -> Setup {
    let mut objects = vec![
        SetupObject {
            card: "hunt".into(),
            owner,
            zone: Zone::Battlefield,
        },
        SetupObject {
            card: card.into(),
            owner: A,
            zone: Zone::Hand,
        },
    ];
    for owner in [A, B] {
        objects.extend((0..4).map(|_| SetupObject {
            card: "land".into(),
            owner,
            zone: Zone::Library,
        }));
    }
    Setup {
        active: A,
        life: [20; 2],
        objects,
    }
}
fn step(g: &mut Game<'_>) {
    if g.snapshot.turn.as_ref().unwrap().pending == Some(turns::Pending::Attackers) {
        g.act(
            g.snapshot.active,
            &Action::DeclareAttackers { attackers: vec![] },
        )
        .unwrap();
    } else {
        g.act(g.snapshot.state.priority, &Action::Pass).unwrap();
    }
}
fn until(g: &mut Game<'_>, active: Player, step: Step) {
    for _ in 0..100 {
        if g.snapshot.active == active && g.snapshot.turn.as_ref().unwrap().step == step {
            return;
        }
        self::step(g);
    }
    panic!("did not reach step");
}
fn resolve(g: &mut Game<'_>) {
    step(g);
    step(g);
}

#[test]
fn end_step_targets_the_only_opponent_then_new_controller_gets_upkeep_damage() {
    let defs = defs();
    let mut g = Game::with_turns(&defs, &setup(A, "land")).unwrap();
    until(&mut g, A, Step::End);
    assert_eq!(g.snapshot.stack.len(), 1);
    let trigger = &g.snapshot.stack[0];
    assert_eq!(trigger.controller, A);
    assert!(matches!(
        trigger.kind,
        SpellKind::TargetedTrigger {
            source: ObjectId(1),
            target: Some(Target::Player(B)),
            effect: Effect::GainControlOfSource,
            ..
        }
    ));
    assert!(g.trigger_target_prompt(A).unwrap().is_none());
    resolve(&mut g);
    let source = &g.snapshot.state.objects[&ObjectId(1)];
    assert_eq!((source.owner, source.controller), (A, B));
    until(&mut g, B, Step::Upkeep);
    assert_eq!(g.snapshot.stack.len(), 1);
    assert_eq!(g.snapshot.stack[0].controller, B);
    resolve(&mut g);
    assert_eq!(g.snapshot.state.life, [20, 16]);
    until(&mut g, B, Step::End);
    resolve(&mut g);
    assert_eq!(g.snapshot.state.objects[&ObjectId(1)].controller, A);
    until(&mut g, A, Step::Upkeep);
    resolve(&mut g);
    assert_eq!(g.snapshot.state.life, [16, 16]);
}

#[test]
fn stifling_end_step_keeps_control_and_source_departure_does_not_return_it() {
    let defs = defs();
    for card in ["stifle", "sweep"] {
        let mut g = Game::with_turns(&defs, &setup(A, card)).unwrap();
        until(&mut g, A, Step::End);
        let trigger = g.snapshot.stack[0].object;
        let action = if card == "stifle" {
            Action::Cast {
                spell: ObjectId(2),
                target: Target::Object(trigger),
                payment: [0; 6],
            }
        } else {
            Action::CastSpell {
                spell: ObjectId(2),
                payment: [0; 6],
            }
        };
        g.act(A, &action).unwrap();
        resolve(&mut g);
        if card == "stifle" {
            assert!(g.snapshot.stack.is_empty());
            assert_eq!(g.snapshot.state.objects[&ObjectId(1)].controller, A);
        } else {
            assert_eq!(g.snapshot.state.life, [22, 20]);
            resolve(&mut g);
            let object = g
                .snapshot
                .state
                .objects
                .values()
                .find(|o| o.card == "hunt")
                .unwrap();
            assert_eq!(
                (object.zone, object.owner, object.controller),
                (Zone::Graveyard, A, A)
            );
        }
    }
}

#[test]
fn source_departure_does_not_cancel_upkeep_damage_to_captured_controller() {
    let defs = defs();
    let mut g = Game::with_turns(&defs, &setup(B, "sweep")).unwrap();
    until(&mut g, B, Step::Upkeep);
    assert_eq!(g.snapshot.stack.len(), 1);
    g.act(B, &Action::Pass).unwrap();
    g.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(2),
            payment: [0; 6],
        },
    )
    .unwrap();
    resolve(&mut g);
    assert_eq!(g.snapshot.state.life, [22, 20]);
    resolve(&mut g);
    assert_eq!(g.snapshot.state.life, [22, 16]);
}

#[test]
fn phase_metadata_round_trips_and_is_cleared_by_replacing_or_removing_source() {
    let mut defs = defs();
    assert_eq!(
        serde_json::from_slice::<Definitions>(&serde_json::to_vec(&defs).unwrap()).unwrap(),
        defs
    );
    let hunt = defs["hunt"].clone();
    defs.insert("hunt".into(), hunt);
    assert!(defs.phase_watchers("hunt").is_empty());
    assert!(defs.set_phase_watchers("missing", vec![]).is_err());
    assert!(defs.set_phase_watchers("stifle", vec![]).is_err());
    let mut defs = self::defs();
    defs.remove("hunt");
    assert!(defs.phase_watchers("hunt").is_empty());
    let mut defs = self::defs();
    defs.retain(|_, _| false);
    assert!(defs.phase_watchers("hunt").is_empty());
}
