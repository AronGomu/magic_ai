//! Two upstream Zulaport translations and six devour boundary scenarios.
use Player::{One as A, Two as B};
use mtg_core::{CounterKind::PlusOnePlusOne, Player, Zone, game::*};
use mtg_replay::rules::{Case, Decision, Expected, Flow, Source};

struct Script<'a> {
    game: Game<'a>,
    case: Case,
    sacrifices: usize,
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
        if let Some(p) = self.game.replacement_prompt(actor).unwrap() {
            self.act(
                actor,
                Action::ChooseReplacement {
                    effect: p.effects[0].id,
                },
            );
        } else if let Some(p) = self.game.resolution_prompt(actor).unwrap() {
            let ResolutionPrompt::Devour(p) = p else {
                panic!("unexpected resolution")
            };
            self.act(
                actor,
                Action::Resolve {
                    choice: ResolutionChoice::Devour {
                        creatures: p.candidates.into_iter().take(self.sacrifices).collect(),
                    },
                },
            );
        } else if let Some(p) = self.game.trigger_prompt(actor).unwrap() {
            self.act(
                actor,
                Action::OrderTriggers {
                    abilities: p.abilities.iter().map(|t| t.object).collect(),
                },
            );
        } else {
            self.act(actor, Action::Pass);
        }
    }
}

pub fn cases(defs: &Definitions) -> Vec<Case> {
    let mut cases = vec![];
    for (name, sacrifices, extra, flash) in [
        ("zulaportDies", 0, None, false),
        ("zulaportDevoured", 2, None, false),
        ("devourDecline", 0, None, false),
        ("devourPartial", 1, None, false),
        ("devourExiled", 2, Some("Leyline of the Void"), false),
        ("devourOverlap", 2, Some("overlap"), false),
        ("devourNoGain", 2, Some("Witch Hunt"), false),
        ("devourFlash", 2, None, true),
    ] {
        let dies = name == "zulaportDies";
        let caster = if flash { B } else { A };
        let mut objects = vec![SetupObject {
            card: "Zulaport Cutthroat".into(),
            owner: caster,
            zone: Zone::Battlefield,
        }];
        if dies {
            objects.push(SetupObject {
                card: "Mountain".into(),
                owner: B,
                zone: Zone::Battlefield,
            });
            objects.push(SetupObject {
                card: "Lightning Bolt".into(),
                owner: B,
                zone: Zone::Hand,
            });
        } else {
            objects.push(SetupObject {
                card: "Grizzly Bears".into(),
                owner: caster,
                zone: Zone::Battlefield,
            });
            for _ in 0..3 {
                objects.push(SetupObject {
                    card: "Forest".into(),
                    owner: caster,
                    zone: Zone::Battlefield,
                });
            }
            objects.push(SetupObject {
                card: "Gluttonous Slime".into(),
                owner: caster,
                zone: Zone::Hand,
            });
        }
        if let Some(extra) = extra {
            let cards = if extra == "overlap" {
                vec!["Leyline of the Void", "Rest in Peace"]
            } else {
                vec![extra]
            };
            for card in cards {
                objects.push(SetupObject {
                    card: card.into(),
                    owner: B,
                    zone: Zone::Battlefield,
                });
            }
        }
        let setup = Setup {
            active: A,
            life: [20; 2],
            objects,
        };
        let source = if matches!(name, "zulaportDies" | "zulaportDevoured") {
            Source {engine:"xmage".into(),revision:"688ee53a9a2dc4646bf0588cd900f2ab91ca45e8".into(),file:"Mage.Tests/src/test/java/org/mage/test/cards/triggers/dies/ZulaportCutthroatTest.java".into(),method:if dies {"testDiesAndControllerDamage"}else{"testTriggersWhenDevoured"}.into(),license:"MIT".into()}
        } else {
            Source {
                engine: "project".into(),
                revision: "schema-41".into(),
                file: "crates/mtg-runner/tests/common/devour.rs".into(),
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
            sacrifices,
        };
        if dies || flash {
            s.act(A, Action::Pass);
        }
        let actor = if dies { B } else { caster };
        let view = s.game.observe(actor);
        for land in
            view.state.public_objects.iter().filter(|o| {
                o.controller == actor && matches!(o.card.as_str(), "Forest" | "Mountain")
            })
        {
            s.act(
                actor,
                Action::TapLand {
                    source: land.id,
                    mana: if dies { Mana::Red } else { Mana::Green },
                },
            );
        }
        let spell = view.state.own_hand[0].id;
        if dies {
            s.act(
                B,
                Action::Cast {
                    spell,
                    target: Target::Object(
                        view.state
                            .public_objects
                            .iter()
                            .find(|o| o.card == "Zulaport Cutthroat")
                            .unwrap()
                            .id,
                    ),
                    payment: [0, 0, 0, 1, 0, 0],
                },
            );
        } else {
            s.act(
                caster,
                Action::CastCreature {
                    spell,
                    payment: [0, 0, 0, 0, 3, 0],
                },
            );
        }
        for _ in 0..50 {
            if s.game.observe(A).turn.unwrap().step == Step::BeginningCombat {
                break;
            }
            s.next();
        }
        let view = s.game.observe(A);
        assert_eq!(view.turn.unwrap().step, Step::BeginningCombat);
        assert!(view.stack.is_empty());
        let exiled = matches!(extra, Some("Leyline of the Void" | "overlap"));
        let drain = if dies {
            1
        } else if exiled {
            0
        } else {
            sacrifices as i32
        };
        let gain = if extra == Some("Witch Hunt") {
            0
        } else {
            drain
        };
        let life = if flash {
            [20 - drain, 20 + gain]
        } else {
            [20 + gain, 20 - drain]
        };
        assert_eq!(view.state.life, life, "{name}");
        let destination = if exiled { Zone::Exile } else { Zone::Graveyard };
        assert_eq!(
            view.state
                .public_objects
                .iter()
                .filter(|o| o.zone == destination
                    && matches!(o.card.as_str(), "Zulaport Cutthroat" | "Grizzly Bears"))
                .count(),
            if dies { 1 } else { sacrifices }
        );
        if !dies {
            let slime = view
                .state
                .public_objects
                .iter()
                .find(|o| o.card == "Gluttonous Slime")
                .unwrap();
            assert_eq!(slime.zone, Zone::Battlefield);
            assert_eq!(
                slime.counters.get(&PlusOnePlusOne).copied().unwrap_or(0),
                sacrifices as u16
            );
        }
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
