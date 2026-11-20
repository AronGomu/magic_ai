use mtg_cards::{Deck, mistrise_original_definitions};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_policy::{WorkBudget, controlled::ControlledPolicy, generalist::GeneralistPolicy};
use mtg_runner::{choose_decision, matches, policy_step};

const VILLAGE: &str = "Mistrise Village";
const NARSET: &str = "Narset, Parter of Veils";
const NEGATION: &str = "Force of Negation";
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const WORK: u64 = 10_000;

fn setup(actor: Player, own_lands: &[&str], opposing_lands: &[&str], hand: &[&str]) -> Setup {
    let objects = [
        (own_lands, actor, Zone::Battlefield),
        (opposing_lands, actor.opponent(), Zone::Battlefield),
        (&[NARSET, "Brainstorm"][..], actor, Zone::Hand),
        (hand, actor.opponent(), Zone::Hand),
    ]
    .into_iter()
    .flat_map(|(cards, owner, zone)| {
        cards.iter().map(move |&card| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
    })
    .collect();
    Setup {
        active: actor,
        life: [20; 2],
        objects,
    }
}

fn hand(view: &View, name: &str) -> ObjectId {
    view.state
        .own_hand
        .iter()
        .find(|o| o.card == name)
        .unwrap()
        .id
}

fn staged(action: &Action) -> (&Action, &[ManaUse]) {
    match action {
        Action::PayWithManaAbilities { action, abilities } => (action, abilities),
        _ => (action, &[]),
    }
}

fn bot_action(game: &mut Game<'_>, policy: &mut GeneralistPolicy) -> Action {
    policy_step(game, policy, &mut WorkBudget { remaining: WORK })
        .unwrap()
        .action
}

#[test]
fn ordinary_protection_preserves_narset_with_either_hidden_hand() {
    let defs = mistrise_original_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let lands = [
            VILLAGE,
            "Volcanic Island",
            "Island",
            "Island",
            "Mountain",
            VILLAGE,
            "Island",
        ];
        let mut game = Game::with_turns(
            &defs,
            &setup(actor, &lands, &["Island"], &[NEGATION, "Ponder"]),
        )
        .unwrap();
        let other = Game::with_turns(
            &defs,
            &setup(actor, &lands, &["Island"], &["Mountain", "Mountain"]),
        )
        .unwrap();
        let before = game.snapshot().clone();
        let view = game.observe(actor);
        let village = view.state.public_objects[0].id;
        let narset = hand(&view, NARSET);
        let mut actual_work = WorkBudget { remaining: WORK };
        let mut other_work = actual_work;
        let mut policy = GeneralistPolicy::new(&defs);
        let planned = choose_decision(&game, &mut policy, &mut actual_work).unwrap();
        assert_eq!(game.observe(actor), other.observe(actor));
        assert_eq!(
            game.priority_prompt_for_payment(actor, true),
            other.priority_prompt_for_payment(actor, true)
        );
        assert_eq!(
            choose_decision(&other, &mut GeneralistPolicy::new(&defs), &mut other_work).unwrap(),
            planned,
        );
        assert_eq!(other_work.remaining, actual_work.remaining);
        assert_eq!(game.snapshot(), &before);
        let (activation, abilities) = staged(&planned.action);
        assert_eq!(
            activation,
            &Action::ActivateTapAbility {
                source: village,
                payment: BLUE
            }
        );
        assert_eq!(abilities.len(), 4);
        assert!(abilities.iter().all(|mana| mana.source != village));
        let mut self_funded = abilities.to_vec();
        self_funded[0] = ManaUse {
            source: village,
            mana: Mana::Blue,
        };
        assert_eq!(
            game.act(
                actor,
                &Action::PayWithManaAbilities {
                    action: Box::new(activation.clone()),
                    abilities: self_funded,
                }
            ),
            Err(Error::IllegalObject)
        );
        assert_eq!(game.snapshot(), &before);

        assert_eq!(bot_action(&mut game, &mut policy), planned.action);
        let stacked = game.observe(actor);
        assert_eq!(stacked.stack.len(), 1);
        assert!(stacked.next_spell_uncounterable.is_empty());
        assert!(
            matches!(&stacked.stack[0].kind, SpellKind::Ability { source, .. } if *source == village)
        );
        assert!(
            stacked
                .state
                .public_objects
                .iter()
                .any(|o| o.card == VILLAGE && !o.tapped)
        );
        let brainstorm = hand(&stacked, "Brainstorm");
        assert!(game.spell_cast_prompt(actor, brainstorm).is_ok());
        assert_eq!(bot_action(&mut game, &mut policy), Action::Pass);
        game.act(opponent, &Action::Pass).unwrap();
        assert_eq!(game.observe(actor).next_spell_uncounterable, [actor].into());
        // The second Village and spare Island could fund another protection
        // without touching Narset's mana. The bot still goes straight to casting.
        let spare_village = stacked.state.public_objects[5].id;
        let spare_island = stacked.state.public_objects[6].id;
        assert!(
            game.tap_ability_prompt_for_payment(actor, spare_village, false)
                .is_ok()
        );
        assert!(game.mana_prompt(actor, spare_island).is_ok());
        assert!(
            matches!(bot_action(&mut game, &mut policy), Action::CastSpell { spell, .. } if spell == narset)
        );
        let protected = game.observe(opponent);
        let target = protected.stack[0].object;
        assert_eq!(protected.stack.len(), 1);
        assert_eq!(protected.uncounterable_spells, [target].into());
        assert!(protected.next_spell_uncounterable.is_empty());
        assert_eq!(protected.mana[actor.index()], [0; 6]);

        game.act(actor, &Action::Pass).unwrap();
        let negation = hand(&protected, NEGATION);
        let pitch = hand(&protected, "Ponder");
        assert_eq!(
            game.cast_prompt(opponent, negation).unwrap().targets,
            [Target::Object(target)]
        );
        game.act(
            opponent,
            &Action::CastAlternative {
                spell: negation,
                target: Target::Object(target),
                alternative: AlternativePayment::ExileCard { card: pitch },
            },
        )
        .unwrap();
        game.act(opponent, &Action::Pass).unwrap();
        game.act(actor, &Action::Pass).unwrap();
        assert_eq!(game.observe(actor).stack[0].object, target);
        game.act(actor, &Action::Pass).unwrap();
        game.act(opponent, &Action::Pass).unwrap();
        let resolved = game.observe(actor);
        assert!(resolved.uncounterable_spells.is_empty());
        assert!(
            resolved
                .state
                .public_objects
                .iter()
                .any(|o| o.card == NARSET && o.zone == Zone::Battlefield)
        );
    }
}

