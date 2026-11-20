//! Ordinary priority and private resolution decisions for the Q02 cantrip/fetch cases.
use mtg_core::{ObjectId, Player, PublicObject, Zone, game::*};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Recording, Source};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{fs, path::Path};

const INPUT: &str = "fixtures/card04-card22/fetch-interference.json";
const MANA: ObjectId = ObjectId(1);
const FETCH: ObjectId = ObjectId(2);
const SPELL: ObjectId = ObjectId(3);

#[derive(Deserialize)]
struct Fixture {
    fetch: String,
    mana_source: String,
    hand: Vec<String>,
    library: Vec<String>,
    opponent_hand: String,
    opponent_library: String,
    cases: Vec<Scenario>,
}

#[derive(Deserialize)]
struct Scenario {
    name: String,
    spell: String,
    fetch_in_response: bool,
    select_land: Option<String>,
    fetch_tape: Vec<u64>,
    #[serde(default)]
    put_back: Vec<String>,
    #[serde(default)]
    order: Vec<String>,
    #[serde(default)]
    ponder_shuffle: bool,
    #[serde(default)]
    ponder_tape: Vec<u64>,
}

impl Fixture {
    fn setup(&self, spec: &Scenario, caster: Player) -> Setup {
        let object = |card: &str, zone, owner| SetupObject {
            card: card.into(),
            zone,
            owner,
        };
        let mut objects = vec![
            object(&self.mana_source, Zone::Battlefield, caster),
            object(&self.fetch, Zone::Battlefield, caster),
            object(&spec.spell, Zone::Hand, caster),
        ];
        objects.extend(
            self.hand
                .iter()
                .map(|card| object(card, Zone::Hand, caster)),
        );
        objects.extend(
            self.library
                .iter()
                .map(|card| object(card, Zone::Library, caster)),
        );
        objects.push(object(&self.opponent_hand, Zone::Hand, caster.opponent()));
        objects.push(object(
            &self.opponent_library,
            Zone::Library,
            caster.opponent(),
        ));
        Setup {
            active: caster,
            life: [20; 2],
            objects,
        }
    }
}

// Privileged inspector for evidence. Legal choices and policy use the permitted
// observation and the registered game prompts.
fn library(game: &Game<'_>, player: Player) -> Vec<(ObjectId, String)> {
    let state = serde_json::to_value(game.snapshot()).unwrap();
    state["turn"]["libraries"][player.index()]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| {
            let card = &state["state"]["objects"][id.to_string()]["card"];
            (
                ObjectId(id.as_u64().unwrap()),
                card.as_str().unwrap().into(),
            )
        })
        .collect()
}

fn library_names(game: &Game<'_>, player: Player) -> Vec<String> {
    library(game, player)
        .into_iter()
        .map(|(_, card)| card)
        .collect()
}

fn choose_named(cards: &[PublicObject], name: &str) -> ObjectId {
    let mut matches = cards.iter().filter(|card| card.card == name);
    let id = matches
        .next()
        .unwrap_or_else(|| panic!("missing {name}"))
        .id;
    assert!(matches.next().is_none(), "ambiguous {name}");
    id
}

fn answer(choice: ResolutionChoice) -> Action {
    Action::Resolve { choice }
}

fn search(card: Option<ObjectId>) -> Action {
    answer(ResolutionChoice::SearchLand { card })
}

fn reject(game: &mut Game<'_>, actor: Player, action: &Action) -> Error {
    let snapshot = game.snapshot().clone();
    let outcomes = game.recorded_random_outcomes().to_vec();
    let error = game.act(actor, action).expect_err("decision must fail");
    assert_eq!(game.snapshot(), &snapshot);
    assert_eq!(game.recorded_random_outcomes(), outcomes);
    error
}

struct Frame {
    hash: String,
    views: [View; 2],
    resolution: Option<ResolutionPrompt>,
    priority: Option<PriorityPrompt>,
}

