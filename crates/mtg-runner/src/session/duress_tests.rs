//! Paired ordinary Session windows for the frozen Duress definition.
use super::*;
use serde_json::{Value, json};
use std::path::Path;

const CARD: &str = "Duress";
const COST: [u16; 6] = [0, 0, 1, 0, 0, 0];
const BLUE: [u16; 6] = [0, 2, 0, 0, 0, 0];
const SEATS: [Player; 2] = [Player::One, Player::Two];
const WINDOWS: &str = "fixtures/duress/windows.json";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    hand: Vec<String>,
    choose: Option<String>,
    response: Option<String>,
    #[serde(default)]
    voidwalker: bool,
}

fn setup<'a>(
    defs: &'a Definitions,
    caster: Player,
    name: &str,
    hand: &[String],
    voidwalker: bool,
) -> Fixture<'a> {
    let opponent = caster.opponent();
    let mut objects = vec![
        object(CARD, caster, Hand),
        object("Swamp", caster, Battlefield),
        object("Island", opponent, Battlefield),
        object("Island", opponent, Battlefield),
        object("Grizzly Bears", caster, Hand),
        object("Forest", caster, Library),
        object("Swamp", opponent, Library),
    ];
    objects.extend(hand.iter().map(|card| object(card, opponent, Hand)));
    if voidwalker {
        objects.push(object("Dauthi Voidwalker", caster, Battlefield));
    }
    Fixture::with_source(
        defs,
        caster,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Duress v1".into(),
            file: WINDOWS.into(),
            method: format!("{name}-{caster:?}"),
            license: "project".into(),
        },
    )
}

fn action(caster: Player, payment: [u16; 6]) -> Action {
    cast(1, Target::Player(caster.opponent()), payment)
}

fn funding() -> Vec<ManaUse> {
    vec![use_mana(2, Mana::Black)]
}

fn discard(card: Option<Id>) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::Discard { card },
    }
}

fn names<'a>(cards: impl IntoIterator<Item = &'a mtg_core::PublicObject>) -> Vec<&'a str> {
    let mut names: Vec<_> = cards.into_iter().map(|card| card.card.as_str()).collect();
    names.sort_unstable();
    names
}

fn zones(g: &Fixture<'_>, owner: Player) -> Value {
    let view = g.view(owner);
    let in_zone = |zone| {
        names(
            view.state
                .public_objects
                .iter()
                .filter(move |card| card.owner == owner && card.zone == zone),
        )
    };
    json!({
        "hand": names(&view.state.own_hand),
        "graveyard": in_zone(Graveyard),
        "exile": in_zone(Exile),
    })
}

fn unrevealed(g: &Fixture<'_>) {
    for seat in SEATS {
        let view = g.view(seat);
        assert!(view.revealed_hand.is_empty());
        assert!(view.revealed_cards.is_empty());
    }
}

