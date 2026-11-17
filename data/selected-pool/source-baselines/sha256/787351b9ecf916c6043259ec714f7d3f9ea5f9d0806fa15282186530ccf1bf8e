//! Ordinary decisions for Gust's four preserved upstream cases and boundaries.
use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{Case, Decision, Expected, Flow, Source};
const GUST: &str = "Fracturing Gust";
const HUNT: &str = "Witch Hunt";
const GUARDIAN: &str = "Guardian Automaton";
const STEEL: &str = "Darksteel Gargoyle";
const ORNI: &str = "Ornithopter";

struct Script<'a> {
    game: Game<'a>,
    case: Case,
}
impl<'a> Script<'a> {
    fn new(
        defs: &'a Definitions,
        name: &str,
        method: Option<&str>,
        objects: Vec<(&str, Player, Zone)>,
    ) -> Self {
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
        let source = if let Some(method) = method {
            Source {
            engine: "xmage".into(), revision: "688ee53a9a2dc4646bf0588cd900f2ab91ca45e8".into(),
            file: "Mage.Tests/src/test/java/org/mage/test/cards/single/shm/FracturingGustTest.java".into(),
            method: method.into(), license: "MIT".into(),
        }
        } else {
            Source {
                engine: "project".into(),
                revision: "fracturing-gust-v1".into(),
                file: "crates/mtg-runner/tests/common/gust.rs".into(),
                method: name.into(),
                license: "project".into(),
            }
        };
        Self {
            game: Game::with_turns(defs, &setup).unwrap(),
            case: Case {
                schema: 5,
                flow: Flow::Turns,
                name: name.into(),
                source,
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
                "{} #{} {actor:?} {action:?}: {e}",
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
        let id = self
            .game
            .observe(actor)
            .state
            .public_objects
            .iter()
            .find(|o| {
                o.card == card && o.controller == actor && o.zone == Zone::Battlefield && !o.tapped
            })
            .unwrap()
            .id;
        self.act(actor, Action::TapLand { source: id, mana });
    }
    fn choices(&mut self) -> bool {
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
        } else if let Some(p) = self.game.trigger_prompt(actor).unwrap() {
            self.act(
                actor,
                Action::OrderTriggers {
                    abilities: p.abilities.iter().rev().map(|s| s.object).collect(),
                },
            );
            true
        } else {
            false
        }
    }
    fn drain(&mut self) {
        for _ in 0..80 {
            if self.choices() {
                continue;
            }
            if self.game.observe(A).stack.is_empty() {
                return;
            }
            self.pass();
        }
        panic!("unsettled {}", self.case.name);
    }
    fn expect(&mut self, life: [i32; 2], stack: usize) {
        let view = self.game.observe(A);
        assert_eq!(view.state.life, life, "{} life", self.case.name);
        assert_eq!(view.stack.len(), stack, "{} stack", self.case.name);
        self.case.assertions.push(Expected {
            checkpoint: self.case.decisions.len(),
            life,
            stack_size: stack,
            progress: Progress::Active,
            step: None,
            creatures: Some(view.creatures),
            hand_sizes: None,
            library_sizes: None,
        });
    }
    fn zone(&self, card: &str, owner: Player, zone: Zone) {
        assert!(
            self.game
                .observe(A)
                .state
                .public_objects
                .iter()
                .any(|o| o.card == card && o.owner == owner && o.zone == zone),
            "{}: {card} {owner:?} {zone:?}",
            self.case.name
        );
    }
    fn until(&mut self, active: Player, step: Step) {
        for _ in 0..140 {
            let view = self.game.observe(A);
            if view
                .turn
                .as_ref()
                .is_some_and(|t| t.active == active && t.step == step)
            {
                return;
            }
            if self.choices() {
                continue;
            }
            let actor = self.game.decision_actor().unwrap();
            if let Some(TurnPrompt::Attackers(_)) = self.game.turn_prompt(actor).unwrap() {
                self.act(actor, Action::DeclareAttackers { attackers: vec![] });
            } else {
                self.pass();
            }
        }
        panic!("step not reached");
    }
}

pub fn cases(defs: &Definitions) -> Vec<Case> {
    let bf = Zone::Battlefield;
    let mut result = vec![];
    for (name, method, permanents, life, mode, white) in [
        (
            "gustStatic",
            Some("testWithStaticAbility"),
            vec![(HUNT, B)],
            [22, 20],
            "",
            0,
        ),
        (
            "gustDeath",
            Some("testWithTriggerdAbility"),
            vec![(GUARDIAN, A)],
            [25, 20],
            "",
            0,
        ),
        (
            "gustIndestructible",
            Some("testWithIndestructible"),
            vec![(STEEL, B)],
            [20, 20],
            "",
            0,
        ),
        (
            "gustRip",
            Some("testWithRestInPeace"),
            vec![(ORNI, B), ("Rest in Peace", B)],
            [24, 20],
            "",
            0,
        ),
        ("gustEmpty", None, vec![], [20, 20], "", 0),
        (
            "gustMixed",
            None,
            vec![
                (GUARDIAN, A),
                (ORNI, B),
                (STEEL, B),
                (HUNT, B),
                ("Grizzly Bears", B),
            ],
            [29, 20],
            "",
            0,
        ),
        (
            "gustOverlap",
            None,
            vec![
                (GUARDIAN, A),
                (ORNI, B),
                ("Rest in Peace", A),
                ("Leyline of the Void", B),
            ],
            [28, 20],
            "",
            0,
        ),
        (
            "gustOpposingGuardian",
            None,
            vec![(GUARDIAN, B)],
            [22, 23],
            "",
            0,
        ),
        (
            "gustTwoGuardians",
            None,
            vec![(GUARDIAN, A), (GUARDIAN, B)],
            [27, 23],
            "",
            0,
        ),
        ("gustWhite", None, vec![(ORNI, B)], [22, 20], "hybrid", 3),
        (
            "gustWhiteGreen",
            None,
            vec![(ORNI, B)],
            [22, 20],
            "hybrid",
            1,
        ),
        (
            "gustGreenWhite",
            None,
            vec![(ORNI, B)],
            [22, 20],
            "hybrid",
            2,
        ),
        (
            "gustCountered",
            None,
            vec![(ORNI, B)],
            [20, 20],
            "counter",
            0,
        ),
        (
            "gustStifledDeath",
            None,
            vec![(GUARDIAN, A)],
            [22, 20],
            "stifle",
            0,
        ),
        (
            "gustCreatureLeaves",
            None,
            vec![(GUARDIAN, A)],
            [23, 20],
            "swords",
            0,
        ),
    ] {
        let mut objects = vec![(GUST, A, Zone::Hand)];
        if mode == "hybrid" {
            objects.extend((0..white).map(|_| ("Plains", A, bf)));
            objects.extend((white..3).map(|_| ("Forest", A, bf)));
            objects.extend((0..2).map(|_| ("Island", A, bf)));
        } else {
            objects.extend((0..5).map(|_| ("Forest", A, bf)));
        }
        objects.extend(permanents.iter().map(|(name, owner)| (*name, *owner, bf)));
        match mode {
            "counter" => {
                objects.push(("Counterspell", B, Zone::Hand));
                objects.extend((0..2).map(|_| ("Island", B, bf)));
            }
            "stifle" => {
                objects.push(("Stifle", B, Zone::Hand));
                objects.push(("Island", B, bf));
            }
            "swords" => {
                objects.push(("Swords to Plowshares", B, Zone::Hand));
                objects.push(("Plains", B, bf));
            }
            _ => {}
        }
        let mut s = Script::new(defs, name, method, objects);
        let payment = if mode == "hybrid" {
            for _ in 0..white {
                s.tap(A, "Plains", Mana::White);
            }
            for _ in white..3 {
                s.tap(A, "Forest", Mana::Green);
            }
            for _ in 0..2 {
                s.tap(A, "Island", Mana::Blue);
            }
            [white, 2, 0, 0, 3 - white, 0]
        } else {
            for _ in 0..5 {
                s.tap(A, "Forest", Mana::Green);
            }
            [0, 0, 0, 0, 5, 0]
        };
        let id = s.id(GUST, Zone::Hand);
        let prompt = s.game.spell_cast_prompt(A, id).unwrap();
        assert_eq!(prompt.cost.hybrid[3], 3);
        s.act(A, Action::CastSpell { spell: id, payment });
        if mode == "stifle" {
            s.pass();
            s.pass();
            while s.choices() {}
            s.expect([22, 20], 1);
        }
        if matches!(mode, "counter" | "stifle" | "swords") {
            let target = if mode == "swords" {
                s.id(GUARDIAN, bf)
            } else {
                s.game.observe(A).stack[0].object
            };
            s.pass();
            let (card, land, mana, count, payment) = match mode {
                "counter" => ("Counterspell", "Island", Mana::Blue, 2, [0, 2, 0, 0, 0, 0]),
                "stifle" => ("Stifle", "Island", Mana::Blue, 1, [0, 1, 0, 0, 0, 0]),
                _ => (
                    "Swords to Plowshares",
                    "Plains",
                    Mana::White,
                    1,
                    [1, 0, 0, 0, 0, 0],
                ),
            };
            for _ in 0..count {
                s.tap(B, land, mana);
            }
            s.act(
                B,
                Action::Cast {
                    spell: s.id(card, Zone::Hand),
                    target: Target::Object(target),
                    payment,
                },
            );
        }
        s.drain();
        s.expect(life, 0);
        s.zone(GUST, A, Zone::Graveyard);
        let replaced = matches!(name, "gustRip" | "gustOverlap");
        for (card, owner) in permanents {
            let zone = if card == STEEL || card == "Grizzly Bears" || mode == "counter" {
                bf
            } else if replaced || mode == "swords" {
                Zone::Exile
            } else {
                Zone::Graveyard
            };
            s.zone(card, owner, zone);
        }
        result.push(s.case);
    }
    for (name, mode) in [
        ("witchCycle", "cycle"),
        ("witchStifledEnd", "stifle"),
        ("witchDestroyedEnd", "destroy_end"),
        ("witchDestroyedUpkeep", "destroy_upkeep"),
    ] {
        let owner = if mode == "destroy_upkeep" { B } else { A };
        let mut objects = vec![(HUNT, owner, bf)];
        if mode == "stifle" {
            objects.extend([("Stifle", A, Zone::Hand), ("Island", A, bf)]);
        }
        if mode.starts_with("destroy") {
            objects.push((GUST, A, Zone::Hand));
            objects.extend((0..5).map(|_| ("Forest", A, bf)));
        }
        for owner in [A, B] {
            objects.extend((0..4).map(|_| ("Forest", owner, Zone::Library)));
        }
        let mut s = Script::new(defs, name, None, objects);
        if mode == "destroy_upkeep" {
            s.until(B, Step::Upkeep);
            s.pass();
        } else {
            s.until(A, Step::End);
        }
        assert_eq!(s.game.observe(A).stack.len(), 1);
        if mode == "cycle" {
            s.drain();
            assert_eq!(
                s.game
                    .observe(A)
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.card == HUNT)
                    .unwrap()
                    .controller,
                B
            );
            s.until(B, Step::Upkeep);
            s.drain();
            s.expect([20, 16], 0);
            s.until(B, Step::End);
            s.drain();
            s.until(A, Step::Upkeep);
            s.drain();
            s.expect([16, 16], 0);
        } else {
            if mode == "stifle" {
                s.tap(A, "Island", Mana::Blue);
                let target = s.game.observe(A).stack[0].object;
                s.act(
                    A,
                    Action::Cast {
                        spell: s.id("Stifle", Zone::Hand),
                        target: Target::Object(target),
                        payment: [0, 1, 0, 0, 0, 0],
                    },
                );
            } else {
                for _ in 0..5 {
                    s.tap(A, "Forest", Mana::Green);
                }
                s.act(
                    A,
                    Action::CastSpell {
                        spell: s.id(GUST, Zone::Hand),
                        payment: [0, 0, 0, 0, 5, 0],
                    },
                );
            }
            s.drain();
            s.expect(
                if mode == "stifle" {
                    [20, 20]
                } else if mode == "destroy_upkeep" {
                    [22, 16]
                } else {
                    [22, 20]
                },
                0,
            );
            s.zone(
                HUNT,
                owner,
                if mode == "stifle" {
                    bf
                } else {
                    Zone::Graveyard
                },
            );
        }
        result.push(s.case);
    }
    result
}
