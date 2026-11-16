//! Ordinary combat and priority decisions; no injected rad counters or stack objects.
use Player::{One as A, Two as B};
use mtg_core::{Player, PlayerCounterKind::Rad, Zone, game::*};
use mtg_replay::rules::{Case, Decision, Expected, Flow, Source};

struct Script<'a> {
    game: Game<'a>,
    case: Case,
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
        if let Some(p) = self.game.trigger_prompt(actor).unwrap() {
            self.act(
                actor,
                Action::OrderTriggers {
                    abilities: p.abilities.iter().map(|t| t.object).collect(),
                },
            );
            return;
        }
        assert!(self.game.resolution_prompt(actor).unwrap().is_none());
        let action = match self.game.turn_prompt(actor).unwrap() {
            Some(TurnPrompt::Attackers(p)) => Action::DeclareAttackers {
                attackers: if actor == A { p.candidates } else { vec![] },
            },
            Some(TurnPrompt::Blockers(_)) => Action::DeclareBlockers { blocks: vec![] },
            Some(TurnPrompt::CombatDamage(p)) => Action::AssignCombatDamage {
                assignments: p
                    .sources
                    .iter()
                    .map(|s| {
                        assert_eq!(s.recipients, vec![Target::Player(B)]);
                        DamageAssignment {
                            source: s.source,
                            damage: vec![DamagePortion {
                                recipient: Target::Player(B),
                                amount: s.power,
                            }],
                        }
                    })
                    .collect(),
            },
            None => Action::Pass,
            _ => panic!("unexpected turn choice"),
        };
        self.act(actor, action);
    }
    fn until(&mut self, number: u32, step: Step) {
        for _ in 0..100 {
            let view = self.game.observe(A);
            let t = view.turn.unwrap();
            if t.number == number && t.step == step {
                return;
            }
            self.next();
        }
        panic!("unreached phase");
    }
    fn assert_final(&mut self, life: [i32; 2], rad: u32, milled: usize, exile: bool, step: Step) {
        let view = self.game.observe(A);
        assert_eq!(view.state.life, life, "{}", self.case.name);
        assert_eq!(
            view.state.player_counters[1]
                .get(&Rad)
                .copied()
                .unwrap_or(0),
            rad
        );
        assert_eq!(
            view.state
                .public_objects
                .iter()
                .filter(
                    |o| o.owner == B && o.zone == if exile { Zone::Exile } else { Zone::Graveyard }
                )
                .count(),
            milled
        );
        assert!(view.stack.is_empty());
        self.case.assertions.push(Expected {
            checkpoint: self.case.decisions.len(),
            life,
            stack_size: 0,
            progress: Progress::Active,
            step: Some(step),
            creatures: Some(view.creatures),
            hand_sizes: Some(view.state.hand_sizes),
            library_sizes: Some(view.state.library_sizes),
        });
    }
}

