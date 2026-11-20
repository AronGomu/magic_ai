//! CARD07 authored Daze resolution windows, driven through a Session.
use super::*;

const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const GREEN: [u16; 6] = [0, 0, 0, 0, 1, 0];
const DOUBLE_BLUE: [u16; 6] = [0, 2, 0, 0, 0, 0];
const VEIL: &str = "Veil of Summer";
const COUNTER: &str = "Counterspell";

const DAZE_ID: u64 = 3;
const RETURN_LAND: u64 = 4;
const NON_ISLAND: u64 = 5;
const TAX_SOURCE: u64 = 6;
const RESPONSE: u64 = 7;
const RESPONSE_SOURCE: u64 = 8;

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
enum Interference {
    Veil,
    CounterTarget,
    CounterDaze,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    land: String,
    response: Option<Interference>,
    pay: Option<bool>,
}

#[test]
fn tapped_dual_return_and_daze_tax_windows() {
    let cases: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/card07/daze-windows.json"
    ))
    .unwrap();
    let defs = mtg_cards::turn_scenario_definitions();
    for case in cases {
        for payer in [Player::One, Player::Two] {
            exercise(&defs, &case, payer);
        }
    }
}

fn exercise(defs: &Definitions, case: &Window, payer: Player) {
    let caster = payer.opponent();
    let mut objects = vec![
        object("Mountain", payer, Battlefield),
        object(BOLT, payer, Hand),
        object(DAZE, caster, Hand),
        object(&case.land, caster, Battlefield),
        object("Mountain", caster, Battlefield),
        object("Island", payer, Battlefield),
    ];
    match case.response {
        None => {}
        Some(Interference::Veil) => objects.extend([
            object(VEIL, payer, Hand),
            object("Forest", payer, Battlefield),
            object(PITCH, payer, Library),
        ]),
        Some(Interference::CounterTarget | Interference::CounterDaze) => objects.extend([
            object(COUNTER, payer, Hand),
            object("Volcanic Island", payer, Battlefield),
            object("Volcanic Island", payer, Battlefield),
        ]),
    }
    let mut g = Fixture::with_source(
        defs,
        payer,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "CARD07 Daze windows v1".into(),
            file: file!().into(),
            method: format!("card07-{}-{payer:?}", case.name),
            license: "project".into(),
        },
    );
    let target = bolt(&mut g, payer);
    g.pass();
    tap(&mut g, RETURN_LAND, Mana::Blue);
    let prompt = g.query_cast(caster, Id(DAZE_ID));
    assert_eq!(prompt.targets, [Target::Object(target)]);
    assert_eq!(
        prompt.alternative,
        Some(AlternativePrompt::ReturnLand {
            candidates: vec![Id(RETURN_LAND)]
        })
    );
    let return_to_cast = |land| {
        alternative(
            DAZE_ID,
            target,
            AlternativePayment::ReturnLand { land: Id(land) },
        )
    };
    for illegal in [NON_ISLAND, TAX_SOURCE] {
        g.reject(caster, g.0.revision, return_to_cast(illegal));
    }
    g.act(return_to_cast(RETURN_LAND));
    let daze = g.top(caster);
    let returned = g
        .view(caster)
        .state
        .own_hand
        .into_iter()
        .find(|card| card.card == case.land)
        .unwrap()
        .id;
    assert_ne!(returned, Id(RETURN_LAND));
    assert_no_private_id(&g.view(payer), returned);
    assert_eq!(g.view(caster).mana[caster.index()], BLUE);

    if let Some(response) = &case.response {
        g.pass();
        let action = match response {
            Interference::Veil => staged(
                Action::CastSpell {
                    spell: Id(RESPONSE),
                    payment: GREEN,
                },
                vec![use_mana(RESPONSE_SOURCE, Mana::Green)],
            ),
            Interference::CounterTarget | Interference::CounterDaze => {
                let countered = if *response == Interference::CounterTarget {
                    target
                } else {
                    daze
                };
                staged(
                    cast(RESPONSE, Target::Object(countered), DOUBLE_BLUE),
                    vec![
                        use_mana(RESPONSE_SOURCE, Mana::Blue),
                        use_mana(RESPONSE_SOURCE + 1, Mana::Blue),
                    ],
                )
            }
        };
        g.act(action);
        g.pair();
        if *response == Interference::Veil {
            assert!(g.view(caster).uncounterable_players.contains(&payer));
            assert_eq!(g.view(payer).state.own_hand[0].card, PITCH);
        }
    }
    if case.response != Some(Interference::CounterDaze) {
        g.pair();
    }

    if let Some(pay) = case.pay {
        resolve_tax(&mut g, payer, target, pay);
    } else {
        assert!(g.view(payer).resolving.is_none());
    }
    let survives = case.pay == Some(true)
        || matches!(
            case.response,
            Some(Interference::Veil | Interference::CounterDaze)
        );
    let after = g.view(payer);
    assert_eq!(public(&after, DAZE, Graveyard), 1);
    assert_eq!(
        after.stack.iter().map(|s| s.object).collect::<Vec<_>>(),
        if survives { vec![target] } else { vec![] }
    );
    assert_eq!(public(&after, BOLT, Graveyard), usize::from(!survives));
    assert_eq!(after.mana[caster.index()], BLUE);
    assert_eq!(g.view(caster).state.own_hand[0].id, returned);
    assert_no_private_id(&after, returned);
    if survives {
        g.pair();
    }
    let final_view = g.view(payer);
    assert_eq!(public(&final_view, BOLT, Graveyard), 1);
    assert_eq!(
        final_view.state.life[caster.index()],
        if survives { 17 } else { 20 }
    );
    g.replay_to("CARD07_DAZE_EVIDENCE_DIR");
}