impl Frame {
    fn inspect(game: &Game<'_>) -> Self {
        let actor = game.decision_actor().unwrap();
        let resolution = game.resolution_prompt(actor).unwrap();
        let priority = if resolution.is_none() {
            Some(game.priority_prompt(actor).unwrap())
        } else {
            assert_eq!(game.priority_prompt(actor), Err(Error::PendingDecision));
            None
        };
        Self {
            hash: mtg_replay::hash(game.snapshot()).unwrap(),
            views: [Player::One, Player::Two].map(|seat| game.observe(seat)),
            resolution,
            priority,
        }
    }
}

struct Script<'a> {
    defs: &'a Definitions,
    game: Game<'a>,
    case: Case,
    frames: Vec<Frame>,
    events: Vec<Value>,
    caster: Player,
}

impl<'a> Script<'a> {
    fn new(defs: &'a Definitions, setup: Setup, spec: &Scenario) -> Self {
        let tapes = if spec.fetch_in_response {
            [&spec.fetch_tape, &spec.ponder_tape]
        } else {
            [&spec.ponder_tape, &spec.fetch_tape]
        };
        let random_outcomes = tapes.into_iter().flatten().copied().collect::<Vec<_>>();
        let game = Game::with_turns_and_random(defs, &setup, &random_outcomes).unwrap();
        let initial = Frame::inspect(&game);
        let caster = setup.active;
        Self {
            defs,
            game,
            caster,
            case: Case {
                schema: 5,
                flow: Flow::Turns,
                name: spec.name.clone(),
                source: Source {
                    engine: "project".into(),
                    revision: "card04-card22-fetch-interference-v1".into(),
                    file: INPUT.into(),
                    method: "Cantrip and Flooded Strand priority and resolution".into(),
                    license: "project-original".into(),
                },
                setup: Some(setup),
                opening: None,
                random_outcomes,
                decisions: vec![],
                assertions: vec![],
            },
            frames: vec![initial],
            events: vec![],
        }
    }

    fn act(&mut self, actor: Player, action: Action, draws: &[u64]) {
        assert_eq!(self.game.decision_actor(), Some(actor));
        let consumed = self.game.recorded_random_outcomes().len();
        if !draws.is_empty() {
            // Fail after a valid prefix of swaps, with this same pending choice.
            let truncated = &self.case.random_outcomes[..consumed + draws.len() - 1];
            let mut short = Game::with_turns_and_random(
                self.defs,
                self.case.setup.as_ref().unwrap(),
                truncated,
            )
            .unwrap();
            for decision in &self.case.decisions {
                short.act(decision.actor, &decision.action).unwrap();
            }
            assert_eq!(short.recorded_random_outcomes().len(), consumed);
            assert_eq!(
                short.resolution_prompt(actor),
                self.game.resolution_prompt(actor)
            );
            assert!(matches!(
                reject(&mut short, actor, &action),
                Error::Random(_)
            ));
            if matches!(
                action,
                Action::Resolve {
                    choice: ResolutionChoice::Shuffle { shuffle: true }
                }
            ) {
                short
                    .act(actor, &answer(ResolutionChoice::Shuffle { shuffle: false }))
                    .unwrap();
                assert_eq!(short.recorded_random_outcomes().len(), consumed);
            }
        }
        self.game.act(actor, &action).unwrap();
        self.case.decisions.push(Decision { actor, action });
        assert_eq!(&self.game.recorded_random_outcomes()[consumed..], draws);
        self.frames.push(Frame::inspect(&self.game));
    }

    fn passes(&mut self) {
        self.act(self.caster, Action::Pass, &[]);
        self.act(self.caster.opponent(), Action::Pass, &[]);
    }

