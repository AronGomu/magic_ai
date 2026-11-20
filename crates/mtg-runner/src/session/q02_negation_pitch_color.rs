//! Live hand color and alternative payment through ordinary Session decisions.
use super::*;
use serde::Serialize;
use std::collections::BTreeMap;

const VISION: &str = "Ancestral Vision";
const INTRUDER: &str = "Mist Intruder";
const PAINTER: &str = "Painter's Servant";
const DISENCHANT: &str = "Disenchant";
const HEAT: &str = "Unholy Heat";
const THREE_BLUE: [u16; 6] = [0, 3, 0, 0, 0, 0];

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Role {
    Active,
    Caster,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    pitch: Option<String>,
    #[serde(default)]
    remove_painter: bool,
    objects: Vec<(String, Role, Zone)>,
}

impl Window {
    fn ids(&self, card: &str, role: Role, zone: Zone) -> Vec<Id> {
        self.objects
            .iter()
            .enumerate()
            .filter(|(_, (name, owner, location))| {
                name == card && *owner == role && *location == zone
            })
            .map(|(index, _)| Id(index as u64 + 1))
            .collect()
    }

    fn id(&self, card: &str, role: Role, zone: Zone) -> Id {
        let [id] = self.ids(card, role, zone)[..] else {
            panic!("expected one {card} in {zone:?}");
        };
        id
    }
}

#[derive(Default, Serialize)]
struct Evidence {
    checkpoints: Vec<(&'static str, usize)>,
    payments: BTreeMap<&'static str, usize>,
    casts: BTreeMap<&'static str, CastPrompt>,
    rejected_payments: Vec<(u64, Action)>,
}

impl Evidence {
    fn checkpoint(&mut self, g: &Fixture<'_>, label: &'static str) {
        self.checkpoints.push((label, decision_count(g)));
    }

    fn pay(&mut self, g: &mut Fixture<'_>, label: &'static str, action: Action) {
        assert!(self.payments.insert(label, decision_count(g)).is_none());
        g.act(action);
    }
}

fn decision_count(g: &Fixture<'_>) -> usize {
    g.0.game.as_ref().unwrap().log.len()
}

#[test]
fn printed_negation_pitch_color_windows() {
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/card11-pitch-color/windows.json"
    ))
    .unwrap();
    let defs = mtg_cards::negation_pitch_color_definitions();
    assert_eq!(defs[VISION].mana_cost(), None);
    assert_eq!(defs[VISION].card_types(), [CardType::Sorcery].into());
    assert_eq!(defs[VISION].mana_value(), 0);
    assert_eq!(defs.colors(VISION), [Color::Blue].into());
    assert_eq!(defs[INTRUDER].mana_cost().unwrap().required[1], 1);
    assert!(defs.colors(INTRUDER).is_empty());
    let registry = mtg_cards::turn_scenario_definitions();
    for companion in [VISION, INTRUDER, PAINTER] {
        assert!(!registry.contains_key(companion));
    }
    for window in &windows {
        for active in [Player::One, Player::Two] {
            exercise(&defs, window, active);
        }
    }
}

