//! Project-authored Dauthi replacement and simultaneous-death scenarios.
use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{Case, Decision, Expected, Flow, Source};
const DAUTHI: &str = "Dauthi Voidwalker";
struct Script<'a> {
    game: Game<'a>,
    case: Case,
}
pub fn cases(defs: &Definitions) -> Vec<Case> {
    let mut result = vec![];
    for (name, other, choose_dauthi) in [
        ("dauthiReplaceRipDauthi", "Rest in Peace", true),
        ("dauthiReplaceRipOther", "Rest in Peace", false),
        ("dauthiReplaceLeylineDauthi", "Leyline of the Void", true),
        ("dauthiReplaceLeylineOther", "Leyline of the Void", false),
    ] {
        let mut s = Script::new(
            defs,
            name,
            name,
            vec![
                (DAUTHI, A, Zone::Battlefield),
                (other, A, Zone::Battlefield),
                ("Balduvian Bears", B, Zone::Battlefield),
                ("Lightning Bolt", A, Zone::Hand),
                ("Mountain", A, Zone::Battlefield),
            ],
        );
        s.tap(A, "Mountain", Mana::Red);
        s.act(
            A,
            Action::Cast {
                spell: ObjectId(4),
                target: Target::Object(ObjectId(3)),
                payment: [0, 0, 0, 1, 0, 0],
            },
        );
        s.pass();
        s.pass();
        let prompt = s.game.replacement_prompt(B).unwrap().unwrap();
        assert!(
            matches!(prompt.event, mtg_core::game::ReplacementEvent::Zone { object, .. } if object == ObjectId(3))
        );
        assert_eq!(prompt.actor, B);
        assert_eq!(prompt.effects.len(), 2);
        let wanted = if choose_dauthi {
            ObjectId(1)
        } else {
            ObjectId(2)
        };
        let effect = prompt
            .effects
            .iter()
            .find(|e| e.id.source == wanted)
            .unwrap()
            .id;
        s.act(B, Action::ChooseReplacement { effect });
        let bear = s.object("Balduvian Bears", Zone::Exile);
        assert_eq!(
            bear.counters.get(&mtg_core::CounterKind::Void).copied(),
            if choose_dauthi { Some(1) } else { None }
        );
        assert!(s.game.observe(A).exile_play_permissions.is_empty());
        s.expect([20; 2]);
        result.push(s.case);
    }
    let name = "dauthiReplaceSourceExiled";
    let mut s = Script::new(
        defs,
        name,
        name,
        vec![
            (DAUTHI, A, Zone::Battlefield),
            ("Balduvian Bears", B, Zone::Battlefield),
            ("Lightning Bolt", A, Zone::Hand),
            ("Mountain", A, Zone::Battlefield),
            (DAUTHI, B, Zone::Battlefield),
        ],
    );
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
    s.choose("Balduvian Bears");
    let source = s.object(DAUTHI, Zone::Exile);
    assert_eq!(source.owner, A);
    assert_eq!(source.counters.get(&mtg_core::CounterKind::Void), Some(&1));
    let chosen = s.object("Balduvian Bears", Zone::Exile).id;
    s.act(
        A,
        Action::CastCreature {
            spell: chosen,
            payment: [0; 6],
        },
    );
    s.drain();
    s.expect([20; 2]);
    result.push(s.case);

    let name = "dauthiReplaceCombat";
    let mut s = Script::new(
        defs,
        name,
        name,
        vec![
            (DAUTHI, A, Zone::Battlefield),
            (DAUTHI, B, Zone::Battlefield),
        ],
    );
    for _ in 0..40 {
        if s.game.observe(A).turn.as_ref().unwrap().step == Step::PostcombatMain {
            break;
        }
        let actor = s.game.decision_actor().unwrap();
        match s.game.turn_prompt(actor).unwrap() {
            Some(TurnPrompt::Attackers(p)) => {
                assert_eq!(p.candidates, vec![ObjectId(1)]);
                s.act(
                    actor,
                    Action::DeclareAttackers {
                        attackers: p.candidates,
                    },
                );
            }
            Some(TurnPrompt::Blockers(p)) => {
                assert_eq!(
                    p.legal_pairs,
                    vec![Block {
                        blocker: ObjectId(2),
                        attacker: ObjectId(1)
                    }]
                );
                s.act(
                    actor,
                    Action::DeclareBlockers {
                        blocks: p.legal_pairs,
                    },
                );
            }
            Some(TurnPrompt::CombatDamage(p)) => {
                let assignments = p
                    .sources
                    .into_iter()
                    .map(|source| {
                        assert_eq!(source.recipients.len(), 1);
                        assert_eq!(source.power, 3);
                        DamageAssignment {
                            source: source.source,
                            damage: vec![DamagePortion {
                                recipient: source.recipients[0],
                                amount: source.power,
                            }],
                        }
                    })
                    .collect();
                s.act(actor, Action::AssignCombatDamage { assignments });
            }
            None => s.pass(),
            _ => panic!("unexpected prompt"),
        }
    }
    assert_eq!(
        s.game.observe(A).turn.as_ref().unwrap().step,
        Step::PostcombatMain
    );
    let exiled: Vec<_> = s
        .game
        .observe(A)
        .state
        .public_objects
        .into_iter()
        .filter(|o| o.zone == Zone::Exile)
        .collect();
    assert_eq!(exiled.len(), 2);
    for card in exiled {
        assert_eq!(card.card, DAUTHI);
        assert_eq!(card.counters.get(&mtg_core::CounterKind::Void), Some(&1));
    }
    s.expect([20; 2]);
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
                    file: "crates/mtg-runner/tests/common/dauthi_replacement.rs".into(),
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