fn write(dir: &str, name: &str, bytes: &[u8]) {
    if let Some(path) = std::env::var_os(dir) {
        std::fs::write(Path::new(&path).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn verify(g: &Fixture<'_>, projection: Option<Value>) {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&record).unwrap();
    let decoded = serde_json::from_slice(&bytes).unwrap();
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    for (index, decision) in &g.1 {
        assert_eq!(&record.case.decisions[*index], decision);
    }
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.revealed_hand, two.revealed_hand);
        assert_eq!(one.stack, two.stack);
        assert_eq!(one.state.public_objects, two.state.public_objects);
        for (own, other) in [(one, two), (two, one)] {
            for id in [Id(6), Id(7)]
                .into_iter()
                .chain(other.state.own_hand.iter().map(|card| card.id))
            {
                assert_no_private_id(own, id);
                assert!(!own.mana_values.contains_key(&id));
                assert!(!own.state.own_hand.iter().any(|card| card.id == id));
            }
        }
    }
    write("DURESS_RECORDINGS", &record.case.name, &bytes);
    if let Some(value) = projection {
        write(
            "DURESS_PROJECTIONS",
            &record.case.name,
            &serde_json::to_vec_pretty(&value).unwrap(),
        );
    }
}

fn cast_duress(g: &mut Fixture<'_>, caster: Player) -> Value {
    let opponent = caster.opponent();
    let cast_prompt = g.query_cast(caster, Id(1));
    assert_eq!(cast_prompt.targets, [Target::Player(opponent)]);
    assert_eq!(cast_prompt.target_count, TargetCount::default());
    assert_eq!(
        cast_prompt.cost,
        ManaCost {
            required: COST,
            ..Default::default()
        }
    );
    assert_eq!(cast_prompt.available, [0; 6]);
    assert!(!cast_prompt.mana_payable);
    assert!(cast_prompt.alternative.is_none());
    assert!(
        g.game()
            .priority_prompt_for_payment(caster, true)
            .unwrap()
            .spells
            .contains(&Id(1))
    );
    assert!(
        !g.game()
            .priority_prompt(caster)
            .unwrap()
            .spells
            .contains(&Id(1))
    );
    let before = SEATS.map(|seat| g.0.observe_for_payment(seat, true).unwrap());
    let revision = g.0.revision;
    for (target, abilities) in [
        (Target::Player(caster), funding()),
        (Target::Object(Id(3)), funding()),
        (Target::Player(opponent), vec![]),
    ] {
        g.reject(caster, revision, staged(cast(1, target, COST), abilities));
    }
    let paid = staged(action(caster, COST), funding());
    g.reject(opponent, revision, paid.clone());
    let query = Query::ManaPayment {
        action: Box::new(action(caster, [0; 6])),
        abilities: funding(),
    };
    let Prompt::ManaPayment(payment) =
        g.0.query_for_payment(revision, caster, query, true)
            .unwrap()
    else {
        panic!("missing staged Duress payment")
    };
    assert_eq!(payment.actor, caster);
    assert_eq!(payment.cost, cast_prompt.cost);
    assert_eq!(payment.available, COST);
    assert_eq!(
        SEATS.map(|seat| g.0.observe_for_payment(seat, true).unwrap()),
        before
    );
    unrevealed(g);
    g.act(paid.clone());
    g.reject(caster, revision, paid);
    unrevealed(g);
    let view = g.view(caster);
    let id = g.top(caster);
    assert_ne!(id, Id(1));
    assert_eq!(view.mana_values[&id], 1);
    assert_eq!(view.characteristics[&id].colors, [Color::Black].into());
    assert_eq!(view.characteristics[&id].types, [CardType::Sorcery].into());
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|card| card.id == Id(2) && card.tapped)
    );
    assert_eq!(view.mana[caster.index()], [0; 6]);
    let spell = view.stack.last().unwrap();
    assert!(
        matches!(spell.kind, SpellKind::Targeted { target: Target::Player(p), .. } if p == opponent)
    );
    json!({ "target": "opponent", "legal_targets": ["opponent"], "mana_value": 1, "mana_paid": 1 })
}

fn run_window(defs: &Definitions, window: &Window, caster: Player) {
    let opponent = caster.opponent();
    let mut g = setup(defs, caster, &window.name, &window.hand, window.voidwalker);
    let before = g.view(opponent).state.own_hand;
    let stack = cast_duress(&mut g, caster);
    let duress = g.top(caster);
    if let Some(response) = &window.response {
        let id = before
            .iter()
            .find(|card| card.card == *response)
            .unwrap()
            .id;
        let answer = if response == "Counterspell" {
            Action::Cast {
                spell: id,
                target: Target::Object(duress),
                payment: BLUE,
            }
        } else {
            Action::CastSpell {
                spell: id,
                payment: BLUE,
            }
        };
        g.pass();
        g.act(staged(
            answer,
            vec![use_mana(3, Mana::Blue), use_mana(4, Mana::Blue)],
        ));
        g.pair();
        unrevealed(&g);
        if response == "Lazotep Plating" {
            assert_eq!(g.top(caster), duress);
            g.pair();
        }
    } else {
        g.pair();
    }

    let mut reveal = vec![];
    let mut choice = Value::Null;
    let mut chosen = None;
    if window.response.is_none() && !before.is_empty() {
        let Some(Prompt::Resolution(ResolutionPrompt::RevealHandDiscardNonland {
            actor,
            player,
            cards,
            candidates,
            exclude_creatures: true,
        })) = g.0.observe(caster).unwrap().prompt
        else {
            panic!("expected Duress's reveal decision")
        };
        assert_eq!((actor, player), (caster, opponent));
        assert_eq!(g.top(caster), duress);
        assert_eq!(cards, before);
        assert_eq!(g.view(caster).state.life, [20; 2]);
        for seat in SEATS {
            assert_eq!(g.view(seat).revealed_hand, cards);
        }
        assert!(g.0.observe(opponent).unwrap().prompt.is_none());
        let expected: Vec<_> = cards
            .iter()
            .filter(|card| {
                matches!(
                    card.card.as_str(),
                    "Brainstorm" | "Tormod's Crypt" | "Dread of Night" | "Ponder"
                )
            })
            .map(|card| card.id)
            .collect();
        assert_eq!(candidates, expected);
        reveal = names(&before);
        let revision = g.0.revision;
        for ineligible in cards.iter().filter(|card| !candidates.contains(&card.id)) {
            g.reject(caster, revision, discard(Some(ineligible.id)));
        }
        g.reject(caster, revision, discard(Some(Id(5))));
        g.reject(caster, revision, discard(Some(Id(7))));
        g.reject(caster, revision, Action::Pass);
        if let Some(name) = &window.choose {
            let id = cards.iter().find(|card| card.card == *name).unwrap().id;
            chosen = Some(id);
            assert!(candidates.contains(&id));
            g.reject(caster, revision, discard(None));
            g.reject(caster, revision - 1, discard(chosen));
            g.reject(opponent, revision, discard(chosen));
            choice = json!({
                "actor": "caster",
                "minimum": 1,
                "maximum": 1,
                "candidates": names(cards.iter().filter(|card| candidates.contains(&card.id))),
                "selected": name
            });
        } else {
            assert!(candidates.is_empty());
        }
        g.act(discard(chosen));
    } else {
        assert!(matches!(
            g.0.observe(caster).unwrap().prompt,
            Some(Prompt::Priority(_))
        ));
    }

    let view = g.view(caster);
    unrevealed(&g);
    assert_eq!(view.state.life, [20; 2]);
    assert!(view.stack.is_empty());
    let finished = view
        .state
        .public_objects
        .iter()
        .find(|card| card.card == CARD)
        .unwrap();
    assert_eq!((finished.zone, finished.owner), (Graveyard, caster));
    assert_ne!(finished.id, Id(1));
    assert_ne!(finished.id, duress);
    if let Some(id) = chosen {
        let selected = view
            .state
            .public_objects
            .iter()
            .find(|card| card.owner == opponent && Some(&card.card) == window.choose.as_ref())
            .unwrap();
        assert_ne!(selected.id, id);
        assert_eq!(
            selected.zone,
            if window.voidwalker { Exile } else { Graveyard }
        );
        if window.voidwalker {
            assert_eq!(selected.counters[&mtg_core::CounterKind::Void], 1);
        }
    }
    let expected_hand =
        names(before.iter().filter(|card| {
            Some(card.id) != chosen && Some(&card.card) != window.response.as_ref()
        }));
    assert_eq!(names(&g.view(opponent).state.own_hand), expected_hand);
    verify(
        &g,
        Some(json!({
            "stack": stack,
            "revealed": reveal,
            "choice": choice,
            "caster": zones(&g, caster),
            "opponent": zones(&g, opponent),
            "life": view.state.life,
        })),
    );
}

