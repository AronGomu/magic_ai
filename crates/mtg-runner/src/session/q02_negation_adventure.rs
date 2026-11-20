//! Printed Adventure resolution and countering through ordinary Session actions.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

const KNIGHT: &str = "Foulmire Knight";
const INSIGHT: &str = "Profane Insight";
const BLACK: [u16; 6] = [0, 0, 1, 0, 0, 0];
const INSIGHT_MANA: [u16; 6] = [0, 0, 3, 0, 0, 0];

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Role {
    Active,
    Responder,
}

#[derive(Deserialize)]
struct Spec {
    objects: Vec<(String, Role, Zone)>,
    windows: Vec<Window>,
}

#[derive(Deserialize)]
struct Window {
    name: String,
    countered: bool,
}

#[derive(Default, Serialize)]
struct Evidence {
    checkpoints: BTreeMap<&'static str, usize>,
    exile_cast_choices: [bool; 2],
    rejected: Vec<(usize, Action, String)>,
}

impl Evidence {
    fn point(&mut self, g: &Fixture<'_>, label: &'static str) {
        assert!(self.checkpoints.insert(label, decision_count(g)).is_none());
    }

    fn reject(&mut self, g: &mut Fixture<'_>, action: Action, error: Error) {
        let actor = g.game().decision_actor().unwrap();
        let revision = g.0.revision;
        let checkpoint = decision_count(g);
        let before = g.0.inspect().unwrap();
        let snapshot = g.game().snapshot().clone();
        let error = error.to_string();
        assert_eq!(
            g.0.submit(revision, actor, Response::Game(action.clone())),
            Err(error.clone())
        );
        assert_eq!(g.0.inspect().unwrap(), before);
        assert_eq!(g.game().snapshot(), &snapshot);
        assert_eq!(decision_count(g), checkpoint);
        self.rejected.push((checkpoint, action, error));
    }
}

fn decision_count(g: &Fixture<'_>) -> usize {
    g.0.game.as_ref().unwrap().log.len()
}

fn spec() -> Spec {
    serde_json::from_str(include_str!(
        "../../../../fixtures/card11-adventure/windows.json"
    ))
    .unwrap()
}

fn setup(spec: &Spec, active: Player) -> Vec<SetupObject> {
    spec.objects
        .iter()
        .map(|(card, role, zone)| {
            let owner = match role {
                Role::Active => active,
                Role::Responder => active.opponent(),
            };
            object(card, owner, *zone)
        })
        .collect()
}

fn by_name(view: &View, name: &str, zone: Zone) -> Id {
    view.state
        .public_objects
        .iter()
        .chain(&view.state.own_hand)
        .find(|o| o.card == name && o.zone == zone)
        .unwrap_or_else(|| panic!("expected {name} in {zone:?}"))
        .id
}

fn cast_prompt(
    g: &Fixture<'_>,
    actor: Player,
    query: Query,
    staged: bool,
) -> Result<Prompt, String> {
    g.0.query_for_payment(g.0.revision, actor, query, staged)
}

fn staged_priority(g: &Fixture<'_>, actor: Player) -> PriorityPrompt {
    let Some(Prompt::Priority(prompt)) = g.0.observe_for_payment(actor, true).unwrap().prompt
    else {
        panic!("expected priority for {actor:?}");
    };
    prompt
}

fn swamps(g: &Fixture<'_>, actor: Player) -> Vec<Id> {
    g.view(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| o.card == "Swamp" && o.controller == actor && !o.tapped)
        .map(|o| o.id)
        .collect()
}

fn cast_spell(spell: Id, payment: [u16; 6]) -> Action {
    Action::CastSpell { spell, payment }
}

fn cast_knight(spell: Id, payment: [u16; 6]) -> Action {
    Action::CastCreature { spell, payment }
}

fn assert_characteristics(
    view: &View,
    card: Id,
    name: &str,
    card_type: CardType,
    subtypes: &[&str],
    mana_value: u32,
) {
    let current = &view.characteristics[&card];
    assert_eq!(current.name, name);
    assert_eq!(current.types, BTreeSet::from([card_type]));
    assert_eq!(current.colors, BTreeSet::from([Color::Black]));
    assert_eq!(
        current.subtypes,
        subtypes.iter().map(|s| (*s).to_owned()).collect()
    );
    assert_eq!(view.mana_values[&card], mana_value);
}