#[test]
fn ordinary_cast_proceeds_when_protection_is_unfunded_or_unwarranted() {
    let defs = mistrise_original_definitions();
    for actor in [Player::One, Player::Two] {
        let feasible = [VILLAGE, "Island", "Island", "Island", "Mountain"];
        // There are four other sources, but only two can pay blue. Narset is
        // castable using the Village as mana and would be stranded by activation.
        let short_blue = [VILLAGE, "Island", "Island", "Mountain", "Mountain"];
        for (lands, opposing_lands, opponent_hand) in [
            (&short_blue[..], &["Island"][..], &[NEGATION, "Ponder"][..]),
            (&feasible[..], &["Mountain"][..], &[NEGATION, "Ponder"][..]),
            (&feasible[..], &["Island"][..], &[][..]),
        ] {
            let mut game =
                Game::with_turns(&defs, &setup(actor, lands, opposing_lands, opponent_hand))
                    .unwrap();
            let mut policy = GeneralistPolicy::new(&defs);
            let narset = hand(&game.observe(actor), NARSET);
            let action = bot_action(&mut game, &mut policy);
            assert!(
                matches!(staged(&action).0, Action::CastSpell { spell, .. } if *spell == narset)
            );
            assert!(game.observe(actor).uncounterable_spells.is_empty());
        }
        let mut no_cast = setup(actor, &feasible, &["Island"], &[NEGATION]);
        no_cast
            .objects
            .retain(|o| o.owner != actor || o.zone != Zone::Hand);
        let mut game = Game::with_turns(&defs, &no_cast).unwrap();
        assert_eq!(
            bot_action(&mut game, &mut GeneralistPolicy::new(&defs)),
            Action::Pass
        );
    }
}