fn resolve_tax(g: &mut Fixture<'_>, payer: Player, target: Id, pay: bool) {
    let caster = payer.opponent();
    let frame = g.0.observe(payer).unwrap();
    let Some(Prompt::Resolution(ResolutionPrompt::PayMana {
        actor,
        cost,
        target: taxed,
        mana_sources,
        ..
    })) = frame.prompt
    else {
        panic!("expected Daze's payer-side tax");
    };
    assert_eq!((actor, taxed), (payer, target));
    assert_eq!(
        cost,
        ManaCost {
            generic: 1,
            ..Default::default()
        }
    );
    assert_eq!(mana_sources.len(), 1);
    assert_eq!(mana_sources[0].source, Id(TAX_SOURCE));
    assert_eq!(mana_sources[0].choices, [Mana::Blue]);
    assert!(g.0.observe(caster).unwrap().prompt.is_none());

    let payment = Action::Resolve {
        choice: ResolutionChoice::PayMana {
            payment: Some(BLUE),
        },
    };
    let funded = staged(payment.clone(), vec![use_mana(TAX_SOURCE, Mana::Blue)]);
    g.reject(caster, frame.revision, funded.clone());
    g.reject(payer, frame.revision, payment);
    g.reject(
        payer,
        frame.revision,
        staged(
            Action::Resolve {
                choice: ResolutionChoice::PayMana {
                    payment: Some([0; 6]),
                },
            },
            vec![use_mana(TAX_SOURCE, Mana::Blue)],
        ),
    );
    g.reject(
        payer,
        frame.revision,
        staged(
            Action::Resolve {
                choice: ResolutionChoice::PayMana { payment: Some(RED) },
            },
            vec![use_mana(NON_ISLAND, Mana::Red)],
        ),
    );
    g.act(if pay {
        funded
    } else {
        Action::Resolve {
            choice: ResolutionChoice::PayMana { payment: None },
        }
    });
    let after = g.view(payer);
    let source = after
        .state
        .public_objects
        .iter()
        .find(|o| o.id == Id(TAX_SOURCE))
        .unwrap();
    assert_eq!(source.tapped, pay);
    assert_eq!(after.mana[payer.index()], [0; 6]);
}

#[test]
fn consign_can_target_the_colorless_spell_but_not_daze() {
    const ORB: &str = "Torpor Orb";
    const CONSIGN: &str = "Consign to Memory";
    let defs = mtg_cards::turn_scenario_definitions();
    for payer in [Player::One, Player::Two] {
        let caster = payer.opponent();
        let mut g = Fixture::new(
            &defs,
            &format!("card07-consign-color-{payer:?}"),
            payer,
            [20; 2],
            vec![
                object(ORB, payer, Hand),
                object("Island", payer, Battlefield),
                object(DAZE, caster, Hand),
                object("Volcanic Island", caster, Battlefield),
                object(CONSIGN, payer, Hand),
                object("Island", payer, Battlefield),
                object("Island", payer, Battlefield),
            ],
        );
        g.act(staged(
            Action::CastSpell {
                spell: Id(1),
                payment: DOUBLE_BLUE,
            },
            vec![use_mana(2, Mana::Blue), use_mana(6, Mana::Blue)],
        ));
        let orb = g.top(payer);
        g.pass();
        g.act(alternative(
            DAZE_ID,
            orb,
            AlternativePayment::ReturnLand {
                land: Id(RETURN_LAND),
            },
        ));
        let daze = g.top(caster);
        g.pass();

        assert_eq!(g.query_cast(payer, Id(5)).targets, [Target::Object(orb)]);
        let consign = |target| {
            staged(
                cast(5, Target::Object(target), BLUE),
                vec![use_mana(7, Mana::Blue)],
            )
        };
        g.reject(payer, g.0.revision, consign(daze));
        g.act(consign(orb));
        g.pair();
        assert_eq!(g.view(payer).stack.len(), 1);
        assert_eq!(g.top(caster), daze);
        g.pair();

        let view = g.view(payer);
        assert!(view.stack.is_empty());
        assert!(view.resolving.is_none());
        for card in [ORB, DAZE, CONSIGN] {
            assert_eq!(public(&view, card, Graveyard), 1);
        }
        assert_eq!(g.view(caster).state.own_hand[0].card, "Volcanic Island");
        g.replay_to("CARD07_CONSIGN_EVIDENCE_DIR");
    }
}
