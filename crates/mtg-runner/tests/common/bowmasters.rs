//! Local scripted card scenarios. These are not native comparison receipts.
use Player::{One as A, Two as B};
use mtg_core::{CounterKind, ObjectId as Id, Player, PublicObject, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision, Flow, Source};
const BOW: &str = "Orcish Bowmasters";
const ARMY: &str = "Orc Army Token";

struct Script<'a> {
    game: Game<'a>,
    case: Case,
}
impl<'a> Script<'a> {
    fn new(defs: &'a Definitions, name: &str, active: Player, objects: Vec<SetupObject>) -> Self {
        let setup = Setup {
            active,
            life: [20; 2],
            objects,
        };
        Self {
            game: Game::with_turns(defs, &setup).unwrap(),
            case: Case {
                schema: 5,
                flow: Flow::Turns,
                name: name.into(),
                source: Source {
                    engine: "project".into(),
                    revision: "bowmasters-local-v1".into(),
                    file: "crates/mtg-runner/tests/common/bowmasters.rs".into(),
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
    fn objects(&self, actor: Player, card: &str, zone: Zone) -> Vec<PublicObject> {
        let view = self.game.observe(actor);
        view.state
            .public_objects
            .into_iter()
            .chain(view.state.own_hand)
            .filter(|o| o.controller == actor && o.card == card && o.zone == zone)
            .collect()
    }
    fn id(&self, actor: Player, card: &str, zone: Zone) -> Id {
        self.objects(actor, card, zone)[0].id
    }
    fn mana(&mut self, actor: Player, name: &str, mana: Mana, count: usize) {
        let sources: Vec<_> = self
            .objects(actor, name, Zone::Battlefield)
            .into_iter()
            .filter(|o| !o.tapped)
            .take(count)
            .map(|o| o.id)
            .collect();
        assert_eq!(sources.len(), count);
        for source in sources {
            self.act(actor, Action::TapLand { source, mana });
        }
    }
    fn cast(&mut self, actor: Player, card: &str, payment: [u16; 6]) {
        let spell = self.id(actor, card, Zone::Hand);
        let action = if card == BOW || card == "Gilded Drake" {
            Action::CastCreature { spell, payment }
        } else {
            Action::CastSpell { spell, payment }
        };
        self.act(actor, action);
    }
    fn bow(&mut self, actor: Player) {
        self.mana(actor, "Swamp", Mana::Black, 2);
        self.cast(actor, BOW, [0, 0, 2, 0, 0, 0]);
        self.pass();
        self.pass();
    }
    fn target(&mut self, actor: Player, target: Target) {
        let prompt = self.game.trigger_target_prompt(actor).unwrap().unwrap();
        assert!(prompt.targets.contains(&target));
        self.act(
            actor,
            Action::ChooseTriggerTarget {
                ability: prompt.ability.object,
                target: Some(target),
            },
        );
    }
    fn bolt(&mut self, target: Id) {
        self.mana(A, "Mountain", Mana::Red, 1);
        self.act(
            A,
            Action::Cast {
                spell: self.id(A, "Lightning Bolt", Zone::Hand),
                target: Target::Object(target),
                payment: [0, 0, 0, 1, 0, 0],
            },
        );
        self.pass();
        self.pass();
    }
    fn brainstorm(&mut self, actor: Player) {
        self.mana(actor, "Island", Mana::Blue, 1);
        self.cast(actor, "Brainstorm", [0, 1, 0, 0, 0, 0]);
    }
    fn return_cards(&mut self, actor: Player) {
        let ResolutionPrompt::HandToTop {
            candidates, count, ..
        } = self.game.resolution_prompt(actor).unwrap().unwrap()
        else {
            panic!("expected Brainstorm choice")
        };
        self.act(
            actor,
            Action::Resolve {
                choice: ResolutionChoice::Order {
                    cards: candidates.into_iter().take(count).collect(),
                },
            },
        );
    }
    fn drain(&mut self) {
        for _ in 0..100 {
            let actor = self.game.decision_actor().unwrap();
            if let Some(p) = self.game.trigger_prompt(actor).unwrap() {
                self.act(
                    actor,
                    Action::OrderTriggers {
                        abilities: p.abilities.into_iter().map(|s| s.object).collect(),
                    },
                );
            } else if self.game.trigger_target_prompt(actor).unwrap().is_some() {
                self.target(actor, Target::Player(actor.opponent()));
            } else if let Some(ResolutionPrompt::Amass { armies, .. }) =
                self.game.resolution_prompt(actor).unwrap()
            {
                self.act(
                    actor,
                    Action::Resolve {
                        choice: ResolutionChoice::Amass {
                            army: *armies.last().unwrap(),
                        },
                    },
                );
            } else if self.game.observe(actor).stack.is_empty() {
                return;
            } else {
                self.pass();
            }
        }
        panic!("unsettled scripted stack")
    }
    fn finish(mut self, life: [i32; 2], armies: &[(Player, u16, u32)]) -> Case {
        let view = self.game.observe(A);
        assert_eq!(view.state.life, life, "{} life", self.case.name);
        assert!(view.stack.is_empty());
        let actual: Vec<_> = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.card == ARMY && o.zone == Zone::Battlefield)
            .map(|o| {
                let count = o.counters[&CounterKind::PlusOnePlusOne];
                let stats = view.creatures.iter().find(|c| c.object == o.id).unwrap();
                assert_eq!(
                    (stats.power, stats.toughness),
                    (i32::from(count), i32::from(count))
                );
                assert!(o.token);
                (o.controller, count, stats.damage)
            })
            .collect();
        assert_eq!(actual, armies, "{} Armies", self.case.name);
        self.case.assertions.push(rules::Expected {
            checkpoint: self.case.decisions.len(),
            life,
            stack_size: 0,
            progress: Progress::Active,
            step: Some(Step::PrecombatMain),
            creatures: Some(view.creatures),
            hand_sizes: Some(view.state.hand_sizes),
            library_sizes: Some(view.state.library_sizes),
        });
        self.case
    }
}
fn add(objects: &mut Vec<SetupObject>, card: &str, owner: Player, zone: Zone, count: usize) {
    objects.extend((0..count).map(|_| SetupObject {
        card: card.into(),
        owner,
        zone,
    }));
}
fn bow_setup(count: usize) -> Vec<SetupObject> {
    let mut objects = vec![];
    add(&mut objects, BOW, A, Zone::Hand, count);
    add(&mut objects, "Swamp", A, Zone::Battlefield, count * 2);
    objects
}
fn draw_setup(watcher: Player, orb: bool) -> Vec<SetupObject> {
    let mut objects = vec![];
    add(&mut objects, BOW, watcher, Zone::Battlefield, 1);
    add(&mut objects, "Island", B, Zone::Battlefield, 1);
    add(&mut objects, "Brainstorm", B, Zone::Hand, 1);
    add(&mut objects, "Island", B, Zone::Library, 4);
    if orb {
        add(&mut objects, "Torpor Orb", A, Zone::Battlefield, 1);
    }
    objects
}
pub fn cases(defs: &Definitions) -> Vec<Case> {
    let mut cases = vec![];
    let mut s = Script::new(defs, "bowEntry", A, bow_setup(1));
    s.bow(A);
    s.target(A, Target::Player(B));
    s.drain();
    cases.push(s.finish([20, 19], &[(A, 1, 0)]));

    let mut s = Script::new(defs, "bowDamagedArmy", A, bow_setup(2));
    s.bow(A);
    s.target(A, Target::Player(B));
    s.drain();
    let army = s.id(A, ARMY, Zone::Battlefield);
    s.bow(A);
    s.target(A, Target::Object(army));
    s.drain();
    cases.push(s.finish([20, 19], &[(A, 2, 1)]));

    for (name, watcher, orb, before, after) in [
        ("bowThreeDraws", A, false, false, false),
        ("bowOrbDraws", A, true, false, false),
        ("bowOwnDraws", B, false, false, false),
        ("bowSourceGoneBeforeDraw", A, false, true, false),
        ("bowSourceGoneAfterDraw", A, false, false, true),
    ] {
        let mut objects = draw_setup(watcher, orb);
        if before || after {
            add(&mut objects, "Mountain", A, Zone::Battlefield, 1);
            add(&mut objects, "Lightning Bolt", A, Zone::Hand, 1);
        }
        let mut s = Script::new(defs, name, B, objects);
        let source = s.id(watcher, BOW, Zone::Battlefield);
        s.brainstorm(B);
        if before {
            s.pass();
            s.bolt(source);
        }
        s.pass();
        s.pass();
        // The three draw triggers wait behind Brainstorm's mandatory private choice.
        assert!(s.game.trigger_prompt(A).unwrap().is_none());
        s.return_cards(B);
        if after {
            let p = s.game.trigger_prompt(A).unwrap().unwrap();
            s.act(
                A,
                Action::OrderTriggers {
                    abilities: p.abilities.into_iter().map(|x| x.object).collect(),
                },
            );
            for _ in 0..3 {
                s.target(A, Target::Player(B));
            }
            s.pass();
            s.bolt(source);
        }
        s.drain();
        if watcher == A && !before {
            cases.push(s.finish([20, 17], &[(A, 3, 0)]));
        } else {
            cases.push(s.finish([20, 20], &[]));
        }
    }

    let mut objects = bow_setup(1);
    add(&mut objects, "Torpor Orb", A, Zone::Battlefield, 1);
    let mut s = Script::new(defs, "bowOrbEntry", A, objects);
    s.bow(A);
    assert!(s.game.trigger_target_prompt(A).unwrap().is_none());
    cases.push(s.finish([20, 20], &[]));

    let mut objects = bow_setup(1);
    add(&mut objects, "Mountain", A, Zone::Battlefield, 1);
    add(&mut objects, "Lightning Bolt", A, Zone::Hand, 1);
    add(
        &mut objects,
        "Isamaru, Hound of Konda",
        B,
        Zone::Battlefield,
        1,
    );
    let mut s = Script::new(defs, "bowTargetGone", A, objects);
    let target = s.id(B, "Isamaru, Hound of Konda", Zone::Battlefield);
    s.bow(A);
    s.target(A, Target::Object(target));
    s.bolt(target);
    s.drain();
    cases.push(s.finish([20, 20], &[]));

    // Create two real Armies with Bowmasters, then exchange the opponent's Army
    // with Gilded Drake. No setup counters, fake card, or snapshot mutation.
    let mut objects = bow_setup(2);
    add(&mut objects, "Island", A, Zone::Battlefield, 2);
    add(&mut objects, "Gilded Drake", A, Zone::Hand, 1);
    add(&mut objects, "Swamp", B, Zone::Battlefield, 2);
    add(&mut objects, BOW, B, Zone::Hand, 1);
    let mut s = Script::new(defs, "bowMultipleArmies", A, objects);
    s.bow(A);
    s.target(A, Target::Player(B));
    s.drain();
    s.pass();
    s.bow(B);
    s.target(B, Target::Player(A));
    s.drain();
    let opponent_army = s.id(B, ARMY, Zone::Battlefield);
    s.mana(A, "Island", Mana::Blue, 2);
    s.cast(A, "Gilded Drake", [0, 2, 0, 0, 0, 0]);
    s.pass();
    s.pass();
    s.target(A, Target::Object(opponent_army));
    s.drain();
    assert_eq!(s.objects(A, ARMY, Zone::Battlefield).len(), 2);
    s.bow(A);
    s.target(A, Target::Player(B));
    s.drain();
    cases.push(s.finish([19, 18], &[(A, 1, 0), (A, 2, 0)]));
    cases
}
