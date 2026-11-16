//! Ordinary choices for Pashalik's two printed abilities and their boundaries.
use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{Case, Decision, Expected, Flow, Source};
const MONS: &str = "Pashalik Mons";
const TOKEN: &str = "Goblin Token";
struct Script<'a> {
    game: Game<'a>,
    case: Case,
}
impl Script<'_> {
    fn act(&mut self, actor: Player, action: Action) {
        self.game.act(actor, &action).unwrap_or_else(|e| {
            panic!(
                "{} decision {} {actor:?} {action:?}: {e}",
                self.case.name,
                self.case.decisions.len()
            )
        });
        self.case.decisions.push(Decision { actor, action });
    }
    fn pass(&mut self) {
        self.act(self.game.decision_actor().unwrap(), Action::Pass);
    }
    fn id(&self, card: &str, zone: Zone) -> ObjectId {
        let a = self.game.observe(A);
        let b = self.game.observe(B);
        a.state
            .public_objects
            .iter()
            .chain(&a.state.own_hand)
            .chain(&b.state.own_hand)
            .find(|o| o.card == card && o.zone == zone)
            .unwrap()
            .id
    }
    fn tap(&mut self, actor: Player, card: &str, mana: Mana) {
        let source = self
            .game
            .observe(actor)
            .state
            .public_objects
            .iter()
            .find(|o| o.controller == actor && o.card == card && !o.tapped)
            .unwrap()
            .id;
        self.act(actor, Action::TapLand { source, mana });
    }
    fn choose(&mut self) -> bool {
        let actor = self.game.decision_actor().unwrap();
        if let Some(p) = self.game.replacement_prompt(actor).unwrap() {
            let before = self.game.snapshot().clone();
            assert!(
                self.game
                    .act(
                        actor.opponent(),
                        &Action::ChooseReplacement {
                            effect: p.effects[0].id
                        }
                    )
                    .is_err()
            );
            assert_eq!(self.game.snapshot(), &before);
            self.act(
                actor,
                Action::ChooseReplacement {
                    effect: p.effects[0].id,
                },
            );
            true
        } else if let Some(p) = self.game.trigger_target_prompt(actor).unwrap() {
            assert_eq!(actor, A);
            self.act(
                actor,
                Action::ChooseTriggerTarget {
                    ability: p.ability.object,
                    target: Some(Target::Player(B)),
                },
            );
            true
        } else if matches!(
            self.game.resolution_prompt(actor).unwrap(),
            Some(ResolutionPrompt::NameCard { .. })
        ) {
            self.act(
                actor,
                Action::Resolve {
                    choice: ResolutionChoice::NameCard { name: MONS.into() },
                },
            );
            true
        } else {
            false
        }
    }
    fn drain(&mut self) {
        for _ in 0..40 {
            if self.choose() {
                continue;
            }
            if self.game.observe(A).stack.is_empty() {
                return;
            }
            self.pass();
        }
        panic!("unsettled {}", self.case.name);
    }
}
pub fn cases(defs: &Definitions) -> Vec<Case> {
    let mut result = vec![];
    for (name, token, replacement, mode) in [
        ("pashalikSelf", false, "", "activate"),
        ("pashalikToken", true, "", "activate"),
        ("pashalikSelfRip", false, "rip", "activate"),
        ("pashalikTokenRip", true, "rip", "activate"),
        ("pashalikSelfLeyline", false, "leyline", "activate"),
        ("pashalikTokenLeyline", true, "leyline", "activate"),
        ("pashalikOverlap", false, "overlap", "activate"),
        ("pashalikCounterActivation", false, "", "counter_activation"),
        ("pashalikCounterDeath", false, "", "counter_death"),
        ("pashalikNonGoblinDies", false, "", "non_goblin"),
        ("pashalikOpponentGoblinDies", true, "", "opponent"),
        ("pashalikSourceDies", false, "", "source"),
        ("pashalikCastThenSacrifice", false, "", "cast"),
        ("pashalikNamedActivationDisabled", true, "", "named"),
    ] {
        let killing = matches!(mode, "non_goblin" | "opponent" | "source" | "named");
        let mut objects = vec![(
            MONS,
            A,
            if mode == "cast" {
                Zone::Hand
            } else {
                Zone::Battlefield
            },
        )];
        objects.extend(
            (0..if mode == "cast" {
                7
            } else if mode == "named" {
                6
            } else {
                4
            })
                .map(|_| ("Mountain", A, Zone::Battlefield)),
        );
        if mode == "named" {
            objects.push(("Disruptor Flute", A, Zone::Hand));
        }
        if token {
            objects.push((
                TOKEN,
                if mode == "opponent" { B } else { A },
                Zone::Battlefield,
            ));
        }
        if mode == "non_goblin" {
            objects.push(("Grizzly Bears", A, Zone::Battlefield));
        }
        if killing {
            objects.extend([
                ("Mountain", B, Zone::Battlefield),
                ("Lightning Bolt", B, Zone::Hand),
            ]);
        }
        if mode.starts_with("counter") {
            objects.extend([("Island", B, Zone::Battlefield), ("Stifle", B, Zone::Hand)]);
        }
        if replacement == "rip" || replacement == "overlap" {
            objects.push(("Rest in Peace", A, Zone::Battlefield));
        }
        if replacement == "leyline" || replacement == "overlap" {
            objects.push(("Leyline of the Void", B, Zone::Battlefield));
        }
        let setup = Setup {
            active: A,
            life: [20; 2],
            objects: objects
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
        };
        let mut s = Script {
            game: Game::with_turns(defs, &setup).unwrap(),
            case: Case {
                schema: 5,
                flow: Flow::Turns,
                name: name.into(),
                source: Source {
                    engine: "project".into(),
                    revision: "pashalik-v1".into(),
                    file: "crates/mtg-runner/tests/common/pashalik.rs".into(),
                    method: name.into(),
                    license: "project".into(),
                },
                setup: Some(setup),
                opening: None,
                random_outcomes: vec![],
                decisions: vec![],
                assertions: vec![],
            },
        };
        if mode == "cast" {
            for _ in 0..3 {
                s.tap(A, "Mountain", Mana::Red);
            }
            s.act(
                A,
                Action::CastCreature {
                    spell: s.id(MONS, Zone::Hand),
                    payment: [0, 0, 0, 3, 0, 0],
                },
            );
            s.drain();
        }
        if mode == "named" {
            for _ in 0..2 {
                s.tap(A, "Mountain", Mana::Red);
            }
            s.act(
                A,
                Action::CastSpell {
                    spell: s.id("Disruptor Flute", Zone::Hand),
                    payment: [0, 0, 0, 2, 0, 0],
                },
            );
            s.drain();
            for _ in 0..4 {
                s.tap(A, "Mountain", Mana::Red);
            }
            let source = s.id(MONS, Zone::Battlefield);
            assert!(s.game.sacrifice_activation_prompt(A, source).is_err());
            let before = s.game.snapshot().clone();
            assert!(
                s.game
                    .act(
                        A,
                        &Action::ActivateSacrifice {
                            source,
                            sacrifice: s.id(TOKEN, Zone::Battlefield),
                            payment: [0, 0, 0, 4, 0, 0]
                        }
                    )
                    .is_err()
            );
            assert_eq!(s.game.snapshot(), &before);
        }
        if killing {
            let target = s.id(
                match mode {
                    "opponent" | "named" => TOKEN,
                    "non_goblin" => "Grizzly Bears",
                    _ => MONS,
                },
                Zone::Battlefield,
            );
            s.pass();
            s.tap(B, "Mountain", Mana::Red);
            s.act(
                B,
                Action::Cast {
                    spell: s.id("Lightning Bolt", Zone::Hand),
                    target: Target::Object(target),
                    payment: [0, 0, 0, 1, 0, 0],
                },
            );
        } else {
            for _ in 0..4 {
                s.tap(A, "Mountain", Mana::Red);
            }
            let source = s.id(MONS, Zone::Battlefield);
            let sacrifice = if token {
                s.id(TOKEN, Zone::Battlefield)
            } else {
                source
            };
            s.act(
                A,
                Action::ActivateSacrifice {
                    source,
                    sacrifice,
                    payment: [0, 0, 0, 4, 0, 0],
                },
            );
            while s.choose() {}
            assert_eq!(s.game.observe(A).mana[0], [0; 6]);
            if mode.starts_with("counter") {
                let stack = s.game.observe(A).stack;
                assert_eq!(stack.len(), 2);
                let target = stack[usize::from(mode == "counter_death")].object;
                s.pass();
                s.tap(B, "Island", Mana::Blue);
                s.act(
                    B,
                    Action::Cast {
                        spell: s.id("Stifle", Zone::Hand),
                        target: Target::Object(target),
                        payment: [0, 1, 0, 0, 0, 0],
                    },
                );
            }
        }
        s.drain();
        let v = s.game.observe(A);
        let death = if killing {
            mode == "source" || mode == "named"
        } else {
            mode != "counter_death"
                && replacement != "rip"
                && replacement != "overlap"
                && (replacement != "leyline" || token)
        };
        let tokens = if killing || mode == "counter_activation" {
            0
        } else {
            2
        };
        assert_eq!(v.state.life, [20, if death { 19 } else { 20 }]);
        let actual: Vec<_> = v.state.public_objects.iter().filter(|o| o.token).collect();
        assert_eq!(actual.len(), tokens);
        assert!(
            actual
                .iter()
                .all(|o| o.card == TOKEN && o.controller == A && o.zone == Zone::Battlefield)
        );
        assert!(v.stack.is_empty());
        assert_eq!(v.progress, Progress::Active);
        s.case.assertions.push(Expected {
            checkpoint: s.case.decisions.len(),
            life: v.state.life,
            stack_size: 0,
            progress: Progress::Active,
            step: None,
            creatures: Some(v.creatures),
            hand_sizes: Some([0, 0]),
            library_sizes: Some([0, 0]),
        });
        result.push(s.case);
    }
    result
}