fn exercise(defs: &Definitions, case: &Window, active: Player) {
    let caster = active.opponent();
    let name = format!("{}-{active:?}", case.name);
    let objects = case
        .objects
        .iter()
        .map(|(card, role, zone)| {
            object(
                card,
                if *role == Role::Active {
                    active
                } else {
                    caster
                },
                *zone,
            )
        })
        .collect();
    let mut g = Fixture::with_source(
        defs,
        active,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "CARD11 printed pitch-color windows v1".into(),
            file: "fixtures/card11-pitch-color/windows.json".into(),
            method: name.clone(),
            license: "project".into(),
        },
    );
    let mut evidence = Evidence::default();
    let mut mountains = case.ids("Mountain", Role::Active, Battlefield).into_iter();
    let force = case.id(NEGATION, Role::Caster, Hand);
    let painter = case.ids(PAINTER, Role::Active, Hand);
    let mut painted = false;
    assert_hand_colors(case, &g, caster, painted);
    evidence.checkpoint(&g, "setup");
    if let [painter] = painter[..] {
        evidence.pay(
            &mut g,
            "painter",
            staged(
                Action::CastCreature {
                    spell: painter,
                    payment: [0, 0, 0, 2, 0, 0],
                },
                mountains
                    .by_ref()
                    .take(2)
                    .map(|id| use_mana(id.0, Mana::Red))
                    .collect(),
            ),
        );
        assert_hand_colors(case, &g, caster, painted);
        g.pair();
        painted = true;
        assert_hand_colors(case, &g, caster, painted);
        evidence.checkpoint(&g, "painter-resolved");
    }

    if case.remove_painter {
        let painter = only_public(&g, active, PAINTER, Battlefield);
        evidence.pay(
            &mut g,
            "removal",
            staged(
                cast(
                    case.id(DISENCHANT, Role::Active, Hand).0,
                    Target::Object(painter),
                    [2, 0, 0, 0, 0, 0],
                ),
                case.ids("Plains", Role::Active, Battlefield)
                    .into_iter()
                    .map(|id| use_mana(id.0, Mana::White))
                    .collect(),
            ),
        );
        let removal = g.top(active);
        g.pass();
        let candidates = [
            case.id(INTRUDER, Role::Caster, Hand),
            case.id(HEAT, Role::Caster, Hand),
        ];
        check_prompt(
            &g,
            &mut evidence,
            "removal-on-stack",
            caster,
            force,
            removal,
            &candidates,
        );
        evidence.checkpoint(&g, "removal-on-stack");
        g.pass();
        painted = false;
        assert_ne!(only_public(&g, active, PAINTER, Graveyard), painter);
        assert_hand_colors(case, &g, caster, painted);
        evidence.checkpoint(&g, "painter-left");
    }

    evidence.pay(
        &mut g,
        "bolt",
        staged(
            cast(
                case.id(BOLT, Role::Active, Hand).0,
                Target::Player(caster),
                RED,
            ),
            vec![use_mana(mountains.next().unwrap().0, Mana::Red)],
        ),
    );
    let bolt = g.top(active);
    g.pass();
    evidence.checkpoint(&g, "before-answer");
    let pitch_card = case
        .pitch
        .as_ref()
        .map(|card| case.id(card, Role::Caster, Hand));
    check_prompt(
        &g,
        &mut evidence,
        "before-answer",
        caster,
        force,
        bolt,
        pitch_card.as_slice(),
    );
    assert_hand_colors(case, &g, caster, painted);
    let revision = g.0.revision;

    let islands = case.ids("Island", Role::Caster, Battlefield);
    let choose = |card: Id| alternative(force.0, bolt, pitch(card.0));
    let mut invalid = vec![
        force,
        bolt,
        case.id(PITCH, Role::Active, Hand),
        case.id(PITCH, Role::Caster, Graveyard),
    ];
    for card in [INTRUDER, HEAT] {
        invalid.extend(case.ids(card, Role::Caster, Hand));
    }
    for card in invalid.into_iter().filter(|id| Some(*id) != pitch_card) {
        let before = g.0.inspect().unwrap();
        let snapshot = g.game().snapshot().clone();
        let count = decision_count(&g);
        // A staged mana action for the zero-mana alternative would be rejected
        // before reaching the hand-card validation we want to exercise.
        let action = choose(card);
        assert_eq!(
            g.0.submit(revision, caster, Response::Game(action.clone())),
            Err(Error::Payment.to_string()),
            "ineligible pitch {card:?} in {name}"
        );
        assert_eq!(g.game().snapshot(), &snapshot);
        assert_eq!(g.0.inspect().unwrap(), before);
        assert_eq!(g.0.revision, revision);
        assert_eq!(decision_count(&g), count);
        evidence.rejected_payments.push((revision, action));
    }

    let answer = if let Some(card) = pitch_card {
        choose(card)
    } else {
        staged(
            cast(force.0, Target::Object(bolt), THREE_BLUE),
            islands
                .iter()
                .map(|id| use_mana(id.0, Mana::Blue))
                .collect(),
        )
    };
    g.reject(active, revision, answer.clone());
    evidence.pay(&mut g, "answer", answer.clone());
    g.reject(caster, revision, answer);
    let force_stack = g.top(caster);
    assert_ne!(force_stack, force);
    for actor in [active, caster] {
        let view = g.view(actor);
        assert_eq!(view.stack[0].object, bolt);
        assert_eq!(
            view.stack[1].cost_choice,
            pitch_card.map(|card| CastCostChoice::Alternative {
                payment: pitch(card.0),
                life_paid: 0,
            })
        );
        if let Some(hand_id) = pitch_card {
            assert_no_private_id(&view, hand_id);
        }
    }
    if let Some(card) = &case.pitch {
        assert_ne!(Some(only_public(&g, caster, card, Exile)), pitch_card);
    }
    evidence.checkpoint(&g, "after-answer");

    g.pair();
    assert_ne!(only_public(&g, active, BOLT, Exile), bolt);
    assert_ne!(only_public(&g, caster, NEGATION, Graveyard), force_stack);
    for actor in [active, caster] {
        let view = g.view(actor);
        assert!(view.stack.is_empty());
        assert_eq!(view.state.life, [20; 2]);
        assert_eq!(view.mana, [[0; 6]; 2]);
        assert!(islands.iter().all(|id| {
            view.state
                .public_objects
                .iter()
                .any(|o| o.id == *id && o.tapped == pitch_card.is_none())
        }));
    }
    evidence.checkpoint(&g, "final");

    g.replay_to("CARD11_PITCH_COLOR_RECORDINGS");
    if let Some(dir) = std::env::var_os("CARD11_PITCH_COLOR_STEPS") {
        std::fs::write(
            std::path::PathBuf::from(dir).join(format!("{name}.json")),
            serde_json::to_vec_pretty(&evidence).unwrap(),
        )
        .unwrap();
    }
}