#[test]
fn pooled_protection_preserves_the_cast_and_small_budgets_use_the_fallback() {
    let defs = mistrise_original_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let mut game = Game::with_turns(
            &defs,
            &setup(
                actor,
                &[VILLAGE, "Island", "Island", "Island", "Mountain"],
                &["Island"],
                &[NEGATION],
            ),
        )
        .unwrap();
        let view = game.observe(actor);
        let village = view.state.public_objects[0].id;
        let narset = hand(&view, NARSET);
        for o in &view.state.public_objects[1..5] {
            let mana = if o.card == "Island" {
                Mana::Blue
            } else {
                Mana::Red
            };
            game.act(actor, &Action::TapLand { source: o.id, mana })
                .unwrap();
        }
        game.act(actor, &Action::Pass).unwrap();
        game.act(
            opponent,
            &Action::TapLand {
                source: view.state.public_objects[5].id,
                mana: Mana::Blue,
            },
        )
        .unwrap();
        game.act(opponent, &Action::Pass).unwrap();

        let mut policy = GeneralistPolicy::new(&defs);
        let before = game.snapshot().clone();
        let mut controlled_work = WorkBudget { remaining: WORK };
        let fallback = choose_decision(
            &game,
            &mut ControlledPolicy::new(&defs),
            &mut controlled_work,
        )
        .unwrap();
        let mut tight = WorkBudget {
            remaining: WORK - controlled_work.remaining,
        };
        assert_eq!(
            choose_decision(&game, &mut policy, &mut tight).unwrap(),
            fallback
        );
        assert_eq!(game.snapshot(), &before);

        let activation = bot_action(&mut game, &mut policy);
        assert_eq!(
            staged(&activation),
            (
                &Action::ActivateTapAbility {
                    source: village,
                    payment: BLUE
                },
                &[][..]
            )
        );
        assert_eq!(bot_action(&mut game, &mut policy), Action::Pass);
        game.act(opponent, &Action::Pass).unwrap();
        assert!(
            matches!(bot_action(&mut game, &mut policy), Action::CastSpell { spell, .. } if spell == narset)
        );
        assert_eq!(game.observe(opponent).uncounterable_spells.len(), 1);
    }
}

#[test]
fn ordinary_session_replays_village_use_by_both_seats() {
    let defs = mistrise_original_definitions();
    let deck = Deck::parse(
        "4 Mistrise Village\n4 Volcanic Island\n4 Bear Cub\n4 Grizzly Bears\n4 Craw Wurm\n4 Narset, Parter of Veils\n4 Force of Negation\n16 Forest\n16 Island",
    ).unwrap();
    let config = matches::Config {
        setup: matches::Setup {
            decks: [deck.clone(), deck],
            first_chooser: Player::One,
            seed: 17,
        },
        plans: Default::default(),
        max_games: 5,
        max_decisions: 3_000,
        work_per_decision: WORK,
    };
    let play = || matches::play_development(config.clone(), &defs).unwrap();
    let recording = play();
    let bytes = serde_json::to_vec(&recording).unwrap();
    assert_eq!(serde_json::to_vec(&play()).unwrap(), bytes);
    matches::verify(&serde_json::from_slice(&bytes).unwrap(), &defs).unwrap();

    let mut protected_casts = [0; 2];
    for event in &recording.events {
        let matches::Event::Game(game) = event else {
            continue;
        };
        for (index, decision) in game.case.decisions.iter().enumerate() {
            let (Action::ActivateTapAbility { source, .. }, funding) = staged(&decision.action)
            else {
                continue;
            };
            assert!(funding.iter().all(|use_mana| use_mana.source != *source));
            let actor = decision.actor.index();
            let after = &game.checkpoints[index + 1].observations[actor];
            assert!(
                after
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.id == *source && o.card == VILLAGE && o.tapped)
            );
            let Some([first_pass, second_pass, cast]) =
                game.case.decisions.get(index + 1..index + 4)
            else {
                continue;
            };
            if first_pass.action != Action::Pass || second_pass.action != Action::Pass {
                continue;
            }
            let grant = &game.checkpoints[index + 3].observations[actor];
            let protected = &game.checkpoints[index + 4].observations[actor];
            assert!(grant.next_spell_uncounterable.contains(&decision.actor));
            assert_eq!(cast.actor, decision.actor);
            assert!(matches!(
                staged(&cast.action).0,
                Action::CastCreature { .. } | Action::CastSpell { .. }
            ));
            assert!(protected.next_spell_uncounterable.is_empty());
            assert_eq!(
                protected.uncounterable_spells,
                [protected.stack.last().unwrap().object].into()
            );
            let turn = protected.turn.as_ref().unwrap();
            let activation_turn = after.turn.as_ref().unwrap();
            assert_eq!(
                (turn.number, turn.step),
                (activation_turn.number, activation_turn.step)
            );
            protected_casts[actor] += 1;
        }
    }
    assert!(
        protected_casts.into_iter().all(|count| count > 0),
        "protected casts by seat: {protected_casts:?}"
    );
    if let Some(path) = std::env::var_os("CARD11_MISTRISE_GENERALIST_RECORDING") {
        use std::io::Write;
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .unwrap()
            .write_all(&bytes)
            .unwrap();
    }
}
