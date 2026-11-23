use mtg_core::{
    ObjectId as Id, Player, Zone,
    game::{Action, AlternativePayment, AlternativePrompt, Game, Mana, Setup, SetupObject, Target},
};

use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

#[test]
fn lava_dart_casts_from_hand_then_flashes_back_by_sacrificing_a_tapped_mountain() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let setup = Setup {
            active: caster,
            life: [20, 20],
            objects: [
                ("Lava Dart", caster, Zone::Hand),
                ("Volcanic Island", caster, Zone::Battlefield),
                ("Island", caster, Zone::Battlefield),
                ("Mountain", opponent, Zone::Battlefield),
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
        let target = Target::Player(opponent);
        let flashback = |spell, land| Action::CastAlternative {
            spell,
            target,
            alternative: AlternativePayment::FlashbackSacrificeLand { land },
        };
        let resolve = |game: &mut Game<'_>| {
            game.act(caster, &Action::Pass).unwrap();
            game.act(opponent, &Action::Pass).unwrap();
        };
        let initial = game.observe(caster);
        assert!(game.act(caster, &flashback(Id(1), Id(2))).is_err());
        assert_eq!(game.observe(caster), initial);
        game.act(
            caster,
            &Action::TapLand {
                source: Id(2),
                mana: Mana::Red,
            },
        )
        .unwrap();
        game.act(
            caster,
            &Action::Cast {
                spell: Id(1),
                target,
                payment: [0, 0, 0, 1, 0, 0],
            },
        )
        .unwrap();
        resolve(&mut game);
        let view = game.observe(caster);
        assert_eq!(view.state.life[opponent.index()], 19);
        let dart = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "Lava Dart" && o.zone == Zone::Graveyard)
            .unwrap()
            .id;
        assert!(game.priority_prompt(caster).unwrap().spells.contains(&dart));
        let prompt = game.cast_prompt(caster, dart).unwrap();
        assert!(matches!(
            prompt.alternative,
            Some(AlternativePrompt::FlashbackSacrificeLand { required: true, candidates, .. })
                if candidates == [Id(2)]
        ));
        for invalid in [Id(3), Id(4)] {
            assert!(game.act(caster, &flashback(dart, invalid)).is_err());
            assert_eq!(game.observe(caster), view);
        }
        game.act(caster, &flashback(dart, Id(2))).unwrap();
        assert!(
            game.observe(caster)
                .state
                .public_objects
                .iter()
                .any(|o| o.card == "Volcanic Island" && o.zone == Zone::Graveyard)
        );
        resolve(&mut game);
        let view = game.observe(caster);
        assert_eq!(view.state.life[opponent.index()], 18);
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.card == "Lava Dart" && o.zone == Zone::Exile)
        );
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: format!("lava-dart-flashback-{caster:?}"),
            source: Source {
                engine: "official-rules".into(),
                revision: "2026-11-06".into(),
                file: "data/rules/MagicCompRules-20261106.txt".into(),
                method: "305.6, 601.2, 701.23, 702.34".into(),
                license: "Rules referenced; project-owned scenario".into(),
            },
            setup: Some(setup),
            opening: None,
            random_outcomes: vec![],
            decisions: [
                (
                    caster,
                    Action::TapLand {
                        source: Id(2),
                        mana: Mana::Red,
                    },
                ),
                (
                    caster,
                    Action::Cast {
                        spell: Id(1),
                        target,
                        payment: [0, 0, 0, 1, 0, 0],
                    },
                ),
                (caster, Action::Pass),
                (opponent, Action::Pass),
                (caster, flashback(dart, Id(2))),
                (caster, Action::Pass),
                (opponent, Action::Pass),
            ]
            .into_iter()
            .map(|(actor, action)| Decision { actor, action })
            .collect(),
            assertions: vec![Expected {
                checkpoint: 7,
                life: view.state.life,
                stack_size: 0,
                progress: mtg_core::game::Progress::Active,
                step: None,
                creatures: None,
                hand_sizes: None,
                library_sizes: None,
            }],
        };
        let recording = rules::execute(&case, &defs).unwrap();
        rules::verify(&recording, &defs).unwrap();
        assert_eq!(
            recording.checkpoints.last().unwrap().observations,
            [game.observe(Player::One), game.observe(Player::Two)]
        );
    }
}
