use mtg_core::{
    CounterKind, ObjectId as Id, Player, Zone,
    game::{
        Action, BattlefieldWatchers, DamageAllocation, Effect, EntryTrigger, Game, Setup,
        SetupObject, Target,
    },
};

#[test]
fn entry_damage_chooses_allocations_before_stacking_and_hits_both_target_types() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.set_battlefield_watchers(
        "Island",
        BattlefieldWatchers {
            own_entry: vec![EntryTrigger::Targeted(
                Effect::DivideDamageAmongCreaturesAndPlaneswalkers { amount: 4 },
            )],
            ..Default::default()
        },
    )
    .unwrap();

    for actor in [Player::One, Player::Two] {
        let setup = Setup {
            active: actor,
            life: [20, 20],
            objects: [
                ("Island", actor, Zone::Hand),
                ("Grizzly Bears", actor.opponent(), Zone::Battlefield),
                (
                    "Chandra, Chill of Compliance",
                    actor.opponent(),
                    Zone::Battlefield,
                ),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        game.act(actor, &Action::PlayLand { land: Id(1) }).unwrap();
        let before = game.observe(actor);
        assert!(before.stack.is_empty());
        let prompt = game.trigger_target_prompt(actor).unwrap().unwrap();
        assert_eq!(prompt.divided_damage, Some(4));
        assert_eq!(
            prompt.targets,
            [Target::Object(Id(2)), Target::Object(Id(3))]
        );
        let choose = |assignments| Action::ChooseTriggerDamage {
            ability: prompt.ability.object,
            assignments,
        };
        let allocation = |target, amount| DamageAllocation {
            target: Id(target),
            amount,
        };
        for invalid in [
            vec![allocation(2, 3)],
            vec![allocation(2, 2), allocation(2, 2)],
            vec![allocation(1, 4)],
        ] {
            assert!(game.act(actor, &choose(invalid)).is_err());
            assert_eq!(game.observe(actor), before);
            assert_eq!(
                game.trigger_target_prompt(actor).unwrap(),
                Some(prompt.clone())
            );
        }
        game.act(actor, &choose(vec![allocation(2, 2), allocation(3, 2)]))
            .unwrap();
        assert_eq!(game.observe(actor).stack.len(), 1);
        let walker = |game: &Game<'_>| {
            game.observe(actor)
                .state
                .public_objects
                .into_iter()
                .find(|o| o.id == Id(3))
                .unwrap()
        };
        let loyalty = walker(&game).counters[&CounterKind::Loyalty];
        game.act(actor, &Action::Pass).unwrap();
        game.act(actor.opponent(), &Action::Pass).unwrap();
        let view = game.observe(actor);
        assert!(view.stack.is_empty());
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.card == "Grizzly Bears" && o.zone == Zone::Graveyard)
        );
        assert_eq!(walker(&game).counters[&CounterKind::Loyalty], loyalty - 2);
    }
}
