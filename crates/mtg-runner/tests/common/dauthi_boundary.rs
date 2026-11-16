//! Ordinary Dauthi boundary scenarios; project-authored, not upstream test translations.
use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{Case, Decision, Expected, Flow, Source};
const DAUTHI: &str = "Dauthi Voidwalker";
struct Script<'a> {
    game: Game<'a>,
    case: Case,
}
impl Script<'_> {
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
            let actor = self.game.decision_actor().unwrap();
            if let Some(TurnPrompt::Attackers(_)) = self.game.turn_prompt(actor).unwrap() {
                self.act(actor, Action::DeclareAttackers { attackers: vec![] });
            } else {
                self.pass();
            }
        }
        panic!("step not reached");
    }
    fn activate(&mut self) {
        let source = self.object(DAUTHI, Zone::Battlefield).id;
        self.act(
            A,
            Action::ActivateSacrifice {
                source,
                sacrifice: source,
                payment: [0; 6],
            },
        );
    }
}

pub fn cases(defs: &Definitions) -> Vec<Case> {
    let mut result = vec![];
    for name in [
        "dauthiBoundaryExpires",
        "dauthiBoundaryReexiled",
        "dauthiBoundaryStifled",
        "dauthiBoundaryEmpty",
    ] {
        let mut objects = vec![(DAUTHI, A, Zone::Battlefield)];
        if name != "dauthiBoundaryEmpty" {
            objects.extend([
                ("Balduvian Bears", B, Zone::Battlefield),
                ("Lightning Bolt", A, Zone::Hand),
                ("Mountain", A, Zone::Battlefield),
            ]);
        }
        if name == "dauthiBoundaryReexiled" {
            objects.extend([
                ("Swords to Plowshares", B, Zone::Hand),
                ("Plains", B, Zone::Battlefield),
            ]);
        }
        if name == "dauthiBoundaryStifled" {
            objects.extend([("Stifle", B, Zone::Hand), ("Island", B, Zone::Battlefield)]);
        }
        if name == "dauthiBoundaryExpires" {
            objects.extend([("Island", A, Zone::Library), ("Forest", B, Zone::Library)]);
        }
        let mut s = Script::new(defs, name, name, objects);
        if name != "dauthiBoundaryEmpty" {
            s.tap(A, "Mountain", Mana::Red);
            s.act(
                A,
                Action::Cast {
                    spell: ObjectId(3),
                    target: Target::Object(ObjectId(2)),
                    payment: [0, 0, 0, 1, 0, 0],
                },
            );
            s.drain();
            s.expect([20; 2]);
        }
        if name == "dauthiBoundaryEmpty" {
            s.activate();
            s.drain();
            assert!(s.game.observe(A).exile_play_permissions.is_empty());
            s.expect([20; 2]);
        } else if name == "dauthiBoundaryStifled" {
            s.activate();
            s.pass();
            s.tap(B, "Island", Mana::Blue);
            let target = s.game.observe(A).stack[0].object;
            s.act(
                B,
                Action::Cast {
                    spell: ObjectId(5),
                    target: Target::Object(target),
                    payment: [0, 1, 0, 0, 0, 0],
                },
            );
            s.drain();
            assert!(s.game.observe(A).exile_play_permissions.is_empty());
            assert_eq!(
                s.object("Balduvian Bears", Zone::Exile)
                    .counters
                    .get(&mtg_core::CounterKind::Void),
                Some(&1)
            );
            s.expect([20; 2]);
        } else {
            s.choose("Balduvian Bears");
            s.expect([20; 2]);
            let chosen = s.object("Balduvian Bears", Zone::Exile).id;
            if name == "dauthiBoundaryExpires" {
                s.until(B, Step::Upkeep);
                assert!(s.game.observe(A).exile_play_permissions.is_empty());
                assert_eq!(s.object("Balduvian Bears", Zone::Exile).id, chosen);
                assert_eq!(
                    s.object("Balduvian Bears", Zone::Exile)
                        .counters
                        .get(&mtg_core::CounterKind::Void),
                    Some(&1)
                );
                s.expect([20; 2]);
            } else {
                s.act(
                    A,
                    Action::CastCreature {
                        spell: chosen,
                        payment: [0; 6],
                    },
                );
                s.drain();
                let creature = s.object("Balduvian Bears", Zone::Battlefield);
                assert_eq!(creature.controller, A);
                assert_eq!(creature.owner, B);
                s.pass();
                s.tap(B, "Plains", Mana::White);
                s.act(
                    B,
                    Action::Cast {
                        spell: ObjectId(5),
                        target: Target::Object(creature.id),
                        payment: [1, 0, 0, 0, 0, 0],
                    },
                );
                s.drain();
                let reexiled = s.object("Balduvian Bears", Zone::Exile);
                assert_ne!(reexiled.id, chosen);
                assert!(reexiled.counters.is_empty());
                assert!(s.game.observe(A).exile_play_permissions.is_empty());
                s.expect([22, 20]);
            }
        }
        result.push(s.case);
    }
    result
}
impl<'a> Script<'a> {
    fn new(
        defs: &'a Definitions,
        name: &str,
        method: &str,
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
        Self {
            game: Game::with_turns(defs, &setup).unwrap(),
            case: Case {
                schema: 5,
                flow: Flow::Turns,
                name: name.into(),
                source: Source {
                    engine: "magic-ai".into(),
                    revision: "schema-38".into(),
                    file: "crates/mtg-runner/tests/common/dauthi_boundary.rs".into(),
                    method: method.into(),
                    license: "MIT".into(),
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
    fn drain(&mut self) {
        for _ in 0..20 {
            if self.game.observe(A).stack.is_empty() {
                return;
            }
            self.pass();
        }
        panic!("unsettled");
    }
    fn object(&self, card: &str, zone: Zone) -> mtg_core::PublicObject {
        let a = self.game.observe(A);
        let b = self.game.observe(B);
        a.state
            .public_objects
            .iter()
            .chain(&a.state.own_hand)
            .chain(&b.state.own_hand)
            .find(|o| o.card == card && o.zone == zone)
            .unwrap()
            .clone()
    }
    fn tap(&mut self, actor: Player, card: &str, mana: Mana) {
        let id = self
            .game
            .observe(actor)
            .state
            .public_objects
            .iter()
            .find(|o| {
                o.card == card && o.controller == actor && !o.tapped && o.zone == Zone::Battlefield
            })
            .unwrap()
            .id;
        self.act(actor, Action::TapLand { source: id, mana });
    }
    fn choose(&mut self, card: &str) {
        let source = self.object(DAUTHI, Zone::Battlefield).id;
        self.act(
            A,
            Action::ActivateSacrifice {
                source,
                sacrifice: source,
                payment: [0; 6],
            },
        );
        self.pass();
        self.pass();
        let chosen = self.object(card, Zone::Exile);
        assert_eq!(chosen.owner, B);
        assert_eq!(chosen.counters.get(&mtg_core::CounterKind::Void), Some(&1));
        let prompt = self.game.resolution_prompt(A).unwrap().unwrap();
        let ResolutionPrompt::ExilePlayPermission { actor, cards } = prompt else {
            panic!("wrong prompt")
        };
        assert_eq!(actor, A);
        assert!(cards.iter().any(|c| c.id == chosen.id));
        let before = self.game.snapshot().clone();
        let choice = ResolutionChoice::ExilePlayPermission { card: chosen.id };
        assert!(
            self.game
                .act(
                    B,
                    &Action::Resolve {
                        choice: choice.clone()
                    }
                )
                .is_err()
        );
        assert_eq!(self.game.snapshot(), &before);
        assert!(
            self.game
                .act(
                    A,
                    &Action::Resolve {
                        choice: ResolutionChoice::ExilePlayPermission { card: source }
                    }
                )
                .is_err()
        );
        assert_eq!(self.game.snapshot(), &before);
        self.act(A, Action::Resolve { choice });
        assert!(self.game.observe(A).stack.is_empty());
        assert_eq!(self.game.observe(A).exile_play_permissions.len(), 1);
    }
    fn expect(&mut self, life: [i32; 2]) {
        let view = self.game.observe(A);
        assert_eq!(view.state.life, life);
        assert!(view.stack.is_empty());
        self.case.assertions.push(Expected {
            checkpoint: self.case.decisions.len(),
            life,
            stack_size: 0,
            progress: Progress::Active,
            step: None,
            creatures: Some(view.creatures),
            hand_sizes: None,
            library_sizes: None,
        });
    }
}