    fn resolve(&mut self, action: Action, draws: &[u64]) {
        let actor = self.caster;
        let opponent = actor.opponent();
        assert_eq!(self.game.resolution_prompt(opponent), Err(Error::Priority));
        assert_eq!(
            self.game.priority_prompt(opponent),
            Err(Error::PendingDecision)
        );
        reject(&mut self.game, opponent, &action);
        reject(&mut self.game, actor, &Action::Pass);
        assert_eq!(
            reject(
                &mut self.game,
                actor,
                &Action::ActivateFetch { source: FETCH }
            ),
            Error::PendingDecision
        );
        self.act(actor, action, draws);
    }

    fn order(&mut self, cards: Vec<ObjectId>) {
        let opponent_hand = self.game.observe(self.caster.opponent()).state.own_hand[0].id;
        let mut foreign = cards.clone();
        foreign[0] = opponent_hand;
        for invalid in [foreign, vec![cards[0]; cards.len()], vec![]] {
            reject(
                &mut self.game,
                self.caster,
                &answer(ResolutionChoice::Order { cards: invalid }),
            );
        }
        self.resolve(answer(ResolutionChoice::Order { cards }), &[]);
    }

    fn state(&self) -> Value {
        let caster = self.caster;
        let view = self.game.observe(caster);
        let mut hand = view
            .state
            .own_hand
            .iter()
            .map(|o| &o.card)
            .collect::<Vec<_>>();
        let mut battlefield = vec![];
        let mut graveyard = vec![];
        for card in view
            .state
            .public_objects
            .iter()
            .filter(|card| card.owner == caster)
        {
            match card.zone {
                Zone::Battlefield => battlefield.push(format!("{}|{}", card.card, card.tapped)),
                Zone::Graveyard => graveyard.push(&card.card),
                _ => {}
            }
        }
        hand.sort_unstable();
        battlefield.sort_unstable();
        graveyard.sort_unstable();
        json!({
            "life": [view.state.life[caster.index()], view.state.life[caster.opponent().index()]],
            "hand": hand, "library": library_names(&self.game, caster),
            "battlefield": battlefield, "graveyard": graveyard,
        })
    }