fn check_prompt(
    g: &Fixture<'_>,
    evidence: &mut Evidence,
    label: &'static str,
    caster: Player,
    force: Id,
    bolt: Id,
    candidates: &[Id],
) {
    let before = g.0.inspect().unwrap();
    let prompt = g.query_cast(caster, force);
    assert_eq!(g.0.inspect().unwrap(), before);
    assert_eq!(prompt.targets, [Target::Object(bolt)]);
    assert_eq!(prompt.available, [0; 6]);
    assert_eq!(
        prompt.cost,
        ManaCost {
            generic: 1,
            required: [0, 2, 0, 0, 0, 0],
            ..Default::default()
        }
    );
    assert_eq!(prompt.alternative_mana, ManaCost::default());
    assert_eq!(
        prompt.alternative,
        (!candidates.is_empty()).then(|| {
            AlternativePrompt::ExileCard {
                life: 0,
                candidates: candidates.to_vec(),
            }
        })
    );
    evidence.casts.insert(label, prompt);
}

fn assert_hand_colors(case: &Window, g: &Fixture<'_>, caster: Player, painted: bool) {
    let own = g.view(caster);
    let opponent = g.view(caster.opponent());
    for (card, base) in [
        (VISION, Some(Color::Blue)),
        (INTRUDER, None),
        (HEAT, Some(Color::Red)),
    ] {
        for id in case.ids(card, Role::Caster, Hand) {
            let expected = base
                .into_iter()
                .chain(painted.then_some(Color::Blue))
                .collect();
            assert_eq!(own.characteristics[&id].colors, expected);
            assert_no_private_id(&opponent, id);
        }
    }
}

fn only_public(g: &Fixture<'_>, owner: Player, card: &str, zone: Zone) -> Id {
    let ids = |viewer| {
        g.view(viewer)
            .state
            .public_objects
            .into_iter()
            .filter(|o| o.card == card && o.zone == zone && o.owner == owner)
            .map(|o| o.id)
            .collect::<Vec<_>>()
    };
    let result = ids(owner);
    assert_eq!(result, ids(owner.opponent()));
    let [id] = result[..] else {
        panic!("expected one {card} in {zone:?}");
    };
    id
}
