//! Project-authored Dauthi tap-readiness scenarios.
use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{Case, Decision, Expected, Flow, Source};
const DAUTHI: &str = "Dauthi Voidwalker";
struct Script<'a> {
    game: Game<'a>,
    case: Case,
}
impl Script<'_> {
    fn activation(&self) -> Action {
        let source = self.object(DAUTHI, Zone::Battlefield).id;
        Action::ActivateSacrifice {
            source,
            sacrifice: source,
            payment: [0; 6],
        }
    }
    fn reject_activation(&mut self, actor: Player) {
        let source = self.object(DAUTHI, Zone::Battlefield).id;
        assert!(
            self.game
                .sacrifice_activation_prompt(actor, source)
                .is_err()
        );
        let before = self.game.snapshot().clone();
        assert!(self.game.act(actor, &self.activation()).is_err());
        assert_eq!(self.game.snapshot(), &before);
    }
    fn until(&mut self, turn: u32, step: Step, attack: bool) {
        for _ in 0..160 {
            let view = self.game.observe(A);
            let t = view.turn.as_ref().unwrap();
            if t.number == turn && t.step == step {
                return;
            }
            let actor = self.game.decision_actor().unwrap();
            match self.game.turn_prompt(actor).unwrap() {
                Some(TurnPrompt::Attackers(p)) => self.act(
                    actor,
                    Action::DeclareAttackers {
                        attackers: if attack { p.candidates } else { vec![] },
                    },
                ),
                Some(TurnPrompt::Blockers(p)) => {
                    assert!(p.legal_pairs.is_empty());
                    self.act(actor, Action::DeclareBlockers { blocks: vec![] });
                }
                Some(TurnPrompt::CombatDamage(p)) => {
                    let assignments = p
                        .sources
                        .into_iter()
                        .map(|source| {
                            assert_eq!(source.recipients.len(), 1);
                            DamageAssignment {
                                source: source.source,
                                damage: vec![DamagePortion {
                                    recipient: source.recipients[0],
                                    amount: source.power,
                                }],
                            }
                        })
                        .collect();
                    self.act(actor, Action::AssignCombatDamage { assignments });
                }
                None => self.pass(),
                _ => panic!("unexpected turn prompt"),
            }
        }
        panic!("turn not reached");
    }
}
pub fn cases(defs: &Definitions) -> Vec<Case> {
    let mut result = vec![];
    let name = "dauthiReadyOffTurn";
    let mut s = Script::new(defs, name, name, vec![(DAUTHI, B, Zone::Battlefield)]);
    s.pass();
    assert!(s.game.sacrifice_activation_prompt(B, ObjectId(1)).is_ok());
    s.act(B, s.activation());
    s.drain();
    s.expect([20; 2]);
    result.push(s.case);

    let name = "dauthiReadyNew";
    let mut s = Script::new(
        defs,
        name,
        name,
        vec![
            (DAUTHI, A, Zone::Hand),
            ("Swamp", A, Zone::Battlefield),
            ("Swamp", A, Zone::Battlefield),
            ("Island", A, Zone::Library),
            ("Forest", B, Zone::Library),
        ],
    );
    s.tap(A, "Swamp", Mana::Black);
    s.tap(A, "Swamp", Mana::Black);
    s.act(
        A,
        Action::CastCreature {
            spell: ObjectId(1),
            payment: [0, 0, 2, 0, 0, 0],
        },
    );
    s.drain();
    s.reject_activation(A);
    s.expect([20; 2]);
    s.until(2, Step::Upkeep, false);
    s.pass();
    s.reject_activation(A);
    s.until(3, Step::Upkeep, false);
    assert!(
        s.game
            .sacrifice_activation_prompt(A, s.object(DAUTHI, Zone::Battlefield).id)
            .is_ok()
    );
    s.act(A, s.activation());
    s.drain();
    s.expect([20; 2]);
    result.push(s.case);

    let name = "dauthiReadyTapped";
    let mut s = Script::new(defs, name, name, vec![(DAUTHI, A, Zone::Battlefield)]);
    s.until(1, Step::PostcombatMain, true);
    assert!(s.object(DAUTHI, Zone::Battlefield).tapped);
    s.reject_activation(A);
    s.expect([20, 17]);
    result.push(s.case);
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
                    file: "crates/mtg-runner/tests/common/dauthi_readiness.rs".into(),
                    method: method.into(),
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
