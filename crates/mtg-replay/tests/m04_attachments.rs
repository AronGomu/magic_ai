#[path = "common/m04_attachments.rs"]
mod fixture;

use fixture::{AURA, BLUE, BODY, FORT, LAND};
use mtg_core::{ObjectId as Id, Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

const VEIL: &str = "Sheltering Vapor";
const GUARD: &str = "Porcelain Rook";
const RIFT: &str = "Shale Reworking";
const HIDING: &str = "Silent Pool";
const ANCHORED: &str = "Bright Sands";
const SHROUDED: &str = "Hushed Lark";

fn definitions(respond: bool) -> Definitions {
    let mut defs = fixture::definitions();
    let land = defs[LAND].clone();
    let body = defs[BODY].clone();
    for (name, definition, restriction) in [
        (HIDING, land.clone(), TargetingRestriction::Shroud),
        (
            ANCHORED,
            land,
            TargetingRestriction::ProtectionFromCardTypes([CardType::Artifact].into()),
        ),
        (SHROUDED, body.clone(), TargetingRestriction::Shroud),
        (
            GUARD,
            body,
            TargetingRestriction::ProtectionFromColors([Color::Blue].into()),
        ),
    ] {
        defs.insert(name.into(), definition);
        defs.set_targeting_restrictions(name, vec![restriction])
            .unwrap();
    }
    defs.insert(
        VEIL.into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::GrantTargetingRestrictionUntilEndOfTurn {
                restriction: TargetingRestriction::ProtectionFromCardTypes(if respond {
                    [CardType::Enchantment].into()
                } else {
                    [CardType::Enchantment, CardType::Artifact].into()
                }),
                player: false,
                permanents: true,
            }],
        },
    );
    defs.insert(
        RIFT.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::ChangeCharacteristics {
                target_type: Some(CardType::Land),
                changes: vec![layers::Change::Types {
                    add: [CardType::Artifact].into(),
                    remove: [CardType::Land].into(),
                }],
                duration: continuous::Duration::UntilCleanup,
            },
        },
    );
    defs
}

fn scenario(actor: Player, respond: bool) -> Case {
    let other = actor.opponent();
    let objects = [
        (AURA, actor, Zone::Hand),
        (FORT, actor, Zone::Hand),
        (BODY, actor, Zone::Battlefield),
        (BODY, other, Zone::Battlefield),
        (SHROUDED, actor, Zone::Battlefield),
        (GUARD, actor, Zone::Battlefield),
        (LAND, actor, Zone::Battlefield),
        (LAND, other, Zone::Battlefield),
        (HIDING, actor, Zone::Battlefield),
        (ANCHORED, actor, Zone::Battlefield),
        (VEIL, actor, Zone::Hand),
        (RIFT, other, Zone::Hand),
    ]
    .map(|(card, owner, zone)| SetupObject {
        card: card.into(),
        owner,
        zone,
    })
    .into();
    let mut decisions = vec![];
    let mut act = |actor, action| decisions.push(Decision { actor, action });
    act(
        actor,
        Action::TapLand {
            source: Id(7),
            mana: Mana::Blue,
        },
    );
    act(
        actor,
        Action::Cast {
            spell: Id(1),
            target: Target::Object(Id(3)),
            payment: BLUE,
        },
    );
    if respond {
        act(
            actor,
            Action::CastSpell {
                spell: Id(11),
                payment: [0; 6],
            },
        );
        act(actor, Action::Pass);
        act(other, Action::Pass);
    }
    act(actor, Action::Pass);
    act(other, Action::Pass);
    act(
        actor,
        Action::CastSpell {
            spell: Id(2),
            payment: [0; 6],
        },
    );
    act(actor, Action::Pass);
    act(other, Action::Pass);
    // Second mana from a land that is not itself a legal Fortify target.
    act(
        actor,
        Action::TapLand {
            source: Id(9),
            mana: Mana::Blue,
        },
    );
    let fort = if respond { Id(18) } else { Id(16) };
    act(
        actor,
        Action::Fortify {
            source: fort,
            target: Id(7),
            payment: BLUE,
        },
    );
    if respond {
        act(actor, Action::Pass);
        act(
            other,
            Action::Cast {
                spell: Id(12),
                target: Target::Object(Id(7)),
                payment: [0; 6],
            },
        );
        act(other, Action::Pass);
        act(actor, Action::Pass);
    }
    act(actor, Action::Pass);
    act(other, Action::Pass);
    if !respond {
        act(
            actor,
            Action::CastSpell {
                spell: Id(11),
                payment: [0; 6],
            },
        );
        act(actor, Action::Pass);
        act(other, Action::Pass);
    }
    Case {
        schema: 5,
        flow: Flow::Turns,
        name: format!("m04-attachment-{actor:?}-response-{respond}"),
        setup: Some(Setup {
            active: actor,
            life: [20; 2],
            objects,
        }),
        opening: None,
        source: Source {
            engine: "project-original".into(),
            revision: "M04".into(),
            file: file!().into(),
            method: "attachment_lifecycle_replays_for_both_seats".into(),
            license: "project-authored".into(),
        },
        assertions: vec![Expected {
            checkpoint: decisions.len(),
            life: [20; 2],
            stack_size: 0,
            progress: Progress::Active,
            step: Some(Step::PrecombatMain),
            creatures: None,
            hand_sizes: None,
            library_sizes: None,
        }],
        random_outcomes: vec![],
        decisions,
    }
}

