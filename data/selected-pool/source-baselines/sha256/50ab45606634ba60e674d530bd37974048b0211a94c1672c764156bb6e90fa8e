//! Ordinary decisions translating all three pinned XMage Dauthi tests.
use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{Case, Decision, Expected, Flow, Source};
const DAUTHI: &str = "Dauthi Voidwalker";
struct Script<'a> {
    game: Game<'a>,
    case: Case,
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
        Self {game:Game::with_turns(defs,&setup).unwrap(), case:Case {schema:5, flow:Flow::Turns, name:name.into(), source:Source {
            engine:"xmage".into(), revision:"688ee53a9a2dc4646bf0588cd900f2ab91ca45e8".into(),
            file:"Mage.Tests/src/test/java/org/mage/test/cards/single/mh2/DauthiVoidwalkerTest.java".into(), method:method.into(), license:"MIT".into()
        }, setup:Some(setup), opening:None, random_outcomes:vec![], decisions:vec![], assertions:vec![]}}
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
pub fn cases(defs: &Definitions) -> Vec<Case> {
    let mut result = vec![];
    for (name, method, zone) in [
        (
            "dauthiBattlefield",
            "test_FromBattlefield",
            Zone::Battlefield,
        ),
        (
            "dauthiWrongZone",
            "test_MakeSureNoTriggerInWrongZones",
            Zone::Hand,
        ),
    ] {
        let mut s = Script::new(
            defs,
            name,
            method,
            vec![
                (DAUTHI, A, zone),
                ("Balduvian Bears", B, Zone::Battlefield),
                ("Lightning Bolt", A, Zone::Hand),
                ("Mountain", A, Zone::Battlefield),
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
        if zone == Zone::Battlefield {
            s.choose("Balduvian Bears");
            let card = s.object("Balduvian Bears", Zone::Exile).id;
            assert_eq!(
                s.game.creature_cast_prompt(A, card).unwrap().cost,
                ManaCost::default()
            );
            s.act(
                A,
                Action::CastCreature {
                    spell: card,
                    payment: [0; 6],
                },
            );
            let stack = s.object("Balduvian Bears", Zone::Stack);
            assert_eq!((stack.owner, stack.controller), (B, A));
            assert!(stack.counters.is_empty());
            s.drain();
            let bear = s.object("Balduvian Bears", Zone::Battlefield);
            assert_eq!((bear.owner, bear.controller), (B, A));
            assert!(s.game.observe(A).exile_play_permissions.is_empty());
            s.expect([20; 2]);
        } else {
            assert!(
                s.object("Balduvian Bears", Zone::Graveyard)
                    .counters
                    .is_empty()
            );
        }
        result.push(s.case);
    }
    let mut s = Script::new(
        defs,
        "dauthiStack",
        "test_FromStack",
        vec![
            (DAUTHI, A, Zone::Battlefield),
            ("Lightning Bolt", B, Zone::Hand),
            ("Mountain", B, Zone::Battlefield),
            ("Cancel", A, Zone::Hand),
            ("Island", A, Zone::Battlefield),
            ("Island", A, Zone::Battlefield),
            ("Island", A, Zone::Battlefield),
        ],
    );
    s.pass();
    s.tap(B, "Mountain", Mana::Red);
    s.act(
        B,
        Action::Cast {
            spell: ObjectId(2),
            target: Target::Player(A),
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    s.pass();
    for _ in 0..3 {
        s.tap(A, "Island", Mana::Blue);
    }
    let bolt = s.object("Lightning Bolt", Zone::Stack).id;
    s.act(
        A,
        Action::Cast {
            spell: ObjectId(4),
            target: Target::Object(bolt),
            payment: [0, 3, 0, 0, 0, 0],
        },
    );
    s.drain();
    s.expect([20; 2]);
    for _ in 0..40 {
        if s.game.observe(A).turn.unwrap().step == Step::PostcombatMain {
            break;
        }
        let actor = s.game.decision_actor().unwrap();
        if let Some(TurnPrompt::Attackers(_)) = s.game.turn_prompt(actor).unwrap() {
            s.act(actor, Action::DeclareAttackers { attackers: vec![] });
        } else {
            s.pass();
        }
    }
    assert_eq!(s.game.observe(A).turn.unwrap().step, Step::PostcombatMain);
    s.choose("Lightning Bolt");
    let bolt = s.object("Lightning Bolt", Zone::Exile).id;
    s.act(
        A,
        Action::Cast {
            spell: bolt,
            target: Target::Player(B),
            payment: [0; 6],
        },
    );
    let object = s.object("Lightning Bolt", Zone::Stack);
    assert_eq!((object.owner, object.controller), (B, A));
    s.drain();
    s.expect([20, 17]);
    assert!(
        s.object("Lightning Bolt", Zone::Graveyard)
            .counters
            .is_empty()
    );
    result.push(s.case);
    result
}
