//! Authored host boundary fixture; no original/card qualification.
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{Case, Decision, Flow, Source};
use std::collections::BTreeSet;
pub const A: Player = Player::One;
pub const B: Player = Player::Two;
pub fn definitions() -> Definitions {
    let mut defs = Definitions::from([
        (
            "counter".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Counter,
            },
        ),
        (
            "siege".into(),
            Definition::Siege {
                cost: ManaCost::default(),
                defense: 3,
                back_face: "back".into(),
                enter_triggers: vec![],
            },
        ),
        (
            "back".into(),
            Definition::Creature {
                cost: ManaCost {
                    generic: 9,
                    ..Default::default()
                },
                additional_types: BTreeSet::new(),
                abilities: CreatureAbilities::default(),
                stats: Stats::Fixed {
                    power: 4,
                    toughness: 4,
                },
                keywords: BTreeSet::new(),
            },
        ),
        (
            "bolt".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Damage { amount: 3 },
            },
        ),
        ("Mountain".into(), Definition::BasicLand { mana: Mana::Red }),
        (
            "tax".into(),
            Definition::Artifact {
                cost: ManaCost::default(),
                mana_ability: None,
                enter_triggers: vec![],
                ability: None,
                static_abilities: BTreeSet::from([StaticAbility::NamedCardRules {
                    spell_tax: 1,
                    disable_nonmana: false,
                }]),
            },
        ),
    ]);
    // Authored naming metadata is separate from implementation registration.
    // The ordinary tax entry choice must admit the back-face name explicitly.
    defs.set_nameable_cards(["back".into()]);
    defs
}
pub fn case(tax: bool) -> Case {
    let mut objects = vec![
        SetupObject {
            card: "bolt".into(),
            owner: A,
            zone: Zone::Hand,
        },
        SetupObject {
            card: "siege".into(),
            owner: A,
            zone: Zone::Battlefield,
        },
        SetupObject {
            card: "Mountain".into(),
            owner: A,
            zone: Zone::Battlefield,
        },
    ];
    if tax {
        objects.push(SetupObject {
            card: "tax".into(),
            owner: A,
            zone: Zone::Hand,
        });
    }
    objects.push(SetupObject {
        card: "counter".into(),
        owner: B,
        zone: Zone::Hand,
    });
    Case {
        schema: 5,
        flow: Flow::Turns,
        name: "M03B authored host".into(),
        source: Source {
            engine: "authored".into(),
            revision: "M03B".into(),
            file: file!().into(),
            method: "shared host choice".into(),
            license: "project".into(),
        },
        setup: Some(Setup {
            active: A,
            life: [20, 20],
            objects,
        }),
        opening: None,
        random_outcomes: vec![],
        decisions: vec![],
        assertions: vec![mtg_replay::rules::Expected {
            checkpoint: 0,
            life: [20, 20],
            stack_size: 0,
            progress: Progress::Active,
            step: Some(Step::PrecombatMain),
            creatures: None,
            hand_sizes: None,
            library_sizes: None,
        }],
    }
}
pub fn apply(game: &mut Game<'_>, case: &mut Case, action: Action) {
    let actor = game.decision_actor().unwrap();
    game.act(actor, &action).unwrap();
    case.decisions.push(Decision { actor, action });
}
pub fn pending<'a>(defs: &'a Definitions, tax: bool) -> (Game<'a>, Case) {
    pending_with_land(defs, tax, true)
}
pub fn pending_with_land(defs: &Definitions, tax: bool, land: bool) -> (Game<'_>, Case) {
    let mut case = case(tax);
    if !land {
        case.setup.as_mut().unwrap().objects[2].zone = Zone::Hand;
    }
    let mut game = Game::with_turns(defs, case.setup.as_ref().unwrap()).unwrap();
    if tax {
        apply(
            &mut game,
            &mut case,
            Action::CastSpell {
                spell: ObjectId(4),
                payment: [0; 6],
            },
        );
        apply(&mut game, &mut case, Action::Pass);
        apply(&mut game, &mut case, Action::Pass);
        assert!(matches!(
            game.resolution_prompt(A).unwrap(),
            Some(ResolutionPrompt::NameCard { .. })
        ));
        apply(
            &mut game,
            &mut case,
            Action::Resolve {
                choice: ResolutionChoice::NameCard {
                    name: "back".into(),
                },
            },
        );
    }
    apply(
        &mut game,
        &mut case,
        Action::Cast {
            spell: ObjectId(1),
            target: Target::Object(ObjectId(2)),
            payment: [0; 6],
        },
    );
    for _ in 0..4 {
        apply(&mut game, &mut case, Action::Pass);
    }
    assert!(game.siege_cast_prompt(A).unwrap().is_some());
    (game, case)
}
