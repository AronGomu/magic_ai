use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};
const MONS: &str = "Pashalik Mons";
const TOKEN: &str = "Goblin Token";
#[path = "common/pashalik.rs"]
mod scenarios;

fn game<'a>(defs: &'a Definitions, self_sacrifice: bool) -> Game<'a> {
    let mut objects = vec![SetupObject {
        card: MONS.into(),
        owner: A,
        zone: Zone::Battlefield,
    }];
    objects.extend((0..4).map(|_| SetupObject {
        card: "Mountain".into(),
        owner: A,
        zone: Zone::Battlefield,
    }));
    if !self_sacrifice {
        objects.push(SetupObject {
            card: TOKEN.into(),
            owner: A,
            zone: Zone::Battlefield,
        });
    }
    Game::with_turns(
        defs,
        &Setup {
            active: A,
            life: [20; 2],
            objects,
        },
    )
    .unwrap()
}
fn pass(g: &mut Game<'_>) {
    g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
}
fn fund(g: &mut Game<'_>) {
    for id in 2..6 {
        g.act(
            A,
            &Action::TapLand {
                source: ObjectId(id),
                mana: Mana::Red,
            },
        )
        .unwrap();
    }
}

#[test]
fn self_and_token_sacrifice_stack_death_damage_before_independent_token_creation() {
    let defs = mtg_cards::turn_scenario_definitions();
    for self_sacrifice in [true, false] {
        let mut g = game(&defs, self_sacrifice);
        fund(&mut g);
        let victim = if self_sacrifice {
            ObjectId(1)
        } else {
            ObjectId(6)
        };
        g.act(
            A,
            &Action::ActivateSacrifice {
                source: ObjectId(1),
                sacrifice: victim,
                payment: [0, 0, 0, 4, 0, 0],
            },
        )
        .unwrap();
        assert_eq!(g.observe(A).mana[0], [0; 6]);
        assert!(
            !g.observe(A)
                .state
                .public_objects
                .iter()
                .any(|o| o.id == victim)
        );
        let p = g.trigger_target_prompt(A).unwrap().unwrap();
        assert!(!p.targets.contains(&Target::Object(victim)));
        g.act(
            A,
            &Action::ChooseTriggerTarget {
                ability: p.ability.object,
                target: Some(Target::Player(B)),
            },
        )
        .unwrap();
        let v = g.observe(A);
        assert_eq!(v.stack.len(), 2);
        assert!(
            matches!(&v.stack[0].kind, SpellKind::Ability { source, source_card, .. } if *source == ObjectId(1) && source_card == MONS)
        );
        assert!(
            matches!(&v.stack[1].kind, SpellKind::TargetedTrigger { source, source_card, .. } if *source == ObjectId(1) && source_card == MONS)
        );
        pass(&mut g);
        pass(&mut g);
        assert_eq!(g.observe(A).state.life, [20, 19]);
        assert!(!g.observe(A).state.public_objects.iter().any(|o| o.token));
        pass(&mut g);
        pass(&mut g);
        let v = g.observe(A);
        let tokens: Vec<_> = v.state.public_objects.iter().filter(|o| o.token).collect();
        assert_eq!(tokens.len(), 2);
        assert!(
            tokens
                .iter()
                .all(|o| o.card == TOKEN && o.zone == Zone::Battlefield && o.controller == A)
        );
    }
}

#[test]
fn pashalik_catalogue_addition_preserves_prior_content() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.remove("Boseiju, Who Endures").unwrap();
    // Exclude the later Veil registration from this frozen historical projection.
    defs.remove("Veil of Summer").unwrap();
    // Remove the later devour catalogue additions before the historical hash.
    defs.remove("Zulaport Cutthroat").unwrap();
    defs.remove("Gluttonous Slime").unwrap();
    for name in [
        "Glowing One",
        "Infesting Radroach",
        "Goblin Piker",
        "Dauthi Voidwalker",
        "Balduvian Bears",
        "Cancel",
        "Fracturing Gust",
        "Witch Hunt",
        "Guardian Automaton",
        "Darksteel Gargoyle",
        "Ornithopter",
    ] {
        defs.remove(name).unwrap();
    }
    assert!(defs.sacrifice_ability(MONS).is_some());
    assert_eq!(defs.death_watchers(MONS).len(), 2);
    defs.remove(MONS).unwrap();
    defs.remove(TOKEN).unwrap();
    assert_eq!(
        mtg_replay::hash(&defs).unwrap(),
        "b55616eff1b618c763af33b8f48131781b0d173971a597dac30652584aa1513f"
    );
}

#[test]
fn all_pashalik_fixtures_repeat_and_bind_cost_choices_triggers_and_activation_prompts() {
    let defs = mtg_cards::turn_scenario_definitions();
    let cases = scenarios::cases(&defs);
    assert_eq!(cases.len(), 14);
    for case in cases {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/pashalik")
            .join(format!("{}.json", case.name));
        let frozen: mtg_replay::rules::Case =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(case, frozen);
        let record = mtg_replay::rules::execute(&case, &defs).unwrap();
        mtg_replay::rules::verify(&record, &defs).unwrap();
        assert_eq!(record, mtg_replay::rules::execute(&case, &defs).unwrap());
        if let Some(index) = record
            .checkpoints
            .iter()
            .position(|c| !c.sacrifice_activation_prompts.is_empty())
        {
            let mut bad = record.clone();
            bad.checkpoints[index].sacrifice_activation_prompts[0]
                .candidates
                .clear();
            assert!(mtg_replay::rules::verify(&bad, &defs).is_err());
        }
        if let Some(index) = record
            .checkpoints
            .iter()
            .position(|c| c.replacement_prompt.is_some())
        {
            let mut bad = record.clone();
            bad.checkpoints[index].replacement_prompt = None;
            assert!(mtg_replay::rules::verify(&bad, &defs).is_err());
        }
        if let Some(index) = record
            .case
            .decisions
            .iter()
            .position(|d| matches!(d.action, Action::ActivateSacrifice { .. }))
        {
            let mut bad = record.clone();
            let Action::ActivateSacrifice { payment, .. } = &mut bad.case.decisions[index].action
            else {
                unreachable!()
            };
            *payment = [0; 6];
            assert!(mtg_replay::rules::verify(&bad, &defs).is_err());
        }
    }
}

#[test]
fn controlled_policy_funds_activation_and_prefers_a_token_over_its_source() {
    use mtg_policy::{WorkBudget, controlled::ControlledPolicy};
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = game(&defs, false);
    let mut policy = ControlledPolicy::new(&defs);
    let before = g.snapshot().clone();
    assert!(
        mtg_runner::policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 0 }).is_err()
    );
    assert_eq!(g.snapshot(), &before);
    for _ in 0..4 {
        let d = mtg_runner::policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 10000 })
            .unwrap();
        assert!(matches!(
            d.action,
            Action::TapLand {
                mana: Mana::Red,
                ..
            }
        ));
    }
    let d =
        mtg_runner::policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 10000 }).unwrap();
    assert!(matches!(
        d.action,
        Action::ActivateSacrifice {
            source: ObjectId(1),
            sacrifice: ObjectId(6),
            payment: [0, 0, 0, 4, 0, 0]
        }
    ));
    assert!(g.trigger_target_prompt(A).unwrap().is_some());
}
