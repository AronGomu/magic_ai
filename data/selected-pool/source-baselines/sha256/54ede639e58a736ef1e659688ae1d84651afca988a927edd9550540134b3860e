//! Supplier entry/death, milling and replacement scenarios using normal actions.
use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision, Flow, Source};
const SUPPLIER: &str = "Stitcher's Supplier";
struct Script<'a> {
    game: Game<'a>,
    case: Case,
}
impl<'a> Script<'a> {
    fn new(defs: &'a Definitions, name: &str, objects: &[(&str, Player, Zone)]) -> Self {
        let setup = Setup {
            active: A,
            life: [20; 2],
            objects: objects
                .iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: (*card).into(),
                    owner: *owner,
                    zone: *zone,
                })
                .collect(),
        };
        Self {
            game: Game::with_turns(defs, &setup).unwrap(),
            case: Case {
                schema: 5,
                flow: Flow::Turns,
                name: name.into(),
                source: Source {
                    engine: "project".into(),
                    revision: "supplier-v1".into(),
                    file: "crates/mtg-runner/tests/common/supplier.rs".into(),
                    method: name.into(),
                    license: "project".into(),
                },
                setup: Some(setup),
                opening: None,
                random_outcomes: vec![],
                decisions: vec![],
                assertions: vec![],
            },
        }
    }
    fn act(&mut self, actor: Player, action: Action) {
        self.game.act(actor, &action).unwrap_or_else(|e| {
            panic!(
                "{} at {} {actor:?} {action:?}: {e}",
                self.case.name,
                self.case.decisions.len()
            )
        });
        self.case.decisions.push(Decision { actor, action });
    }
    fn pass(&mut self) {
        self.act(self.game.decision_actor().unwrap(), Action::Pass);
    }
    fn id(&self, actor: Player, card: &str, zone: Zone) -> ObjectId {
        let v = self.game.observe(actor);
        v.state
            .public_objects
            .iter()
            .chain(&v.state.own_hand)
            .find(|o| o.owner == actor && o.card == card && o.zone == zone)
            .unwrap()
            .id
    }
    fn tap(&mut self, actor: Player, name: &str, mana: Mana) {
        let source = self
            .game
            .observe(actor)
            .state
            .public_objects
            .iter()
            .find(|o| o.card == name && o.controller == actor && !o.tapped)
            .unwrap()
            .id;
        self.act(actor, Action::TapLand { source, mana });
    }
    fn drain(&mut self) {
        for _ in 0..50 {
            let actor = self.game.decision_actor().unwrap();
            if let Some(p) = self.game.replacement_prompt(actor).unwrap() {
                self.act(
                    actor,
                    Action::ChooseReplacement {
                        effect: p.effects[0].id,
                    },
                );
            } else if self.game.observe(A).stack.is_empty() {
                return;
            } else {
                self.pass();
            }
        }
        panic!("unsettled supplier scenario");
    }
}
pub fn cases(defs: &Definitions) -> Vec<Case> {
    let mut cases = vec![];
    for (name, size, replacement, owner, mode) in [
        ("supplierEntryDeath", 6, None, A, "ordinary"),
        ("supplierRip", 6, Some("Rest in Peace"), A, "ordinary"),
        (
            "supplierLeylineOpponent",
            6,
            Some("Leyline of the Void"),
            B,
            "ordinary",
        ),
        (
            "supplierLeylineOwn",
            6,
            Some("Leyline of the Void"),
            A,
            "ordinary",
        ),
        ("supplierShort", 2, None, A, "ordinary"),
        ("supplierEmpty", 0, None, A, "ordinary"),
        ("supplierSuppression", 4, None, A, "suppression"),
        ("supplierOverlap", 4, Some("Rest in Peace"), A, "overlap"),
        ("supplierCountered", 6, None, A, "counter"),
        ("supplierTriggerCountered", 6, None, A, "counter_trigger"),
    ] {
        let mut objects = vec![
            ("Swamp", A, Zone::Battlefield),
            (SUPPLIER, A, Zone::Hand),
            ("Mountain", B, Zone::Battlefield),
            ("Lightning Bolt", B, Zone::Hand),
        ];
        for i in 0..size {
            objects.push((
                ["Island", "Mountain", "Forest", "Plains"][i % 4],
                A,
                Zone::Library,
            ));
        }
        if let Some(card) = replacement {
            objects.push((card, owner, Zone::Battlefield));
        }
        if mode == "suppression" {
            objects.push(("Torpor Orb", A, Zone::Battlefield));
        }
        if mode == "overlap" {
            objects.push(("Leyline of the Void", B, Zone::Battlefield));
        }
        if mode == "counter" || mode == "counter_trigger" {
            objects.push(("Island", B, Zone::Battlefield));
            objects.push(("Island", B, Zone::Battlefield));
            objects.push((
                if mode == "counter" {
                    "Counterspell"
                } else {
                    "Consign to Memory"
                },
                B,
                Zone::Hand,
            ));
        }
        let mut s = Script::new(defs, name, &objects);
        s.tap(A, "Swamp", Mana::Black);
        s.act(
            A,
            Action::CastCreature {
                spell: s.id(A, SUPPLIER, Zone::Hand),
                payment: [0, 0, 1, 0, 0, 0],
            },
        );
        if mode == "counter_trigger" {
            s.pass();
            s.pass();
        }
        if mode == "counter" || mode == "counter_trigger" {
            s.pass();
            s.tap(B, "Island", Mana::Blue);
            if mode == "counter" {
                s.tap(B, "Island", Mana::Blue);
            }
            let target = s.game.observe(B).stack.last().unwrap().object;
            let card = if mode == "counter" {
                "Counterspell"
            } else {
                "Consign to Memory"
            };
            if mode == "counter" {
                s.act(
                    B,
                    Action::Cast {
                        spell: s.id(B, card, Zone::Hand),
                        target: Target::Object(target),
                        payment: [0, 2, 0, 0, 0, 0],
                    },
                );
            } else {
                s.act(
                    B,
                    Action::CastReplicate {
                        spell: s.id(B, card, Zone::Hand),
                        target: Target::Object(target),
                        times: 0,
                        payment: [0, 1, 0, 0, 0, 0],
                    },
                );
            }
        }
        s.drain();
        if mode != "counter" {
            s.pass();
            s.tap(B, "Mountain", Mana::Red);
            s.act(
                B,
                Action::Cast {
                    spell: s.id(B, "Lightning Bolt", Zone::Hand),
                    target: Target::Object(s.id(A, SUPPLIER, Zone::Battlefield)),
                    payment: [0, 0, 0, 1, 0, 0],
                },
            );
            s.drain();
        }
        let view = s.game.observe(A);
        let replaced =
            replacement.is_some() && (replacement == Some("Rest in Peace") || owner == B);
        let milled = if mode == "counter" {
            0
        } else if replaced || mode == "suppression" || mode == "counter_trigger" {
            3.min(size)
        } else {
            6.min(size)
        };
        assert_eq!(view.state.library_sizes, [size - milled, 0]);
        assert_eq!(view.progress, Progress::Active);
        assert!(view.stack.is_empty() && view.creatures.is_empty());
        let expected_zone = if replaced {
            Zone::Exile
        } else {
            Zone::Graveyard
        };
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.card == SUPPLIER && o.zone == expected_zone)
        );
        let actual: Vec<_> = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.owner == A && o.zone == expected_zone && o.card != SUPPLIER)
            .map(|o| o.card.as_str())
            .collect();
        let mut actual = actual;
        actual.sort();
        let mut expected: Vec<_> = (0..milled)
            .map(|i| ["Island", "Mountain", "Forest", "Plains"][i % 4])
            .collect();
        expected.sort();
        assert_eq!(actual, expected);
        s.case.assertions.push(rules::Expected {
            checkpoint: s.case.decisions.len(),
            life: [20; 2],
            stack_size: 0,
            progress: Progress::Active,
            step: Some(Step::PrecombatMain),
            creatures: Some(vec![]),
            hand_sizes: Some(view.state.hand_sizes),
            library_sizes: Some(view.state.library_sizes),
        });
        cases.push(s.case);
    }
    cases
}
