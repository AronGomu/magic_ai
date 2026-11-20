//! CARD11 printed Force of Negation choices through the ordinary Session.
use super::*;

const VEIL: &str = "Veil of Summer";
const NONBLUE_HAND: u64 = 5;
const BLUE_HAND: u64 = 4;
const OPPONENT_HAND: u64 = 11;
const NEGATION_ID: u64 = 3;
const PRINTED_PAYMENT: [u16; 6] = [0, 2, 0, 1, 0, 0];

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Payment {
    Mana,
    Pitch,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    payment: Payment,
    veil: bool,
}

#[test]
fn printed_negation_opponent_turn_windows() {
    let cases: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/card11/negation-windows.json"
    ))
    .unwrap();
    let defs = mtg_cards::turn_scenario_definitions();
    for case in cases {
        for active in [Player::One, Player::Two] {
            exercise(&defs, &case, active);
        }
    }
}

fn exercise(defs: &Definitions, case: &Window, active: Player) {
    let caster = active.opponent();
    let pitched = case.payment == Payment::Pitch;
    let name = format!("card11-{}-{active:?}", case.name);
    let mut g = Fixture::new(
        defs,
        &name,
        active,
        [20; 2],
        vec![
            object("Mountain", active, Battlefield),
            object(BOLT, active, Hand),
            object(NEGATION, caster, Hand),
            object(PITCH, caster, Hand),
            object("Mountain", caster, Hand),
            object("Island", caster, Battlefield),
            object("Island", caster, Battlefield),
            object("Mountain", caster, Battlefield),
            object("Forest", active, Battlefield),
            object(VEIL, active, Hand),
            object("Brainstorm", active, Hand),
            object("Island", active, Library),
        ],
    );
    let target = bolt(&mut g, active);
    if case.veil {
        g.act(staged(
            Action::CastSpell {
                spell: Id(10),
                payment: [0, 0, 0, 0, 1, 0],
            },
            vec![use_mana(9, Mana::Green)],
        ));
        g.pair();
        assert_eq!(public(&g.view(caster), VEIL, Graveyard), 1);
        assert_eq!(g.top(caster), target);
        assert_eq!(g.view(active).state.library_sizes[active.index()], 1);
    }
    g.pass();

    let revision = g.0.revision;
    let before = g.0.inspect().unwrap();
    let snapshot = g.game().snapshot().clone();
    let before_cast = g.view(caster);
    assert_eq!(before_cast.turn.as_ref().unwrap().active, active);
    assert_eq!(
        before_cast.uncounterable_players.contains(&active),
        case.veil
    );
    assert_no_private_id(&g.view(active), Id(BLUE_HAND));
    assert_no_private_id(&before_cast, Id(OPPONENT_HAND));
    let prompt = g.query_cast(caster, Id(NEGATION_ID));
    let printed_cost = ManaCost {
        generic: 1,
        required: [0, 2, 0, 0, 0, 0],
        ..Default::default()
    };
    assert_eq!(prompt.cost, printed_cost);
    assert_eq!(prompt.available, [0; 6]);
    assert!(!prompt.mana_payable);
    assert_eq!(prompt.targets, [Target::Object(target)]);
    assert_eq!(prompt.alternative_mana, ManaCost::default());
    assert_eq!(
        prompt.alternative,
        Some(AlternativePrompt::ExileCard {
            life: 0,
            candidates: vec![Id(BLUE_HAND)],
        })
    );

    let normal = cast(NEGATION_ID, Target::Object(target), PRINTED_PAYMENT);
    let abilities = vec![
        use_mana(6, Mana::Blue),
        use_mana(7, Mana::Blue),
        use_mana(8, Mana::Red),
    ];
    let funding_query = Query::ManaPayment {
        action: Box::new(normal.clone()),
        abilities: abilities.clone(),
    };
    assert!(
        g.0.query_for_payment(revision, active, funding_query.clone(), true)
            .is_err()
    );
    let Prompt::ManaPayment(funding) =
        g.0.query_for_payment(revision, caster, funding_query, true)
            .unwrap()
    else {
        panic!("expected staged printed Negation cost");
    };
    assert_eq!(funding.actor, caster);
    assert_eq!(funding.cost, printed_cost);
    assert_eq!(funding.available, PRINTED_PAYMENT);
    assert_eq!(g.0.inspect().unwrap(), before);
    assert_eq!(g.game().snapshot(), &snapshot);
    export_choices(&name, &g, prompt, funding);

    let pitch_cast = |id| alternative(NEGATION_ID, target, pitch(id));
    for illegal in [NEGATION_ID, NONBLUE_HAND, OPPONENT_HAND] {
        g.reject(caster, revision, pitch_cast(illegal));
    }
    g.reject(caster, revision, normal.clone());
    g.reject(
        caster,
        revision,
        staged(
            cast(NEGATION_ID, Target::Object(target), [0, 3, 0, 0, 0, 0]),
            abilities.clone(),
        ),
    );
    let action = if pitched {
        pitch_cast(BLUE_HAND)
    } else {
        staged(normal, abilities)
    };
    g.reject(active, revision, action.clone());
    g.act(action.clone());
    g.reject(caster, revision, action);
    let after_cast = g.view(caster);
    assert_eq!(after_cast.stack.len(), 2);
    assert_eq!(after_cast.stack[0].object, target);
    let negation = &after_cast.stack[1];
    assert_eq!(negation.controller, caster);
    assert!(
        matches!(negation.kind, SpellKind::Targeted { target: Target::Object(id), .. } if id == target)
    );
    assert_eq!(
        negation.cost_choice,
        pitched.then(|| CastCostChoice::Alternative {
            payment: pitch(BLUE_HAND),
            life_paid: 0,
        })
    );
    assert_cost_committed(&g, caster, pitched);
    let exiled_pitch = after_cast
        .state
        .public_objects
        .iter()
        .find(|card| card.card == PITCH && card.zone == Exile)
        .map(|card| card.id);

    g.pair();
    let after_negation = g.view(caster);
    assert!(after_negation.resolving.is_none());
    assert_eq!(public(&after_negation, NEGATION, Graveyard), 1);
    assert_eq!(
        public(&after_negation, BOLT, Exile),
        usize::from(!case.veil)
    );
    assert_eq!(public(&after_negation, BOLT, Graveyard), 0);
    assert_eq!(after_negation.state.life, [20; 2]);
    if case.veil {
        assert_eq!(after_negation.stack.len(), 1);
        assert_eq!(after_negation.stack[0].object, target);
        g.pair();
    }
    let final_view = g.view(caster);
    assert!(final_view.stack.is_empty());
    assert_eq!(
        final_view.state.life[caster.index()],
        if case.veil { 17 } else { 20 }
    );
    assert_eq!(public(&final_view, BOLT, Graveyard), usize::from(case.veil));
    assert_eq!(public(&final_view, BOLT, Exile), usize::from(!case.veil));
    if let Some(id) = exiled_pitch {
        assert!(
            final_view
                .state
                .public_objects
                .iter()
                .any(|card| card.id == id && card.zone == Exile)
        );
    }
    g.replay_to("CARD11_EVIDENCE_DIR");
}