    fn point(&mut self, name: &str, expected_stack: &[&str]) {
        let view = self.game.observe(self.caster);
        assert_eq!(self.game.decision_actor(), Some(self.caster));
        assert_eq!(view.progress, Progress::Active);
        assert!(view.resolving.is_none());
        let stack = view
            .stack
            .iter()
            .map(|item| {
                assert_eq!(item.controller, self.caster);
                match &item.kind {
                    SpellKind::Ability {
                        source,
                        source_card,
                        ..
                    } => {
                        assert_eq!(*source, FETCH);
                        source_card.as_str()
                    }
                    SpellKind::Instructions { .. } => view
                        .state
                        .public_objects
                        .iter()
                        .find(|card| card.id == item.object && card.zone == Zone::Stack)
                        .unwrap()
                        .card
                        .as_str(),
                    kind => panic!("unexpected stack item {kind:?}"),
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(stack, expected_stack, "{name}");
        self.events
            .push(json!({"name": name, "state": self.state(), "stack": stack}));
    }

    fn cast(&mut self, spec: &Scenario) {
        let actor = self.caster;
        self.act(
            actor,
            Action::TapLand {
                source: MANA,
                mana: Mana::Blue,
            },
            &[],
        );
        self.act(
            actor,
            Action::CastSpell {
                spell: SPELL,
                payment: [0, 1, 0, 0, 0, 0],
            },
            &[],
        );
        self.point("cast", &[&spec.spell]);
    }

    fn fetch(&mut self, fixture: &Fixture, spec: &Scenario) {
        let actor = self.caster;
        let starting_library = library(&self.game, actor);
        assert_eq!(
            self.game.priority_prompt(actor).unwrap().fetch_sources,
            [FETCH]
        );
        self.act(actor, Action::ActivateFetch { source: FETCH }, &[]);
        let stack = if spec.fetch_in_response {
            vec![spec.spell.as_str(), &fixture.fetch]
        } else {
            vec![fixture.fetch.as_str()]
        };
        self.point("activation", &stack);
        let view = self.game.observe(actor);
        assert_eq!(view.state.life[actor.index()], 19);
        assert!(view.state.public_objects.iter().any(|card| {
            card.card == fixture.fetch
                && card.owner == actor
                && card.id != FETCH
                && card.zone == Zone::Graveyard
        }));
        assert_eq!(library(&self.game, actor), starting_library);

        self.passes();
        let Some(ResolutionPrompt::SearchLand {
            actor: chooser,
            cards,
            ..
        }) = self.game.resolution_prompt(actor).unwrap()
        else {
            panic!("fetch must request a search");
        };
        assert_eq!(chooser, actor);
        let matching = starting_library
            .iter()
            .filter(|(_, name)| matches!(name.as_str(), "Thundering Falls" | "Volcanic Island"))
            .map(|(id, _)| *id)
            .collect::<Vec<_>>();
        assert_eq!(matching.len(), 2);
        assert_eq!(
            cards.iter().map(|card| card.id).collect::<Vec<_>>(),
            matching
        );
        let opponent = actor.opponent();
        let foreign_land = library(&self.game, opponent)[0].0;
        let nonmatching = starting_library
            .iter()
            .find(|(_, card)| card == "Wasteland")
            .unwrap()
            .0;
        for invalid in [foreign_land, nonmatching, MANA] {
            reject(&mut self.game, actor, &search(Some(invalid)));
        }
        let chosen = spec
            .select_land
            .as_ref()
            .map(|name| choose_named(&cards, name));
        let mut offered = cards.iter().map(|card| &card.card).collect::<Vec<_>>();
        offered.sort_unstable();
        self.events.push(json!({
            "name": "search", "state": self.state(), "actor": "caster",
            "cards": offered, "selected": spec.select_land,
        }));
        let before_shuffle = starting_library
            .into_iter()
            .filter(|(id, _)| Some(*id) != chosen)
            .collect::<Vec<_>>();
        self.resolve(search(chosen), &spec.fetch_tape);
        let after_shuffle = library(&self.game, actor);
        let mut expected_ids = before_shuffle.iter().map(|(id, _)| *id).collect::<Vec<_>>();
        let mut shuffled_ids = after_shuffle.iter().map(|(id, _)| *id).collect::<Vec<_>>();
        expected_ids.sort_unstable();
        shuffled_ids.sort_unstable();
        assert_eq!(shuffled_ids, expected_ids);
        if let Some(name) = &spec.select_land {
            let view = self.game.observe(actor);
            let landed = view
                .state
                .public_objects
                .iter()
                .find(|card| card.card == *name && card.zone == Zone::Battlefield)
                .unwrap();
            assert_ne!(Some(landed.id), chosen);
            assert_eq!(
                (landed.owner, landed.controller, landed.tapped),
                (actor, actor, false)
            );
        }
        self.events.push(json!({
            "name": "fetch_shuffle",
            "before": before_shuffle.iter().map(|(_, name)| name).collect::<Vec<_>>(),
            "after": after_shuffle.iter().map(|(_, name)| name).collect::<Vec<_>>(),
            "draws": spec.fetch_tape,
        }));
        self.point("fetch_done", &stack[..stack.len() - 1]);
        assert_eq!(
            reject(
                &mut self.game,
                actor,
                &Action::ActivateFetch { source: FETCH }
            ),
            Error::Object
        );
    }

    fn cantrip(&mut self, spec: &Scenario) {
        let actor = self.caster;
        let prior_library = library(&self.game, actor);
        let old_hand = self.game.observe(actor).state.own_hand;
        self.passes();
        match self.game.resolution_prompt(actor).unwrap().unwrap() {
            ResolutionPrompt::HandToTop {
                candidates,
                count,
                actor: chooser,
            } => {
                assert_eq!(spec.spell, "Brainstorm");
                assert_eq!(chooser, actor);
                assert_eq!(count, 2);
                let hand = self.game.observe(actor).state.own_hand;
                let drawn = hand
                    .iter()
                    .filter(|card| !old_hand.contains(card))
                    .collect::<Vec<_>>();
                assert_eq!(drawn.len(), 3);
                for (old_id, name) in prior_library.iter().take(3) {
                    assert!(
                        drawn
                            .iter()
                            .any(|card| card.card == *name && card.id != *old_id)
                    );
                }
                assert_eq!(
                    candidates,
                    hand.iter().map(|card| card.id).collect::<Vec<_>>()
                );
                let mut names = hand.iter().map(|card| &card.card).collect::<Vec<_>>();
                names.sort_unstable();
                self.events.push(json!({
                    "name": "put_back", "state": self.state(), "actor": "caster", "cards": names,
                }));
                let ids = spec
                    .put_back
                    .iter()
                    .map(|name| choose_named(&hand, name))
                    .collect::<Vec<_>>();
                self.order(ids.clone());
                let top = library(&self.game, actor);
                for ((id, name), (old_id, expected_name)) in
                    top.iter().take(2).zip(ids.iter().zip(&spec.put_back))
                {
                    assert_eq!(name, expected_name);
                    assert_ne!(id, old_id);
                }
            }
            ResolutionPrompt::OrderTop {
                cards,
                actor: chooser,
            } => {
                assert_eq!(spec.spell, "Ponder");
                assert_eq!(chooser, actor);
                let original = &prior_library;
                assert_eq!(library(&self.game, actor), *original);
                assert_eq!(cards.len(), 3);
                assert!(
                    cards
                        .iter()
                        .zip(original)
                        .all(|(card, (id, name))| card.id == *id && card.card == *name)
                );
                let extra = vec![cards[0].id, cards[1].id, original[3].0];
                reject(
                    &mut self.game,
                    actor,
                    &answer(ResolutionChoice::Order { cards: extra }),
                );
                self.events.push(json!({
                    "name": "ponder_order", "state": self.state(), "actor": "caster",
                    "cards": cards.iter().map(|card| &card.card).collect::<Vec<_>>(),
                }));
                let ordered = spec
                    .order
                    .iter()
                    .map(|name| choose_named(&cards, name))
                    .collect();
                self.order(ordered);
                assert_eq!(
                    self.game.resolution_prompt(actor).unwrap(),
                    Some(ResolutionPrompt::Shuffle { actor })
                );
                self.events.push(json!({
                    "name": "ponder_shuffle_choice", "state": self.state(), "actor": "caster",
                    "accept": spec.ponder_shuffle,
                }));
                let prior = library_names(&self.game, actor);
                assert_eq!(prior[..3], spec.order);
                let choice = answer(ResolutionChoice::Shuffle {
                    shuffle: spec.ponder_shuffle,
                });
                self.resolve(choice, &spec.ponder_tape);
                let hand = self.game.observe(actor).state.own_hand;
                let drawn = hand
                    .iter()
                    .filter(|card| !old_hand.contains(card))
                    .collect::<Vec<_>>();
                assert_eq!(drawn.len(), 1);
                assert!(original.iter().all(|(id, _)| *id != drawn[0].id));
                let mut after = library_names(&self.game, actor);
                after.insert(0, drawn[0].card.clone());
                if spec.ponder_shuffle {
                    self.events.push(json!({
                        "name": "ponder_shuffle", "before": prior, "after": after,
                        "draws": spec.ponder_tape,
                    }));
                } else {
                    assert_eq!(after, prior);
                }
            }
            other => panic!("unexpected cantrip prompt {other:?}"),
        }
        self.point("cantrip_done", &[]);
    }

    fn finish(mut self, fixture: &Fixture, spec: &Scenario) -> (Value, Recording) {
        assert_eq!(
            self.game.recorded_random_outcomes(),
            self.case.random_outcomes
        );
        let actor = self.caster;
        let opponent = actor.opponent();
        let other = self.game.observe(opponent);
        assert_eq!(other.state.own_hand.len(), 1);
        assert_eq!(other.state.own_hand[0].card, fixture.opponent_hand);
        assert_eq!(
            library_names(&self.game, opponent).as_slice(),
            std::slice::from_ref(&fixture.opponent_library)
        );
        assert!(
            other
                .state
                .public_objects
                .iter()
                .all(|card| card.owner == actor)
        );

        let mut life = [20; 2];
        life[actor.index()] = 19;
        let mut hand_sizes = [1; 2];
        hand_sizes[actor.index()] = fixture.hand.len() + 1;
        let mut library_sizes = [1; 2];
        library_sizes[actor.index()] =
            fixture.library.len() - 1 - usize::from(spec.select_land.is_some());
        self.case.assertions.push(Expected {
            checkpoint: self.case.decisions.len(),
            life,
            stack_size: 0,
            progress: Progress::Active,
            step: Some(Step::PrecombatMain),
            creatures: None,
            hand_sizes: Some(hand_sizes),
            library_sizes: Some(library_sizes),
        });
        let recording = rules::execute(&self.case, self.defs).unwrap();
        assert_eq!(recording.checkpoints.len(), self.frames.len());
        for (index, (stored, live)) in recording.checkpoints.iter().zip(self.frames).enumerate() {
            assert_eq!(stored.state_hash, live.hash, "checkpoint {index}");
            assert_eq!(stored.observations, live.views, "checkpoint {index}");
            assert_eq!(
                stored.resolution_prompt, live.resolution,
                "checkpoint {index}"
            );
            assert_eq!(stored.priority_prompt, live.priority, "checkpoint {index}");
        }
        let restored = serde_json::from_slice(&serde_json::to_vec(&recording).unwrap()).unwrap();
        assert_eq!(recording, restored);
        rules::verify(&restored, self.defs).unwrap();

        let mut tampered = restored;
        let search = tampered
            .checkpoints
            .iter_mut()
            .find_map(|checkpoint| {
                if let Some(ResolutionPrompt::SearchLand { cards, .. }) =
                    &mut checkpoint.resolution_prompt
                {
                    Some(cards)
                } else {
                    None
                }
            })
            .unwrap();
        search.reverse();
        assert_eq!(
            rules::verify(&tampered, self.defs).unwrap_err(),
            "rules recording mismatch"
        );
        let mut tampered = recording.clone();
        tampered.case.random_outcomes[0] ^= 1;
        assert!(rules::verify(&tampered, self.defs).is_err());

        let trace = json!({"scenario": self.case.name, "events": self.events});
        (trace, recording)
    }
}

fn check_privacy(defs: &Definitions, case: &Case) {
    let setup = case.setup.as_ref().unwrap();
    let caster = setup.active;
    let opponent = caster.opponent();
    let mut caster_changed = setup.clone();
    let mut opponent_changed = setup.clone();
    for (original, changed) in setup.objects.iter().zip(&mut caster_changed.objects) {
        changed.card = match (original.owner == caster, original.card.as_str()) {
            (true, "Boomerang Basics") => "Flow State".into(),
            (true, "Lightning Bolt") => "Mishra's Bauble".into(),
            _ => original.card.clone(),
        };
    }
    for object in opponent_changed
        .objects
        .iter_mut()
        .filter(|object| object.owner == opponent)
    {
        object.card = match object.zone {
            Zone::Hand => "Daze".into(),
            Zone::Library => "Thundering Falls".into(),
            zone => panic!("unexpected opponent zone {zone:?}"),
        };
    }
    let make = |input| Game::with_turns_and_random(defs, input, &case.random_outcomes).unwrap();
    let mut ordinary = make(setup);
    let mut changed_own_cards = make(&caster_changed);
    let mut changed_other_cards = make(&opponent_changed);
    assert_ne!(ordinary.observe(caster), changed_own_cards.observe(caster));
    assert_ne!(
        ordinary.observe(opponent),
        changed_other_cards.observe(opponent)
    );
    let policy = |game: &Game<'_>| {
        let mut budget = WorkBudget { remaining: 10000 };
        let decision =
            mtg_runner::choose_decision(game, &mut GeneralistPolicy::new(defs), &mut budget)
                .unwrap();
        (decision, budget.remaining)
    };
    let mut checked = 0;
    for decision in &case.decisions {
        if let Some(prompt) = ordinary.resolution_prompt(decision.actor).unwrap() {
            checked += 1;
            assert_eq!(prompt.actor(), caster);
            assert_eq!(ordinary.resolution_prompt(opponent), Err(Error::Priority));
            assert_eq!(
                changed_own_cards.resolution_prompt(opponent),
                Err(Error::Priority)
            );
            assert_eq!(
                changed_other_cards.resolution_prompt(caster).unwrap(),
                Some(prompt)
            );
            assert_eq!(policy(&ordinary), policy(&changed_other_cards));
            for seat in [caster, opponent] {
                let view = ordinary.observe(seat);
                for owner in [caster, opponent] {
                    for (id, _) in library(&ordinary, owner) {
                        assert!(!view.characteristics.contains_key(&id));
                    }
                }
            }
        }
        for game in [
            &mut ordinary,
            &mut changed_own_cards,
            &mut changed_other_cards,
        ] {
            game.act(decision.actor, &decision.action).unwrap();
        }
        assert_eq!(
            ordinary.observe(opponent),
            changed_own_cards.observe(opponent)
        );
        assert_eq!(
            ordinary.observe(caster),
            changed_other_cards.observe(caster)
        );
    }
    assert_eq!(
        checked,
        if case.name.starts_with("brainstorm") {
            2
        } else {
            3
        }
    );
}

#[test]
fn cantrip_fetch_priority_and_replay_match_both_seats_and_pinned_engines() {
    let fixture: Fixture = serde_json::from_str(include_str!(
        "../../../fixtures/card04-card22/fetch-interference.json"
    ))
    .unwrap();
    let accepted: Value = serde_json::from_str(include_str!(
        "../../../fixtures/card04-card22/fetch-interference-traces.json"
    ))
    .unwrap();
    assert_eq!(accepted.as_object().unwrap().len(), fixture.cases.len());
    let defs = mtg_cards::turn_scenario_definitions();
    let output = std::env::var_os("MAGIC_CANTRIP_FETCH_OUTPUT");
    let native = std::env::var_os("MAGIC_CANTRIP_FETCH_NATIVE");
    for spec in &fixture.cases {
        for actor in [Player::One, Player::Two] {
            let mut script = Script::new(&defs, fixture.setup(spec, actor), spec);
            script.cast(spec);
            if spec.fetch_in_response {
                script.fetch(&fixture, spec);
                script.cantrip(spec);
            } else {
                script.cantrip(spec);
                script.fetch(&fixture, spec);
            }
            let (trace, recording) = script.finish(&fixture, spec);
            check_privacy(&defs, &recording.case);
            if let Some(dir) = &output {
                let dir = Path::new(dir);
                let stem = format!("{}-{actor:?}", spec.name);
                fs::write(
                    dir.join(format!("{stem}.replay.json")),
                    serde_json::to_vec(&recording).unwrap(),
                )
                .unwrap();
                fs::write(
                    dir.join(format!("{stem}.json")),
                    serde_json::to_vec_pretty(&trace).unwrap(),
                )
                .unwrap();
            }
            assert_eq!(trace, accepted[&spec.name], "{} {actor:?}", spec.name);
            if let Some(dir) = &native {
                for engine in ["xmage", "forge"] {
                    let path = Path::new(dir)
                        .join(engine)
                        .join("traces")
                        .join(format!("{}.json", spec.name));
                    let actual: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
                    assert_eq!(trace, actual, "{engine} {} {actor:?}", spec.name);
                }
            }
        }
    }
}
