//! A real control exchange separates death-trigger controller from card owner.
use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{Case, Decision, Expected, Flow, Source};

const SUPPLIER: &str = "Stitcher's Supplier";

struct Script<'a> {
    game: Game<'a>,
    case: Case,
}
impl Script<'_> {
    fn act(&mut self, actor: Player, action: Action) {
        self.game.act(actor, &action).unwrap();
        self.case.decisions.push(Decision { actor, action });
    }
    fn pass(&mut self) {
        self.act(self.game.decision_actor().unwrap(), Action::Pass);
    }
    fn resolve(&mut self) {
        self.pass();
        self.pass();
        while let Some(actor) = self.game.decision_actor() {
            let Some(prompt) = self.game.replacement_prompt(actor).unwrap() else {
                break;
            };
            assert_eq!(prompt.effects.len(), 2);
            assert_eq!(
                actor,
                if matches!(
                    prompt.event,
                    mtg_core::game::ReplacementEvent::Zone {
                        from: Zone::Battlefield,
                        ..
                    }
                ) {
                    A
                } else {
                    B
                }
            );
            let effect = prompt
                .effects
                .iter()
                .find(|e| e.source_card == "Rest in Peace")
                .unwrap()
                .id;
            let before = self.game.snapshot().clone();
            assert!(
                self.game
                    .act(
                        if actor == A { B } else { A },
                        &Action::ChooseReplacement { effect }
                    )
                    .is_err()
            );
            assert_eq!(self.game.snapshot(), &before);
            self.act(actor, Action::ChooseReplacement { effect });
        }
    }
    fn id(&self, owner: Player, card: &str, zone: Zone) -> ObjectId {
        let view = self.game.observe(owner);
        view.state
            .public_objects
            .iter()
            .chain(&view.state.own_hand)
            .find(|o| o.owner == owner && o.card == card && o.zone == zone)
            .unwrap()
            .id
    }
}

pub fn cases(defs: &Definitions) -> Vec<Case> {
    let mut cases = vec![];
    for (name, replacement, death_replaced, mill_exiled) in [(
        "supplierNewControllerOverlap",
        Some(("Rest in Peace", A)),
        true,
        true,
    )] {
        let mut objects = vec![
            (SUPPLIER, B, Zone::Battlefield),
            ("Gilded Drake", A, Zone::Hand),
            ("Island", A, Zone::Battlefield),
            ("Island", A, Zone::Battlefield),
            ("Mountain", B, Zone::Battlefield),
            ("Lightning Bolt", B, Zone::Hand),
        ];
        objects.extend([("Forest", A, Zone::Library); 4]);
        objects.extend([("Plains", B, Zone::Library); 4]);
        if let Some((card, owner)) = replacement {
            objects.push((card, owner, Zone::Battlefield));
        }
        objects.push(("Leyline of the Void", A, Zone::Battlefield));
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
                    revision: "supplier-control-overlap-v1".into(),
                    file: "crates/mtg-runner/tests/common/supplier_control_overlap.rs".into(),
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
        let supplier = s.id(B, SUPPLIER, Zone::Battlefield);
        let islands: Vec<_> = s
            .game
            .observe(A)
            .state
            .public_objects
            .iter()
            .filter(|o| o.card == "Island")
            .map(|o| o.id)
            .collect();
        for source in islands {
            s.act(
                A,
                Action::TapLand {
                    source,
                    mana: Mana::Blue,
                },
            );
        }
        s.act(
            A,
            Action::CastCreature {
                spell: s.id(A, "Gilded Drake", Zone::Hand),
                payment: [0, 2, 0, 0, 0, 0],
            },
        );
        s.resolve();
        let prompt = s.game.trigger_target_prompt(A).unwrap().unwrap();
        assert_eq!(prompt.targets, vec![Target::Object(supplier)]);
        s.act(
            A,
            Action::ChooseTriggerTarget {
                ability: prompt.ability.object,
                target: Some(Target::Object(supplier)),
            },
        );
        s.resolve();
        let exchanged = s.game.observe(A);
        let permanent = exchanged
            .state
            .public_objects
            .iter()
            .find(|o| o.id == supplier)
            .unwrap();
        assert_eq!((permanent.owner, permanent.controller), (B, A));
        assert_eq!(exchanged.state.library_sizes, [4, 4]);
        assert!(exchanged.stack.is_empty());

        s.pass();
        s.act(
            B,
            Action::TapLand {
                source: s.id(B, "Mountain", Zone::Battlefield),
                mana: Mana::Red,
            },
        );
        s.act(
            B,
            Action::Cast {
                spell: s.id(B, "Lightning Bolt", Zone::Hand),
                target: Target::Object(supplier),
                payment: [0, 0, 0, 1, 0, 0],
            },
        );
        s.resolve();
        let after_death = s.game.observe(A);
        let card = after_death
            .state
            .public_objects
            .iter()
            .find(|o| o.card == SUPPLIER)
            .unwrap();
        assert_ne!(card.id, supplier);
        assert_eq!(card.owner, B);
        assert_eq!(
            card.zone,
            if death_replaced {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(after_death.state.library_sizes, [4, 4]);
        assert_eq!(after_death.stack.len(), usize::from(!death_replaced));
        if !death_replaced {
            let ability = &after_death.stack[0];
            assert_eq!(ability.controller, A);
            assert!(
                matches!(&ability.kind, SpellKind::TriggeredAbility { source, source_card, instructions }
                if *source == supplier && source_card == SUPPLIER && instructions == &[Instruction::Mill { count: 3 }])
            );
            s.resolve();
        }
        let result = s.game.observe(A);
        assert_eq!(
            result.state.library_sizes,
            [if death_replaced { 4 } else { 1 }, 4]
        );
        let milled: Vec<_> = result
            .state
            .public_objects
            .iter()
            .filter(|o| o.card == "Forest")
            .collect();
        assert_eq!(milled.len(), if death_replaced { 0 } else { 3 });
        assert!(milled.iter().all(|o| o.owner == A
            && o.zone
                == if mill_exiled {
                    Zone::Exile
                } else {
                    Zone::Graveyard
                }));
        assert!(
            !result
                .state
                .public_objects
                .iter()
                .any(|o| o.card == "Plains")
        );
        assert_eq!(result.progress, Progress::Active);
        assert!(result.stack.is_empty());
        s.case.assertions.push(Expected {
            checkpoint: s.case.decisions.len(),
            life: [20; 2],
            stack_size: 0,
            progress: Progress::Active,
            step: None,
            creatures: None,
            hand_sizes: Some([0, 0]),
            library_sizes: Some([if death_replaced { 4 } else { 1 }, 4]),
        });
        cases.push(s.case);
    }
    cases
}
