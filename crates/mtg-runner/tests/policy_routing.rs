use mtg_cards::turn_scenario_definitions;
use mtg_core::game::{Game, OpeningSetup, Progress};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy, match_play::Action};
use mtg_runner::{choose_decision, matches, policy_step};

#[test]
fn separate_selection_preserves_main_and_postboard_game_trajectories() {
    let config: matches::Config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/featured-izzet-mirror.json"
    ))
    .unwrap();
    let defs = turn_scenario_definitions();
    let baseline = matches::Match::development(config.setup.clone(), &defs).unwrap();
    for postboard in [false, true] {
        let mut view = baseline.observe(mtg_core::Player::One);
        view.seen_opponent.insert("Cori-Steel Cutter".into());
        let main = if postboard {
            let Action::Sideboard { main } = config.plans[0]
                .choose(
                    &view,
                    &mtg_policy::match_play::Prompt::Sideboard { actor: view.actor },
                    &mut WorkBudget { remaining: 10000 },
                )
                .unwrap()
            else {
                panic!("sideboard selection")
            };
            main
        } else {
            view.own_main
        };
        let cards: Vec<_> = main
            .iter()
            .flat_map(|(name, count)| std::iter::repeat_n(name.clone(), *count as usize))
            .collect();
        let opening = OpeningSetup {
            starting_player: mtg_core::Player::One,
            decks: [cards.clone(), cards],
            random_outcomes: vec![],
        };
        let mut combined = Game::start_seeded(&defs, &opening, 1).unwrap();
        let mut separated = Game::start_seeded(&defs, &opening, 1).unwrap();
        let mut combined_policy = GeneralistPolicy::new(&defs);
        let mut separated_policy = GeneralistPolicy::new(&defs);
        let mut count = 0;
        while combined.decision_actor().is_some() {
            assert!(count < 10000);
            let before = separated.snapshot().clone();
            let mut work_a = WorkBudget { remaining: 10000 };
            let mut work_b = WorkBudget { remaining: 10000 };
            let selected = choose_decision(&separated, &mut separated_policy, &mut work_a).unwrap();
            assert_eq!(separated.snapshot(), &before);
            let applied = policy_step(&mut combined, &mut combined_policy, &mut work_b).unwrap();
            assert_eq!(selected, applied);
            assert_eq!(work_a.remaining, work_b.remaining);
            separated.act(selected.actor, &selected.action).unwrap();
            assert_eq!(combined.snapshot(), separated.snapshot());
            assert_eq!(
                combined.recorded_random_outcomes(),
                separated.recorded_random_outcomes()
            );
            count += 1;
        }
        assert!(matches!(
            combined.observe(mtg_core::Player::One).progress,
            Progress::Winner(_) | Progress::Draw
        ));
    }
}