fn assert_cost_committed(g: &Fixture<'_>, caster: Player, pitched: bool) {
    for observer in [caster, caster.opponent()] {
        let view = g.view(observer);
        assert_eq!(view.state.life, [20; 2]);
        assert_eq!(view.mana, [[0; 6]; 2]);
        for source in 6..=8 {
            assert!(view.state.public_objects.iter().any(|card| {
                card.id == Id(source) && card.zone == Battlefield && card.tapped != pitched
            }));
        }
        assert_eq!(public(&view, PITCH, Exile), usize::from(pitched));
        if pitched {
            let exiled = view
                .state
                .public_objects
                .iter()
                .find(|card| card.card == PITCH)
                .unwrap();
            assert_eq!((exiled.zone, exiled.owner), (Exile, caster));
            assert_ne!(exiled.id, Id(BLUE_HAND));
            assert_no_private_id(&view, Id(BLUE_HAND));
        } else if observer == caster {
            assert!(
                view.state
                    .own_hand
                    .iter()
                    .any(|card| card.id == Id(BLUE_HAND))
            );
        } else {
            assert_no_private_id(&view, Id(BLUE_HAND));
        }
    }
}

fn export_choices(name: &str, g: &Fixture<'_>, cast: CastPrompt, funding: ManaPaymentPrompt) {
    if let Some(dir) = std::env::var_os("CARD11_CHOICES_DIR") {
        let index = g.0.game.as_ref().unwrap().log.len();
        let choices = serde_json::json!({ "checkpoint": index, "cast": cast, "funding": funding });
        let path = std::path::PathBuf::from(dir).join(format!("{name}.json"));
        std::fs::write(path, serde_json::to_vec_pretty(&choices).unwrap()).unwrap();
    }
}