pub fn cases(defs: &Definitions) -> Vec<Case> {
    let mut cases = vec![];
    for (name, glowing, library, extra, stifle, original) in [
        ("radroachDamage", false, vec![], None, false, true),
        (
            "radroachRadiation",
            false,
            vec!["Taiga", "Goblin Piker"],
            None,
            false,
            false,
        ),
        (
            "glowingRadiation",
            true,
            vec!["Taiga", "Goblin Piker", "Goblin Piker", "Taiga"],
            None,
            false,
            false,
        ),
        (
            "radiationShortLibrary",
            true,
            vec!["Goblin Piker"],
            None,
            false,
            false,
        ),
        ("radiationEmptyLibrary", false, vec![], None, false, false),
        (
            "radiationExiled",
            true,
            vec!["Taiga", "Goblin Piker", "Goblin Piker", "Taiga"],
            Some("Leyline of the Void"),
            false,
            false,
        ),
        (
            "radiationNoGain",
            true,
            vec!["Taiga", "Goblin Piker", "Goblin Piker", "Taiga"],
            Some("Witch Hunt"),
            false,
            false,
        ),
        (
            "radiationStifled",
            false,
            vec!["Goblin Piker", "Goblin Piker"],
            None,
            true,
            false,
        ),
    ] {
        let mut objects = vec![SetupObject {
            card: if glowing {
                "Glowing One"
            } else {
                "Infesting Radroach"
            }
            .into(),
            owner: A,
            zone: Zone::Battlefield,
        }];
        if !original {
            objects.push(SetupObject {
                card: "Swamp".into(),
                owner: B,
                zone: Zone::Library,
            }); // Turn-two draw.
            objects.extend(library.iter().map(|c| SetupObject {
                card: (*c).into(),
                owner: B,
                zone: Zone::Library,
            }));
        }
        if let Some(card) = extra {
            objects.push(SetupObject {
                card: card.into(),
                owner: A,
                zone: Zone::Battlefield,
            });
        }
        if stifle {
            objects.push(SetupObject {
                card: "Stifle".into(),
                owner: A,
                zone: Zone::Hand,
            });
            objects.push(SetupObject {
                card: "Island".into(),
                owner: A,
                zone: Zone::Battlefield,
            });
        }
        let setup = Setup {
            active: A,
            life: [20; 2],
            objects,
        };
        let source = if original {
            Source {
            engine: "xmage".into(), revision: "688ee53a9a2dc4646bf0588cd900f2ab91ca45e8".into(),
            file: "Mage.Tests/src/test/java/org/mage/test/cards/single/pip/InfestingRadroachTest.java".into(), method: "test_Damage".into(), license: "MIT".into(),
        }
        } else {
            Source {
                engine: "project".into(),
                revision: "schema-40".into(),
                file: "crates/mtg-runner/tests/common/radiation.rs".into(),
                method: name.into(),
                license: "project".into(),
            }
        };
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: name.into(),
            source,
            setup: Some(setup.clone()),
            opening: None,
            random_outcomes: vec![],
            decisions: vec![],
            assertions: vec![],
        };
        let mut s = Script {
            game: Game::with_turns(defs, &setup).unwrap(),
            case,
        };
        let initial_rad = if glowing { 4 } else { 2 };
        s.until(1, Step::EndCombat);
        s.assert_final([20, 18], initial_rad, 0, false, Step::EndCombat);
        if !original {
            s.until(2, Step::PrecombatMain);
            let ability = s
                .game
                .observe(A)
                .stack
                .into_iter()
                .find(|t| matches!(t.kind, SpellKind::PlayerTrigger { .. }))
                .unwrap();
            assert_eq!(ability.controller, B);
            assert!(
                !s.game
                    .observe(A)
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.id == ability.object)
            );
            if stifle {
                s.act(B, Action::Pass);
                let view = s.game.observe(A);
                let land = view
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.card == "Island")
                    .unwrap()
                    .id;
                let spell = view
                    .state
                    .own_hand
                    .iter()
                    .find(|o| o.card == "Stifle")
                    .unwrap()
                    .id;
                s.act(
                    A,
                    Action::TapLand {
                        source: land,
                        mana: Mana::Blue,
                    },
                );
                s.act(
                    A,
                    Action::Cast {
                        spell,
                        target: Target::Object(ability.object),
                        payment: [0, 1, 0, 0, 0, 0],
                    },
                );
            }
            s.until(2, Step::BeginningCombat);
            let nonland = if stifle {
                0
            } else {
                library.iter().filter(|c| **c == "Goblin Piker").count() as u32
            };
            s.assert_final(
                [
                    20 + if glowing && extra != Some("Witch Hunt") {
                        nonland as i32
                    } else {
                        0
                    },
                    (if extra == Some("Witch Hunt") { 14 } else { 18 }) - nonland as i32,
                ],
                initial_rad - nonland,
                if stifle { 0 } else { library.len() },
                extra == Some("Leyline of the Void"),
                Step::BeginningCombat,
            );
        }
        cases.push(s.case);
    }
    cases
}
