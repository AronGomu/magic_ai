//! Whole-turn boundary cases and a real non-Orc Army produced by Lazotep Reaver.
use Player::{One as A, Two as B};
use mtg_core::{CounterKind, ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision, Flow, Source};
const BOW: &str = "Orcish Bowmasters";
struct Script<'a> {
    game: Game<'a>,
    case: Case,
}
impl<'a> Script<'a> {
    fn new(defs: &'a Definitions, name: &str, objects: Vec<SetupObject>) -> Self {
        let setup = Setup {
            active: A,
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
                    revision: "bowmasters-boundaries-v1".into(),
                    file: "crates/mtg-runner/tests/common/bowmasters_boundaries.rs".into(),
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
    fn advance(&mut self, number: u32, step: Step) {
        for _ in 0..150 {
            let turn = self.game.observe(A).turn.unwrap();
            if turn.number == number && turn.step == step {
                return;
            }
            assert!(turn.number <= number);
            let actor = self.game.decision_actor().unwrap();
            assert!(self.game.observe(A).stack.is_empty());
            if let Some(TurnPrompt::Attackers(_)) = self.game.turn_prompt(actor).unwrap() {
                self.act(actor, Action::DeclareAttackers { attackers: vec![] });
            } else {
                self.pass();
            }
        }
        panic!("turn boundary not reached");
    }
    fn mana(&mut self, actor: Player, card: &str, mana: Mana, count: usize) {
        let ids: Vec<_> = self
            .game
            .observe(actor)
            .state
            .public_objects
            .into_iter()
            .filter(|o| {
                o.zone == Zone::Battlefield && o.controller == actor && o.card == card && !o.tapped
            })
            .take(count)
            .map(|o| o.id)
            .collect();
        assert_eq!(ids.len(), count);
        for source in ids {
            self.act(actor, Action::TapLand { source, mana });
        }
    }
    fn hand(&self, actor: Player, card: &str) -> ObjectId {
        self.game
            .observe(actor)
            .state
            .own_hand
            .iter()
            .find(|o| o.card == card)
            .unwrap()
            .id
    }
    fn creature(&mut self, actor: Player, card: &str) {
        self.mana(actor, "Swamp", Mana::Black, 2);
        self.act(
            actor,
            Action::CastCreature {
                spell: self.hand(actor, card),
                payment: [0, 0, 2, 0, 0, 0],
            },
        );
        self.drain();
    }
    fn brainstorm(&mut self) {
        if self.game.decision_actor().unwrap() != B {
            self.pass();
        }
        self.mana(B, "Island", Mana::Blue, 1);
        self.act(
            B,
            Action::CastSpell {
                spell: self.hand(B, "Brainstorm"),
                payment: [0, 1, 0, 0, 0, 0],
            },
        );
        self.drain();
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
            } else if let Some(p) = self.game.trigger_target_prompt(actor).unwrap() {
                self.act(
                    actor,
                    Action::ChooseTriggerTarget {
                        ability: p.ability.object,
                        target: Some(Target::Player(B)),
                    },
                );
            } else if let Some(ResolutionPrompt::HandToTop {
                candidates, count, ..
            }) = self.game.resolution_prompt(actor).unwrap()
            {
                self.act(
                    actor,
                    Action::Resolve {
                        choice: ResolutionChoice::Order {
                            cards: candidates.into_iter().take(count).collect(),
                        },
                    },
                );
            } else if self.game.observe(actor).stack.is_empty() {
                return;
            } else {
                self.pass();
            }
        }
        panic!("unsettled stack");
    }
    fn assert_state(&mut self, life: [i32; 2], army: Option<(&str, u16)>, draws: [u32; 2]) {
        let view = self.game.observe(A);
        assert_eq!(view.state.life, life);
        assert!(view.stack.is_empty());
        assert_eq!(view.turn.as_ref().unwrap().draws_this_draw_step, draws);
        let tokens: Vec<_> = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield && o.token)
            .collect();
        if let Some((name, count)) = army {
            assert_eq!(tokens.len(), 1);
            let token = tokens[0];
            assert_eq!(token.card, name);
            assert_eq!(token.counters[&CounterKind::PlusOnePlusOne], count);
            let creature = view
                .creatures
                .iter()
                .find(|c| c.object == token.id)
                .unwrap();
            assert_eq!(
                (creature.power, creature.toughness, creature.damage),
                (i32::from(count), i32::from(count), 0)
            );
        } else {
            assert!(tokens.is_empty());
        }
        self.case.assertions.push(rules::Expected {
            checkpoint: self.case.decisions.len(),
            life,
            stack_size: 0,
            progress: Progress::Active,
            step: Some(view.turn.unwrap().step),
            creatures: Some(view.creatures),
            hand_sizes: Some(view.state.hand_sizes),
            library_sizes: Some(view.state.library_sizes),
        });
    }
}
fn add(objects: &mut Vec<SetupObject>, card: &str, owner: Player, zone: Zone, count: usize) {
    objects.extend((0..count).map(|_| SetupObject {
        card: card.into(),
        owner,
        zone,
    }));
}
fn setup(watcher: Player, in_hand: bool, brainstorm: bool) -> Vec<SetupObject> {
    let mut objects = vec![];
    add(
        &mut objects,
        BOW,
        watcher,
        if in_hand {
            Zone::Hand
        } else {
            Zone::Battlefield
        },
        1,
    );
    if in_hand {
        add(&mut objects, "Swamp", A, Zone::Battlefield, 2);
    }
    add(&mut objects, "Island", B, Zone::Battlefield, 1);
    if brainstorm {
        add(&mut objects, "Brainstorm", B, Zone::Hand, 1);
    }
    add(&mut objects, "Island", B, Zone::Library, 6);
    add(&mut objects, "Forest", A, Zone::Library, 2);
    objects
}
pub fn cases(defs: &Definitions) -> Vec<Case> {
    let mut result = vec![];
    let mut s = Script::new(defs, "bowFirstDrawExempt", setup(A, false, false));
    s.advance(2, Step::Draw);
    s.assert_state([20, 20], None, [0, 1]);
    s.advance(2, Step::PrecombatMain);
    s.assert_state([20, 20], None, [0, 0]);
    result.push(s.case);

    let mut s = Script::new(defs, "bowUpkeepThenFirstDraw", setup(A, false, true));
    s.advance(2, Step::Upkeep);
    s.brainstorm();
    s.assert_state([20, 17], Some(("Orc Army Token", 3)), [0, 0]);
    s.advance(2, Step::Draw);
    s.assert_state([20, 17], Some(("Orc Army Token", 3)), [0, 1]);
    s.advance(2, Step::PrecombatMain);
    s.assert_state([20, 17], Some(("Orc Army Token", 3)), [0, 0]);
    result.push(s.case);

    let mut s = Script::new(defs, "bowEntryAfterFirstDraw", setup(A, true, true));
    s.advance(2, Step::Draw);
    s.assert_state([20, 20], None, [0, 1]);
    s.pass();
    s.creature(A, BOW);
    s.assert_state([20, 19], Some(("Orc Army Token", 1)), [0, 1]);
    s.brainstorm();
    s.assert_state([20, 16], Some(("Orc Army Token", 4)), [0, 4]);
    s.advance(2, Step::PrecombatMain);
    s.assert_state([20, 16], Some(("Orc Army Token", 4)), [0, 0]);
    result.push(s.case);

    let mut s = Script::new(defs, "bowOwnDrawStep", setup(B, false, true));
    s.advance(2, Step::Draw);
    s.assert_state([20, 20], None, [0, 1]);
    s.brainstorm();
    s.assert_state([20, 20], None, [0, 4]);
    s.advance(2, Step::PrecombatMain);
    s.assert_state([20, 20], None, [0, 0]);
    result.push(s.case);

    let mut s = Script::new(defs, "bowForeignDrawStep", setup(A, false, true));
    s.advance(3, Step::Draw);
    s.assert_state([20, 20], None, [1, 0]);
    s.brainstorm();
    s.assert_state([20, 17], Some(("Orc Army Token", 3)), [1, 3]);
    s.advance(3, Step::PrecombatMain);
    s.assert_state([20, 17], Some(("Orc Army Token", 3)), [0, 0]);
    result.push(s.case);

    let mut objects = vec![];
    add(&mut objects, "Swamp", A, Zone::Battlefield, 4);
    add(&mut objects, "Lazotep Reaver", A, Zone::Hand, 1);
    add(&mut objects, BOW, A, Zone::Hand, 1);
    let mut s = Script::new(defs, "bowRetainsZombieArmy", objects);
    s.creature(A, "Lazotep Reaver");
    s.assert_state([20, 20], Some(("Zombie Army Token", 1)), [0, 0]);
    s.creature(A, BOW);
    s.assert_state([20, 19], Some(("Zombie Army Token", 2)), [0, 0]);
    for actor in [A, B] {
        let view = s.game.observe(actor);
        let army = view.state.public_objects.iter().find(|o| o.token).unwrap();
        assert_eq!(army.added_subtypes, ["Orc".into()].into());
        assert_eq!(
            defs.creature_subtypes(&army.card),
            ["Army".into(), "Zombie".into()].into()
        );
    }
    result.push(s.case);
    result
}
