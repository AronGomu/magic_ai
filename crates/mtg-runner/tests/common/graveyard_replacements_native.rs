//! Frozen shared replacement scenarios; all zone changes use normal game actions.
use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision, Flow, Source};
const RIP: &str = "Rest in Peace";
const LEYLINE: &str = "Leyline of the Void";
const DOG: &str = "Isamaru, Hound of Konda";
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
                    revision: "replacement-native-v1".into(),
                    file: "crates/mtg-runner/tests/common/graveyard_replacements_native.rs".into(),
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
    fn mana(&mut self, actor: Player, card: &str, mana: Mana, count: usize) {
        let ids: Vec<_> = self
            .game
            .observe(actor)
            .state
            .public_objects
            .iter()
            .filter(|o| {
                o.controller == actor && o.card == card && o.zone == Zone::Battlefield && !o.tapped
            })
            .take(count)
            .map(|o| o.id)
            .collect();
        assert_eq!(ids.len(), count);
        for source in ids {
            self.act(actor, Action::TapLand { source, mana });
            self.replacements();
        }
    }
    fn replacements(&mut self) {
        for _ in 0..10 {
            let actor = self.game.decision_actor().unwrap();
            let Some(p) = self.game.replacement_prompt(actor).unwrap() else {
                return;
            };
            assert_eq!(p.effects.len(), 2);
            let effect = p.effects[if actor == A { 1 } else { 0 }].id;
            self.act(actor, Action::ChooseReplacement { effect });
        }
        panic!("replacement loop");
    }
    fn drain(&mut self) {
        for _ in 0..20 {
            self.replacements();
            let actor = self.game.decision_actor().unwrap();
            if let Some(ResolutionPrompt::RevealHandDiscardNonland { .. }) =
                self.game.resolution_prompt(actor).unwrap()
            {
                let card = self.id(B, DOG, Zone::Hand);
                self.act(
                    actor,
                    Action::Resolve {
                        choice: ResolutionChoice::Discard { card: Some(card) },
                    },
                );
            } else if self.game.observe(A).stack.is_empty() {
                return;
            } else {
                self.pass();
            }
        }
        panic!("unsettled stack");
    }
    fn cast(&mut self, actor: Player, card: &str, target: Target, payment: [u16; 6]) {
        let spell = self.id(actor, card, Zone::Hand);
        self.act(
            actor,
            Action::Cast {
                spell,
                target,
                payment,
            },
        );
    }
    fn zone(&self, actor: Player, zone: Zone, expected: &[&str]) {
        let v = self.game.observe(actor);
        let mut actual: Vec<_> = v
            .state
            .public_objects
            .iter()
            .chain(&v.state.own_hand)
            .filter(|o| o.owner == actor && o.zone == zone)
            .map(|o| o.card.as_str())
            .collect();
        actual.sort();
        let mut expected = expected.to_vec();
        expected.sort();
        assert_eq!(actual, expected, "{} {actor:?} {zone:?}", self.case.name);
    }
    fn finish(mut self, life: [i32; 2]) -> Case {
        let v = self.game.observe(A);
        assert_eq!(v.state.life, life);
        assert!(v.stack.is_empty());
        assert_eq!(v.progress, Progress::Active);
        self.case.assertions.push(rules::Expected {
            checkpoint: self.case.decisions.len(),
            life,
            stack_size: 0,
            progress: Progress::Active,
            step: Some(Step::PrecombatMain),
            creatures: Some(v.creatures),
            hand_sizes: Some(v.state.hand_sizes),
            library_sizes: Some(v.state.library_sizes),
        });
        self.case
    }
}
pub fn cases(defs: &Definitions) -> Vec<Case> {
    use Zone::*;
    let mut result = vec![];
    for (name, source) in [("replaceRipDeaths", RIP), ("replaceLeylineDeaths", LEYLINE)] {
        let mut s = Script::new(
            defs,
            name,
            &[
                (source, A, Battlefield),
                (DOG, A, Battlefield),
                (DOG, B, Battlefield),
                ("Mountain", A, Battlefield),
                ("Mountain", A, Battlefield),
                ("Lightning Bolt", A, Hand),
                ("Lightning Bolt", A, Hand),
            ],
        );
        for actor in [A, B] {
            s.mana(A, "Mountain", Mana::Red, 1);
            let target = Target::Object(s.id(actor, DOG, Battlefield));
            s.cast(A, "Lightning Bolt", target, [0, 0, 0, 1, 0, 0]);
            s.drain();
        }
        s.zone(B, Exile, &[DOG]);
        s.zone(B, Graveyard, &[]);
        if source == RIP {
            s.zone(A, Exile, &[DOG, "Lightning Bolt", "Lightning Bolt"]);
            s.zone(A, Graveyard, &[]);
        } else {
            s.zone(A, Exile, &[]);
            s.zone(A, Graveyard, &[DOG, "Lightning Bolt", "Lightning Bolt"]);
        }
        result.push(s.finish([20; 2]));
    }
    for counter in [false, true] {
        let mut s = Script::new(
            defs,
            if counter {
                "replaceRipEntryCounter"
            } else {
                "replaceRipEntry"
            },
            &[
                ("Plains", A, Battlefield),
                ("Plains", A, Battlefield),
                (RIP, A, Hand),
                ("Lightning Bolt", A, Graveyard),
                ("Island", B, Graveyard),
                ("Island", B, Battlefield),
                ("Consign to Memory", B, Hand),
            ],
        );
        s.mana(A, "Plains", Mana::White, 2);
        let spell = s.id(A, RIP, Hand);
        s.act(
            A,
            Action::CastSpell {
                spell,
                payment: [2, 0, 0, 0, 0, 0],
            },
        );
        s.pass();
        s.pass();
        s.zone(A, Graveyard, &["Lightning Bolt"]);
        s.zone(B, Graveyard, &["Island"]);
        if counter {
            let trigger = s.game.observe(A).stack[0].object;
            s.pass();
            s.mana(B, "Island", Mana::Blue, 1);
            let spell = s.id(B, "Consign to Memory", Hand);
            s.act(
                B,
                Action::CastReplicate {
                    spell,
                    target: Target::Object(trigger),
                    times: 0,
                    payment: [0, 1, 0, 0, 0, 0],
                },
            );
        }
        s.drain();
        if counter {
            s.zone(A, Graveyard, &["Lightning Bolt"]);
            s.zone(B, Graveyard, &["Island"]);
            s.zone(B, Exile, &["Consign to Memory"]);
        } else {
            s.zone(A, Exile, &["Lightning Bolt"]);
            s.zone(B, Exile, &["Island"]);
        }
        result.push(s.finish([20; 2]));
    }
    {
        let mut s = Script::new(
            defs,
            "replaceRipLeaves",
            &[
                (RIP, B, Battlefield),
                (DOG, B, Battlefield),
                ("Island", A, Battlefield),
                ("Mountain", A, Battlefield),
                ("Boomerang Basics", A, Hand),
                ("Lightning Bolt", A, Hand),
            ],
        );
        s.mana(A, "Island", Mana::Blue, 1);
        s.cast(
            A,
            "Boomerang Basics",
            Target::Object(ObjectId(1)),
            [0, 1, 0, 0, 0, 0],
        );
        s.drain();
        s.zone(B, Hand, &[RIP]);
        s.mana(A, "Mountain", Mana::Red, 1);
        s.cast(
            A,
            "Lightning Bolt",
            Target::Object(ObjectId(2)),
            [0, 0, 0, 1, 0, 0],
        );
        s.drain();
        s.zone(B, Graveyard, &[DOG]);
        s.zone(A, Graveyard, &["Boomerang Basics", "Lightning Bolt"]);
        s.zone(A, Exile, &[]);
        result.push(s.finish([20; 2]));
    }
    {
        let mut s = Script::new(
            defs,
            "replaceRipDiscard",
            &[
                (RIP, A, Battlefield),
                (RIP, B, Battlefield),
                ("Swamp", A, Battlefield),
                ("Thoughtseize", A, Hand),
                (DOG, B, Hand),
                ("Ponder", B, Hand),
                ("Swamp", B, Hand),
            ],
        );
        s.mana(A, "Swamp", Mana::Black, 1);
        s.cast(A, "Thoughtseize", Target::Player(B), [0, 0, 1, 0, 0, 0]);
        s.drain();
        s.zone(A, Exile, &["Thoughtseize"]);
        s.zone(B, Exile, &[DOG]);
        s.zone(B, Hand, &["Ponder", "Swamp"]);
        result.push(s.finish([18, 20]));
    }
    for (name, objects, zone) in [
        (
            "replaceRipMana",
            vec![
                (RIP, A, Battlefield),
                (RIP, B, Battlefield),
                ("Lotus Petal", A, Battlefield),
            ],
            Exile,
        ),
        (
            "replaceLeylineManaOpponent",
            vec![(LEYLINE, B, Battlefield), ("Lotus Petal", A, Battlefield)],
            Exile,
        ),
        (
            "replaceLeylineManaOwn",
            vec![(LEYLINE, A, Battlefield), ("Lotus Petal", A, Battlefield)],
            Graveyard,
        ),
    ] {
        let mut s = Script::new(defs, name, &objects);
        s.mana(A, "Lotus Petal", Mana::Blue, 1);
        assert_eq!(s.game.observe(A).mana[0], [0, 1, 0, 0, 0, 0]);
        assert!(s.game.observe(A).permanent_left_battlefield_this_turn[0]);
        s.zone(A, zone, &["Lotus Petal"]);
        result.push(s.finish([20; 2]));
    }
    {
        let mut s = Script::new(
            defs,
            "replaceRipCounteredSpell",
            &[
                (RIP, A, Battlefield),
                ("Mountain", A, Battlefield),
                ("Lightning Bolt", A, Hand),
                ("Island", B, Battlefield),
                ("Island", B, Battlefield),
                ("Counterspell", B, Hand),
            ],
        );
        s.mana(A, "Mountain", Mana::Red, 1);
        s.cast(A, "Lightning Bolt", Target::Player(B), [0, 0, 0, 1, 0, 0]);
        let target = s.game.observe(A).stack[0].object;
        s.pass();
        s.mana(B, "Island", Mana::Blue, 2);
        s.cast(
            B,
            "Counterspell",
            Target::Object(target),
            [0, 2, 0, 0, 0, 0],
        );
        s.drain();
        s.zone(A, Exile, &["Lightning Bolt"]);
        s.zone(B, Exile, &["Counterspell"]);
        result.push(s.finish([20; 2]));
    }
    assert_eq!(result.len(), 10);
    result
}