fn attachment(view: &View, card: &str, zone: Zone, attached_to: Option<Id>) {
    let object = view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == card)
        .unwrap();
    assert_eq!((object.zone, object.attached_to), (zone, attached_to));
}

#[test]
fn attachment_lifecycle_replays_for_both_seats() {
    for actor in [Player::One, Player::Two] {
        for respond in [false, true] {
            let defs = definitions(respond);
            let recording = rules::execute(&scenario(actor, respond), &defs).unwrap();
            rules::verify(&recording, &defs).unwrap();
            assert_eq!(
                recording.checkpoints[1].cast_prompts[0].targets,
                [Target::Object(Id(3))]
            );
            let fort = if respond { 11 } else { 8 };
            assert_eq!(
                recording.checkpoints[fort].fortify_prompts[0].targets,
                [Id(7)]
            );
            if !respond {
                for view in &recording.checkpoints[4].observations {
                    attachment(view, AURA, Zone::Battlefield, Some(Id(3)));
                }
                for view in &recording.checkpoints[11].observations {
                    attachment(view, FORT, Zone::Battlefield, Some(Id(7)));
                }
            }
            for view in &recording.checkpoints.last().unwrap().observations {
                attachment(view, AURA, Zone::Graveyard, None);
                attachment(view, FORT, Zone::Battlefield, None);
                assert_eq!(view.mana, [[0; 6]; 2]);
            }
            let mut tampered = recording.clone();
            tampered.checkpoints[fort].fortify_prompts[0]
                .targets
                .push(Id(8));
            assert!(rules::verify(&tampered, &defs).is_err());
            for seat in 0..2 {
                let mut tampered = recording.clone();
                let aura = tampered.checkpoints[4].observations[seat]
                    .state
                    .public_objects
                    .iter_mut()
                    .find(|o| o.card == AURA)
                    .unwrap();
                aura.attached_to = Some(Id(4));
                assert!(rules::verify(&tampered, &defs).is_err());
            }
            let mut old = recording.clone();
            old.schema = 52;
            assert!(
                rules::verify(&old, &defs)
                    .unwrap_err()
                    .contains(&format!("expected {}", rules::SCHEMA_VERSION))
            );

            if let Some(dir) = std::env::var_os("MAGIC_M04_ATTACHMENT_RECORDINGS") {
                let path =
                    std::path::PathBuf::from(dir).join(format!("{}.json", recording.case.name));
                std::fs::write(path, serde_json::to_vec(&recording).unwrap()).unwrap();
            }
        }
    }
}

fn setup(objects: &[(&str, Player, Zone)]) -> Setup {
    Setup {
        active: Player::One,
        life: [20; 2],
        objects: objects
            .iter()
            .map(|(card, owner, zone)| SetupObject {
                card: (*card).into(),
                owner: *owner,
                zone: *zone,
            })
            .collect(),
    }
}

fn pass_round(game: &mut Game<'_>) {
    for _ in 0..2 {
        game.act(game.decision_actor().unwrap(), &Action::Pass)
            .unwrap();
    }
}