#[test]
fn printed_adventure_resolution_grants_the_creature_cast_force_does_not() {
    let spec = spec();
    let defs = mtg_cards::negation_adventure_definitions();
    assert_eq!(defs.adventure(KNIGHT), Some(INSIGHT));
    assert!(!mtg_cards::turn_scenario_definitions().contains_key(KNIGHT));
    for window in &spec.windows {
        for active in [Player::One, Player::Two] {
            exercise(&spec, &defs, window, active);
        }
    }
}

fn exercise(spec: &Spec, defs: &Definitions, window: &Window, active: Player) {
    let responder = active.opponent();
    let name = format!("{}-{active:?}", window.name);
    let mut g = Fixture::with_source(
        defs,
        active,
        [20; 2],
        setup(spec, active),
        rules::Source {
            engine: "project-original".into(),
            revision: "CARD11 printed Adventure v1".into(),
            file: "fixtures/card11-adventure/windows.json".into(),
            method: name.clone(),
            license: "project".into(),
        },
    );
    let mut evidence = Evidence::default();
    let hand = by_name(&g.view(active), KNIGHT, Hand);
    let force = by_name(&g.view(responder), NEGATION, Hand);
    let pitch_card = by_name(&g.view(responder), PITCH, Hand);
    assert_characteristics(
        &g.view(active),
        hand,
        KNIGHT,
        CardType::Creature,
        &["Knight", "Zombie"],
        1,
    );
    assert!(!g.view(responder).characteristics.contains_key(&hand));
    let prompt = staged_priority(&g, active);
    assert!(prompt.creature_spells.contains(&hand));
    assert_eq!(
        prompt.adventure_spells.get(&hand).map(String::as_str),
        Some(INSIGHT)
    );
    assert!(cast_prompt(&g, responder, Query::SpellCast(hand), true).is_err());
    evidence.point(&g, "setup");

    let untapped = swamps(&g, active);
    for &source in &untapped[..3] {
        g.act(Action::TapForMana { source });
    }
    let Prompt::SpellCast(announcement) =
        cast_prompt(&g, active, Query::SpellCast(hand), false).unwrap()
    else {
        panic!("expected Adventure cast");
    };
    assert_eq!(announcement.adventure.as_deref(), Some(INSIGHT));
    assert_eq!(announcement.cost.required, BLACK);
    assert_eq!(announcement.cost.generic, 2);
    evidence.point(&g, "adventure-funded");
    evidence.reject(&mut g, cast_spell(hand, BLACK), Error::Payment);
    g.act(cast_spell(hand, INSIGHT_MANA));
    let adventure = g.top(active);
    assert_ne!(hand, adventure);
    let faces = g.game().object_faces(adventure).unwrap();
    assert_eq!(
        (faces.original, faces.underlying, faces.effective),
        (KNIGHT, KNIGHT, INSIGHT)
    );
    assert!(!faces.is_back_face_up());
    assert_eq!(faces.mana_cost(defs), defs[INSIGHT].mana_cost());
    for viewer in [active, responder] {
        let view = g.view(viewer);
        assert_characteristics(
            &view,
            adventure,
            INSIGHT,
            CardType::Instant,
            &["Adventure"],
            3,
        );
        assert_eq!(view.adventure_fronts, [(adventure, KNIGHT.into())].into());
        assert!(view.transformed_fronts.is_empty());
        assert!(view.adventure_permissions.is_empty());
    }
    g.pass();
    let response = g.query_cast(responder, force);
    assert_eq!(response.targets, vec![Target::Object(adventure)]);
    assert_eq!(
        response.alternative,
        Some(AlternativePrompt::ExileCard {
            life: 0,
            candidates: vec![pitch_card],
        })
    );
    evidence.point(&g, "adventure-on-stack");

    if window.countered {
        g.act(alternative(force.0, adventure, pitch(pitch_card.0)));
        let view = g.view(responder);
        assert_eq!(
            view.stack[1].cost_choice,
            Some(CastCostChoice::Alternative {
                payment: AlternativePayment::ExileCard { card: pitch_card },
                life_paid: 0,
            })
        );
        assert_ne!(by_name(&view, PITCH, Exile), pitch_card);
        evidence.point(&g, "force-on-stack");
    }
    // Priority has already passed to the responder in the control window.
    if window.countered {
        g.pair();
    } else {
        g.pass();
    }
    let exiled = by_name(&g.view(active), KNIGHT, Exile);
    assert_ne!(exiled, adventure);
    assert!(g.game().object_faces(hand).is_none());
    assert!(g.game().object_faces(adventure).is_none());
    for viewer in [active, responder] {
        let view = g.view(viewer);
        assert_characteristics(
            &view,
            exiled,
            KNIGHT,
            CardType::Creature,
            &["Knight", "Zombie"],
            1,
        );
        assert!(view.stack.is_empty() && view.adventure_fronts.is_empty());
        assert!(view.exile_play_permissions.is_empty());
        if window.countered {
            assert!(view.adventure_permissions.is_empty());
            assert_eq!(view.state.life, [20, 20]);
            assert_eq!(view.state.library_sizes[active.index()], 1);
            by_name(&view, NEGATION, Graveyard);
        } else {
            assert_eq!(view.adventure_permissions, [(exiled, active)].into());
            assert_eq!(view.state.life[active.index()], 19);
            assert_eq!(view.state.life[responder.index()], 20);
            assert_eq!(view.state.library_sizes[active.index()], 0);
        }
    }
    assert_eq!(
        g.view(active).state.own_hand.len(),
        usize::from(!window.countered)
    );
    assert_eq!(swamps(&g, active).len(), 3);
    let priority = staged_priority(&g, active);
    let normal = cast_prompt(&g, active, Query::CreatureCast(exiled), true);
    let adventure_again = cast_prompt(&g, active, Query::SpellCast(exiled), true);
    evidence.exile_cast_choices = [normal.is_ok(), adventure_again.is_ok()];
    assert_eq!(evidence.exile_cast_choices, [!window.countered, false]);
    assert_eq!(
        priority.creature_spells.contains(&exiled),
        !window.countered
    );
    assert!(!priority.untargeted_spells.contains(&exiled));
    evidence.point(&g, "adventure-departed");
    evidence.reject(
        &mut g,
        cast_spell(exiled, INSIGHT_MANA),
        Error::IllegalObject,
    );
    evidence.reject(&mut g, cast_knight(hand, BLACK), Error::Object);
    evidence.reject(&mut g, cast_knight(adventure, BLACK), Error::Object);

    if window.countered {
        let source = untapped[3];
        let action = staged(
            cast_knight(exiled, BLACK),
            vec![use_mana(source.0, Mana::Black)],
        );
        evidence.reject(&mut g, action, Error::IllegalObject);
    } else {
        let Prompt::CreatureCast(normal) = normal.unwrap() else {
            panic!("expected a normal creature cast");
        };
        assert_eq!(normal.cost.required, BLACK);
        assert_eq!(normal.cost.generic, 0);
        g.reject(responder, g.0.revision, cast_knight(exiled, BLACK));
        evidence.reject(&mut g, cast_knight(exiled, [0; 6]), Error::Payment);
        g.act(staged(
            cast_knight(exiled, BLACK),
            vec![use_mana(untapped[3].0, Mana::Black)],
        ));
        let knight_spell = g.top(active);
        assert_ne!(knight_spell, exiled);
        g.pass();
        assert!(g.query_cast(responder, force).targets.is_empty());
        evidence.reject(
            &mut g,
            alternative(force.0, knight_spell, pitch(pitch_card.0)),
            Error::Target,
        );
        for viewer in [active, responder] {
            let view = g.view(viewer);
            assert_characteristics(
                &view,
                knight_spell,
                KNIGHT,
                CardType::Creature,
                &["Knight", "Zombie"],
                1,
            );
            assert!(view.adventure_permissions.is_empty());
        }
        evidence.point(&g, "knight-on-stack");
        g.pass();
        let permanent = by_name(&g.view(active), KNIGHT, Battlefield);
        assert_ne!(permanent, knight_spell);
        let view = g.view(active);
        assert_eq!(view.characteristics[&permanent].stats, Some((1, 1)));
        assert!(
            view.characteristics[&permanent]
                .abilities
                .contains("Deathtouch")
        );
    }
    evidence.point(&g, "final");
    if let Some(dir) = std::env::var_os("CARD11_ADVENTURE_STEPS") {
        let path = std::path::PathBuf::from(dir).join(format!("{name}.json"));
        std::fs::write(path, serde_json::to_vec(&evidence).unwrap()).unwrap();
    }
    g.replay_to("CARD11_ADVENTURE_RECORDINGS");
}