#[test]
fn duress_paired_native_windows() {
    let defs = mtg_cards::turn_scenario_definitions();
    let windows: Vec<Window> =
        serde_json::from_str(include_str!("../../../../fixtures/duress/windows.json")).unwrap();
    for window in windows {
        for caster in SEATS {
            run_window(&defs, &window, caster);
        }
    }
}

#[test]
fn duress_bot_stages_payment_and_chooses_only_when_a_card_is_eligible() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        for (case, card, expected) in [("hit", "Ponder", Some(Id(10))), ("miss", "Forest", None)] {
            let hand = ["Ornithopter".into(), "Swamp".into(), card.into()];
            let mut g = setup(&defs, caster, &format!("bot-{case}"), &hand, false);
            g.bot(&staged(action(caster, COST), funding()));
            unrevealed(&g);
            g.pair();
            g.bot(&discard(expected));
            assert_eq!(
                public(&g.view(caster), card, Graveyard),
                usize::from(expected.is_some())
            );
            assert_eq!(g.view(caster).state.life, [20; 2]);
            verify(&g, None);
        }
    }
}

#[test]
fn duress_requires_sorcery_timing_and_an_ordinary_hand_cast() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in SEATS {
        let opponent = caster.opponent();
        let mut g = Fixture::new(
            &defs,
            "duress-cast-gates",
            caster,
            [20; 2],
            vec![
                object(CARD, caster, Hand),
                object("Swamp", caster, Battlefield),
                object(CARD, caster, Graveyard),
                object("Lightning Bolt", opponent, Hand),
                object("Mountain", opponent, Battlefield),
                object("Lazotep Plating", opponent, Hand),
                object("Island", opponent, Battlefield),
                object("Island", opponent, Battlefield),
            ],
        );
        g.reject(
            caster,
            g.0.revision,
            staged(cast(3, Target::Player(opponent), COST), funding()),
        );
        g.pass();
        g.act(staged(
            cast(4, Target::Player(caster), RED),
            vec![use_mana(5, Mana::Red)],
        ));
        g.pass();
        let reject = staged(action(caster, COST), funding());
        g.reject(caster, g.0.revision, reject.clone());
        g.pass();
        g.pass();
        g.act(staged(
            Action::CastSpell {
                spell: Id(6),
                payment: BLUE,
            },
            vec![use_mana(7, Mana::Blue), use_mana(8, Mana::Blue)],
        ));
        g.pair();
        let stage = g.game().priority_prompt_for_payment(caster, true).unwrap();
        assert!(!stage.spells.contains(&Id(1)));
        assert!(g.query_cast(caster, Id(1)).targets.is_empty());
        g.reject(caster, g.0.revision, reject);
        unrevealed(&g);
    }
}