#[test]
fn unrestricted_aura_triggers_ward_and_recipient_shroud_can_coexist_with_attachment() {
    use Player::{One as A, Two as B};
    const WARD: &str = "Nacre Sentry";
    const MIST: &str = "Migrating Mist";
    let mut defs = fixture::definitions();
    let mut aura = defs[AURA].clone();
    let Definition::Aura { enchant, .. } = &mut aura else {
        unreachable!()
    };
    *enchant = Enchant::Permanent(CardType::Creature);
    defs.insert(AURA.into(), aura);
    defs.insert(WARD.into(), defs[BODY].clone());
    defs.set_targeting_restrictions(
        WARD,
        vec![TargetingRestriction::WardWithCost(WardCost::Life(2))],
    )
    .unwrap();
    defs.insert(
        MIST.into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::GrantTargetingRestrictionUntilEndOfTurn {
                restriction: TargetingRestriction::Shroud,
                player: false,
                permanents: true,
            }],
        },
    );
    let mut game = Game::with_turns(
        &defs,
        &setup(&[
            (AURA, A, Zone::Hand),
            (LAND, A, Zone::Battlefield),
            (WARD, B, Zone::Battlefield),
            (MIST, B, Zone::Hand),
        ]),
    )
    .unwrap();
    game.act(
        A,
        &Action::TapLand {
            source: Id(2),
            mana: Mana::Blue,
        },
    )
    .unwrap();
    assert_eq!(
        game.cast_prompt(A, Id(1)).unwrap().targets,
        [Target::Object(Id(3))]
    );
    game.act(
        A,
        &Action::Cast {
            spell: Id(1),
            target: Target::Object(Id(3)),
            payment: BLUE,
        },
    )
    .unwrap();
    pass_round(&mut game);
    assert!(matches!(
        game.resolution_prompt(A).unwrap(),
        Some(ResolutionPrompt::PayLife {
            actor: A,
            amount: 2,
            can_pay: true,
            ..
        })
    ));
    game.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::PayLife { pay: true },
        },
    )
    .unwrap();
    pass_round(&mut game);
    assert_eq!(game.observe(A).state.life, [18, 20]);
    game.act(A, &Action::Pass).unwrap();
    game.act(
        B,
        &Action::CastSpell {
            spell: Id(4),
            payment: [0; 6],
        },
    )
    .unwrap();
    pass_round(&mut game);
    for seat in [A, B] {
        let view = game.observe(seat);
        attachment(&view, AURA, Zone::Battlefield, Some(Id(3)));
        assert!(view.targeting_restrictions.contains(&TargetingGrant {
            target: Target::Object(Id(3)),
            restriction: TargetingRestriction::Shroud,
        }));
    }
}

#[test]
fn control_restriction_applies_continuously_to_aura_and_only_when_targeting_for_fortify() {
    use Player::{One as A, Two as B};
    const HANDOFF: &str = "Seasonal Conveyance";
    let mut defs = fixture::definitions();
    defs.insert(
        HANDOFF.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::ChangeCharacteristics {
                target_type: None,
                changes: vec![layers::Change::Control(B)],
                duration: continuous::Duration::Indefinite,
            },
        },
    );
    let mut game = Game::with_turns(
        &defs,
        &setup(&[
            (AURA, A, Zone::Hand),
            (FORT, A, Zone::Battlefield),
            (LAND, A, Zone::Battlefield),
            (LAND, A, Zone::Battlefield),
            (BODY, A, Zone::Battlefield),
            (HANDOFF, A, Zone::Hand),
            (HANDOFF, A, Zone::Hand),
        ]),
    )
    .unwrap();
    game.act(
        A,
        &Action::TapLand {
            source: Id(3),
            mana: Mana::Blue,
        },
    )
    .unwrap();
    game.act(
        A,
        &Action::Fortify {
            source: Id(2),
            target: Id(3),
            payment: BLUE,
        },
    )
    .unwrap();
    pass_round(&mut game);
    game.act(
        A,
        &Action::TapLand {
            source: Id(4),
            mana: Mana::Blue,
        },
    )
    .unwrap();
    game.act(
        A,
        &Action::Cast {
            spell: Id(1),
            target: Target::Object(Id(5)),
            payment: BLUE,
        },
    )
    .unwrap();
    pass_round(&mut game);
    for (spell, target) in [(Id(6), Id(3)), (Id(7), Id(5))] {
        game.act(
            A,
            &Action::Cast {
                spell,
                target: Target::Object(target),
                payment: [0; 6],
            },
        )
        .unwrap();
        pass_round(&mut game);
    }
    for seat in [A, B] {
        let view = game.observe(seat);
        attachment(&view, AURA, Zone::Graveyard, None);
        attachment(&view, FORT, Zone::Battlefield, Some(Id(3)));
        for target in [Id(3), Id(5)] {
            assert_eq!(view.characteristics[&target].controller, B);
        }
    }
}
