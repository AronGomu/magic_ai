//! Four upstream mill translations plus optional-return and replacement boundaries.
//! Radiation/combat abilities are outside these scenarios.
use Player::{One as A, Two as B};
use mtg_core::{Player, Zone, game::*};
use mtg_replay::rules::{Case, Decision, Expected, Flow, Source};
struct Script<'a> {
    game: Game<'a>,
    case: Case,
    accept: bool,
}
impl Script<'_> {
    fn act(&mut self, actor: Player, action: Action) {
        self.game.act(actor, &action).unwrap_or_else(|e| {
            panic!(
                "{} #{} {action:?}: {e}",
                self.case.name,
                self.case.decisions.len()
            )
        });
        self.case.decisions.push(Decision { actor, action });
    }
    fn next(&mut self) {
        let actor = self.game.decision_actor().unwrap();
        if let Some(prompt) = self.game.trigger_prompt(actor).unwrap() {
            self.act(
                actor,
                Action::OrderTriggers {
                    abilities: prompt.abilities.iter().map(|s| s.object).collect(),
                },
            );
        } else if let Some(prompt) = self.game.resolution_prompt(actor).unwrap() {
            let ResolutionPrompt::ReturnSourceToHand { .. } = prompt else {
                panic!("unexpected choice")
            };
            self.act(
                actor,
                Action::Resolve {
                    choice: ResolutionChoice::ReturnSourceToHand {
                        return_card: self.accept,
                    },
                },
            );
        } else {
            match self.game.turn_prompt(actor).unwrap() {
                Some(TurnPrompt::Attackers(_)) => {
                    self.act(actor, Action::DeclareAttackers { attackers: vec![] })
                }
                Some(TurnPrompt::Blockers(_)) => {
                    self.act(actor, Action::DeclareBlockers { blocks: vec![] })
                }
                None => self.act(actor, Action::Pass),
                _ => panic!("unexpected turn choice"),
            }
        }
    }
    fn until(&mut self, number: u32, step: Step) {
        for _ in 0..160 {
            let t = self.game.observe(A).turn.unwrap();
            if t.number == number && t.step == step {
                return;
            }
            self.next();
        }
        panic!("unreached step");
    }
}
pub fn cases(defs: &Definitions) -> Vec<Case> {
    let mut cases = vec![];
    for (name, glowing, opponent, accept, replacement, prevent_life) in [
        ("glowingMillSelf", true, false, true, None, false),
        ("glowingMillOpponent", true, true, true, None, false),
        ("radroachMillSelf", false, false, true, None, false),
        ("radroachMillOpponent", false, true, true, None, false),
        ("radroachMillDecline", false, true, false, None, false),
        (
            "radroachMillExiled",
            false,
            true,
            true,
            Some("Leyline of the Void"),
            false,
        ),
        (
            "glowingMillVoid",
            true,
            true,
            true,
            Some("Dauthi Voidwalker"),
            false,
        ),
        ("glowingMillNoGain", true, false, true, None, true),
    ] {
        let player = if opponent { B } else { A };
        let watcher = if glowing {
            "Glowing One"
        } else {
            "Infesting Radroach"
        };
        let mut objects = vec![
            SetupObject {
                card: watcher.into(),
                owner: A,
                zone: if glowing {
                    Zone::Battlefield
                } else {
                    Zone::Graveyard
                },
            },
            SetupObject {
                card: "Swamp".into(),
                owner: player,
                zone: Zone::Battlefield,
            },
            SetupObject {
                card: "Stitcher's Supplier".into(),
                owner: player,
                zone: if opponent { Zone::Library } else { Zone::Hand },
            },
        ];
        // Top-first order equals XMage's prepending addCard operations.
        let lands = if glowing && opponent { 2 } else { 1 };
        for i in 0..3 {
            objects.push(SetupObject {
                card: if i < lands { "Taiga" } else { "Goblin Piker" }.into(),
                owner: player,
                zone: Zone::Library,
            });
        }
        if let Some(card) = replacement {
            objects.push(SetupObject {
                card: card.into(),
                owner: A,
                zone: Zone::Battlefield,
            });
        }
        if prevent_life {
            objects.push(SetupObject {
                card: "Witch Hunt".into(),
                owner: A,
                zone: Zone::Battlefield,
            });
        }
        let setup = Setup {
            active: A,
            life: [20; 2],
            objects,
        };
        let original = matches!(
            name,
            "glowingMillSelf" | "glowingMillOpponent" | "radroachMillSelf" | "radroachMillOpponent"
        );
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: name.into(),
            source: if original {
                Source {
                    engine: "xmage".into(),
                    revision: "688ee53a9a2dc4646bf0588cd900f2ab91ca45e8".into(),
                    file: format!(
                        "Mage.Tests/src/test/java/org/mage/test/cards/single/pip/{}Test.java",
                        if glowing {
                            "GlowingOne"
                        } else {
                            "InfestingRadroach"
                        }
                    ),
                    method: if opponent {
                        "test_MillOpponent"
                    } else {
                        "test_MillSelf"
                    }
                    .into(),
                    license: "MIT".into(),
                }
            } else {
                Source {
                    engine: "project".into(),
                    revision: "schema-39".into(),
                    file: "crates/mtg-runner/tests/common/mill_watchers.rs".into(),
                    method: name.into(),
                    license: "project".into(),
                }
            },
            setup: Some(setup.clone()),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![],
            assertions: vec![],
        };
        let mut s = Script {
            game: Game::with_turns(defs, &setup).unwrap(),
            case,
            accept,
        };
        if opponent {
            s.until(2, Step::PrecombatMain);
        }
        let land = s
            .game
            .observe(player)
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "Swamp")
            .unwrap()
            .id;
        s.act(
            player,
            Action::TapLand {
                source: land,
                mana: Mana::Black,
            },
        );
        let spell = s
            .game
            .observe(player)
            .state
            .own_hand
            .iter()
            .find(|o| o.card == "Stitcher's Supplier")
            .unwrap()
            .id;
        s.act(
            player,
            Action::CastCreature {
                spell,
                payment: [0, 0, 1, 0, 0, 0],
            },
        );
        for _ in 0..40 {
            if s.game.observe(A).stack.is_empty()
                && s.game
                    .trigger_prompt(s.game.decision_actor().unwrap())
                    .unwrap()
                    .is_none()
            {
                break;
            }
            s.next();
        }
        s.until(if opponent { 2 } else { 1 }, Step::BeginningCombat);
        let view = s.game.observe(A);
        let life = if glowing && !prevent_life {
            [20 + 3 - lands, 20]
        } else {
            [20; 2]
        };
        assert_eq!(view.state.life, life);
        assert!(view.stack.is_empty());
        let destination = if replacement.is_some() {
            Zone::Exile
        } else {
            Zone::Graveyard
        };
        assert_eq!(
            view.state
                .public_objects
                .iter()
                .filter(|o| o.owner == player
                    && o.zone == destination
                    && matches!(o.card.as_str(), "Taiga" | "Goblin Piker"))
                .count(),
            3
        );
        assert_eq!(
            view.state
                .own_hand
                .iter()
                .filter(|o| o.card == "Infesting Radroach")
                .count(),
            usize::from(!glowing && opponent && accept)
        );
        s.case.assertions.push(Expected {
            checkpoint: s.case.decisions.len(),
            life,
            stack_size: 0,
            progress: Progress::Active,
            step: Some(Step::BeginningCombat),
            creatures: Some(view.creatures),
            hand_sizes: Some(view.state.hand_sizes),
            library_sizes: Some(view.state.library_sizes),
        });
        cases.push(s.case);
    }
    cases
}
