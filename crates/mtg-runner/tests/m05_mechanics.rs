use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy};

#[test]
fn host_resumes_a_sacrifice_cost_then_damage_and_checks_loss_once() {
    let mut defs = Definitions::from([(
        "Volatile Spring".into(),
        Definition::ManaLand {
            ability: ManaAbility {
                choices: vec![Mana::Colorless],
                amount: 2,
                cost: ManaActivationCost::TapSacrifice,
                damage_controller: 2,
            },
        },
    )]);
    let mut objects = vec![SetupObject {
        card: "Volatile Spring".into(),
        owner: B,
        zone: Zone::Battlefield,
    }];
    for card in ["Echo Coil", "Echo Frame"] {
        defs.insert(
            card.into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities: [StaticAbility::DoubleDamage].into(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        );
        defs.set_graveyard_replacements(
            card,
            vec![GraveyardReplacement {
                counter: None,
                player: ReplacementPlayer::Opponent,
                include_tokens: false,
            }],
        )
        .unwrap();
        objects.push(SetupObject {
            card: card.into(),
            owner: A,
            zone: Zone::Battlefield,
        });
    }
    let mut game = Game::with_turns(
        &defs,
        &Setup {
            active: B,
            life: [20, 8],
            objects,
        },
    )
    .unwrap();
    game.act(
        B,
        &Action::TapLand {
            source: ObjectId(1),
            mana: Mana::Colorless,
        },
    )
    .unwrap();
    let first = game.replacement_prompt(B).unwrap().unwrap();
    assert_eq!(
        first.event,
        ReplacementEvent::Zone {
            object: ObjectId(1),
            from: Zone::Battlefield,
            destination: Zone::Graveyard,
        }
    );
    assert_eq!(game.observe(B).mana[B.index()], [0; 6]);

    let mut bot = GeneralistPolicy::new(&defs);
    let mut budget = WorkBudget { remaining: 100 };
    let choice = mtg_runner::policy_step(&mut game, &mut bot, &mut budget).unwrap();
    assert_eq!(choice.actor, B);
    assert_eq!(
        choice.action,
        Action::ChooseReplacement {
            effect: first.effects[0].id
        }
    );

    let second = game.replacement_prompt(B).unwrap().unwrap();
    assert_eq!(
        second.event,
        ReplacementEvent::Damage {
            damage: DamageEvent {
                source: ObjectId(1),
                target: Target::Player(B),
                amount: 2
            },
        }
    );
    let choice = mtg_runner::policy_step(&mut game, &mut bot, &mut budget).unwrap();
    assert_eq!(choice.actor, B);
    assert_eq!(
        choice.action,
        Action::ChooseReplacement {
            effect: second.effects[0].id
        }
    );
    for viewer in [A, B] {
        let view = game.observe(viewer);
        assert_eq!(view.progress, Progress::Winner(A));
        assert_eq!(view.state.life, [20, 0]);
        assert_eq!(view.mana[B.index()], [0, 0, 0, 0, 0, 2]);
        let lands: Vec<_> = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.card == "Volatile Spring")
            .collect();
        assert_eq!(lands.len(), 1);
        assert_eq!(lands[0].zone, Zone::Exile);
    }
}
