//! Both Oracle abilities through the same Session queries and actions as ordinary play.
use super::*;
use serde_json::json;
use std::path::Path;

const SPHERE: &str = "Damping Sphere";
const TOMB: &str = "Ancient Tomb";
const RING: &str = "Sol Ring";
const MOUNTAIN: &str = "Mountain";
const ISLAND: &str = "Island";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const WINDOWS: &str = "fixtures/damping-sphere/windows.json";

#[derive(Deserialize)]
struct Window {
    name: String,
    copies: u16,
}

fn case<'a>(
    defs: &'a Definitions,
    actor: Player,
    name: &str,
    path: &str,
    objects: Vec<SetupObject>,
) -> Fixture<'a> {
    Fixture::with_source(
        defs,
        actor,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Damping Sphere windows v1".into(),
            file: path.into(),
            method: format!("{name}-{actor:?}"),
            license: "project".into(),
        },
    )
}

fn ids(g: &Fixture<'_>, owner: Player, zone: Zone, card: &str) -> Vec<Id> {
    let view = g.view(owner);
    view.state
        .own_hand
        .iter()
        .chain(&view.state.public_objects)
        .filter(|o| o.owner == owner && o.zone == zone && o.card == card)
        .map(|o| o.id)
        .collect()
}

fn first(g: &Fixture<'_>, owner: Player, zone: Zone, card: &str) -> Id {
    ids(g, owner, zone, card)[0]
}

fn count(g: &Fixture<'_>, actor: Player) -> u32 {
    let [one, two] = SEATS.map(|seat| g.view(seat).turn.unwrap().spells_cast[actor.index()]);
    assert_eq!(one, two);
    one
}

fn query(g: &Fixture<'_>, actor: Player, action: Query) -> Prompt {
    g.0.query_for_payment(g.0.revision, actor, action, true)
        .unwrap()
}

fn mana(g: &Fixture<'_>, actor: Player, source: Id) -> ManaPrompt {
    let Prompt::Mana(prompt) = query(g, actor, Query::Mana(source)) else {
        panic!("expected a mana activation");
    };
    prompt
}

fn preview(g: &Fixture<'_>, actor: Player, action: &Action, uses: &[ManaUse]) -> ManaPaymentPrompt {
    let before = g.game().snapshot().clone();
    let Prompt::ManaPayment(prompt) = query(
        g,
        actor,
        Query::ManaPayment {
            action: Box::new(action.clone()),
            abilities: uses.to_vec(),
        },
    ) else {
        panic!("expected a staged mana payment");
    };
    assert_eq!(g.game().snapshot(), &before);
    prompt
}

fn export(dir: &str, name: &str, bytes: &[u8]) {
    if let Some(path) = std::env::var_os(dir) {
        std::fs::write(Path::new(&path).join(format!("{name}.json")), bytes).unwrap();
    }
}

fn replay(g: &Fixture<'_>) -> String {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let recording = active.log.finish_prepared(&active.game, defs).unwrap();
    let bytes = serde_json::to_vec(&recording).unwrap();
    rules::verify(&serde_json::from_slice(&bytes).unwrap(), defs).unwrap();
    assert_eq!(rules::execute(&recording.case, defs).unwrap(), recording);
    assert_eq!(
        recording.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| g.view(seat))
    );
    export("DAMPING_SPHERE_RECORDINGS", &recording.case.name, &bytes);
    recording.case.name
}

fn tap_checkpoint(g: &Fixture<'_>, actor: Player, source: Id) -> serde_json::Value {
    let view = g.view(actor);
    json!({
        "red": view.mana[actor.index()][Mana::Red.index()],
        "colorless": view.mana[actor.index()][Mana::Colorless.index()],
        "life": view.state.life[actor.index()],
        "tapped": view.state.public_objects.iter().find(|o| o.id == source).unwrap().tapped,
        "stack_size": view.stack.len(),
    })
}

#[test]
fn printed_sphere_tax_and_mana_windows_in_both_seats() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // The native windows use Sol Ring as a nonland two-mana control.
    defs.insert(
        RING.into(),
        Definition::Artifact {
            cost: ManaCost {
                generic: 1,
                ..Default::default()
            },
            mana_ability: Some(ManaAbility {
                choices: vec![Mana::Colorless],
                amount: 2,
                damage_controller: 0,
                cost: ManaActivationCost::Tap,
            }),
            enter_triggers: vec![],
            static_abilities: Default::default(),
            ability: None,
        },
    );
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/damping-sphere/windows.json"
    ))
    .unwrap();
    for window in windows {
        for a in SEATS {
            let b = a.opponent();
            let mut objects = vec![
                object(TOMB, a, Battlefield),
                object(RING, a, Battlefield),
                object(ISLAND, a, Library),
                object(ISLAND, b, Library),
            ];
            objects.extend((0..8).map(|_| object(MOUNTAIN, a, Battlefield)));
            objects.extend((0..4).map(|_| object(BOLT, a, Hand)));
            objects.extend(
                (0..window.copies).map(|i| object(SPHERE, if i == 0 { b } else { a }, Battlefield)),
            );
            let mut g = case(&defs, a, &window.name, WINDOWS, objects);
            let tomb = first(&g, a, Battlefield, TOMB);
            let ring = first(&g, a, Battlefield, RING);
            let mountains = ids(&g, a, Battlefield, MOUNTAIN);
            let tomb_amount = if window.copies == 0 { 2 } else { 1 };
            let tomb_prompt = mana(&g, a, tomb);
            assert_eq!(tomb_prompt.choices, [Mana::Colorless]);
            assert_eq!(tomb_prompt.amount, tomb_amount);
            assert_eq!(tomb_prompt.damage_controller, 2);
            assert!(g.0.query(g.0.revision, b, Query::Mana(tomb)).is_err());
            g.reject(
                a,
                g.0.revision,
                Action::TapLand {
                    source: tomb,
                    mana: Mana::Red,
                },
            );
            tap(&mut g, tomb.0, Mana::Colorless);
            let after_tomb = tap_checkpoint(&g, a, tomb);
            assert_eq!(
                after_tomb,
                json!({"red":0,"colorless":tomb_amount,"life":18,"tapped":true,"stack_size":0})
            );
            assert_eq!(mana(&g, a, ring).amount, 2);
            tap(&mut g, ring.0, Mana::Colorless);
            let after_artifact = tap_checkpoint(&g, a, ring);
            assert_eq!(after_artifact["colorless"], tomb_amount + 2);
            assert_eq!(mana(&g, a, mountains[0]).choices, [Mana::Red]);
            tap(&mut g, mountains[0].0, Mana::Red);
            let after_mountain = tap_checkpoint(&g, a, mountains[0]);
            assert_eq!(after_mountain["red"], 1);
            assert_eq!(count(&g, a), 0);

            let mut paid = Vec::new();
            let mut available_mountains = mountains[1..].iter().copied();
            let bolts = ids(&g, a, Hand, BOLT);
            assert_no_private_id(&g.view(b), bolts[3]);
            for (prior, spell) in (0u16..3).zip(bolts.iter().copied()) {
                let cost = g.query_cast(a, spell).cost;
                assert_eq!(cost.generic, prior * window.copies);
                assert_eq!(cost.required, RED);
                let action = cast(spell.0, Target::Player(b), [0; 6]);
                let pool = g.view(a).mana[a.index()];
                let red_needed = (1 + cost.generic.saturating_sub(pool[Mana::Colorless.index()]))
                    .saturating_sub(pool[Mana::Red.index()]);
                let uses: Vec<_> = available_mountains
                    .by_ref()
                    .take(usize::from(red_needed))
                    .map(|source| use_mana(source.0, Mana::Red))
                    .collect();
                let prompt = preview(&g, a, &action, &uses);
                assert_eq!(prompt.cost, cost);
                let allocation = cost.mana_payment(prompt.available).unwrap();
                if cost.generic > 0 {
                    g.reject(
                        a,
                        g.0.revision,
                        staged(
                            action.clone().with_mana_allocation(RED).unwrap(),
                            uses.clone(),
                        ),
                    );
                    assert_eq!(count(&g, a), u32::from(prior));
                }
                let spent = allocation.iter().sum::<u16>();
                g.act(staged(
                    action.with_mana_allocation(allocation).unwrap(),
                    uses,
                ));
                let view = g.view(a);
                assert_eq!(view.mana_values[&g.top(a)], 1);
                assert_eq!(count(&g, a), u32::from(prior + 1));
                assert_eq!(count(&g, b), 0);
                paid.push(spent);
                g.pair();
            }
            let view = g.view(a);
            let projection = json!({
                "after_tomb": after_tomb,
                "after_artifact": after_artifact,
                "after_mountain": after_mountain,
                "paid": paid,
                "settled": {
                    "life": [view.state.life[a.index()], view.state.life[b.index()]],
                    "spheres": public(&view, SPHERE, Battlefield),
                    "bolts_in_graveyard": public(&view, BOLT, Graveyard),
                    "stack_size": view.stack.len(),
                },
            });
            assert_eq!(projection["settled"]["life"], json!([18, 11]));

            // Advance with ordinary decisions, including declaring no attackers,
            // while each setup's permanents stay in play.
            for _ in 0..24 {
                if g.view(a).turn.unwrap().number == 2 {
                    break;
                }
                let next = g.game().decision_actor().unwrap();
                match g.0.observe(next).unwrap().prompt {
                    Some(Prompt::Turn(TurnPrompt::Attackers(_))) => {
                        g.act(Action::DeclareAttackers { attackers: vec![] });
                    }
                    Some(Prompt::Priority(_)) => g.pass(),
                    p => panic!("unexpected decision on the way to turn two: {p:?}"),
                }
            }
            assert_eq!(g.view(a).turn.unwrap().active, b);
            assert_eq!([count(&g, a), count(&g, b)], [0, 0]);
            g.pass(); // Give the former active player priority on the new turn.
            assert_eq!(g.query_cast(a, bolts[3]).cost.generic, 0);
            let name = replay(&g);
            export(
                "DAMPING_SPHERE_PROJECTIONS",
                &name,
                &serde_json::to_vec(&projection).unwrap(),
            );
        }
    }
}

#[test]
fn sphere_sees_prior_countered_casts_and_stops_on_departure() {
    let defs = mtg_cards::turn_scenario_definitions();
    for a in SEATS {
        let b = a.opponent();
        let mut g = case(
            &defs,
            a,
            "entry-and-departure",
            file!(),
            vec![
                object(SPHERE, a, Hand),
                object(BOLT, a, Hand),
                object(BOLT, a, Hand),
                object(MOUNTAIN, a, Hand),
                object(MOUNTAIN, a, Battlefield),
                object(TOMB, a, Battlefield),
                object(TOMB, a, Battlefield),
                object("Plains", b, Battlefield),
                object(ISLAND, b, Battlefield),
                object(ISLAND, b, Battlefield),
                object(ISLAND, b, Battlefield),
                object(DAZE, b, Hand),
                object("Disenchant", b, Hand),
            ],
        );
        let mountain = first(&g, a, Battlefield, MOUNTAIN);
        let tombs = ids(&g, a, Battlefield, TOMB);
        let bolt = first(&g, a, Hand, BOLT);
        g.act(staged(
            cast(bolt.0, Target::Player(b), RED),
            vec![use_mana(mountain.0, Mana::Red)],
        ));
        let bolt_on_stack = g.top(a);
        g.pass();
        let islands = ids(&g, b, Battlefield, ISLAND);
        g.act(alternative(
            first(&g, b, Hand, DAZE).0,
            bolt_on_stack,
            AlternativePayment::ReturnLand { land: islands[0] },
        ));
        g.pair();
        g.act(Action::Resolve {
            choice: ResolutionChoice::PayMana { payment: None },
        });
        assert!(g.view(a).stack.is_empty());
        assert_eq!(public(&g.view(a), BOLT, Graveyard), 1);
        assert_eq!([count(&g, a), count(&g, b)], [1, 1]);
        g.act(Action::PlayLand {
            land: first(&g, a, Hand, MOUNTAIN),
        });
        assert_eq!(count(&g, a), 1);

        let sphere = first(&g, a, Hand, SPHERE);
        let mut two = [0; 6];
        two[Mana::Colorless.index()] = 2;
        let action = Action::CastSpell {
            spell: sphere,
            payment: two,
        };
        let uses = vec![use_mana(tombs[0].0, Mana::Colorless)];
        let before = preview(&g, a, &action, &uses);
        assert_eq!(before.cost.generic, 2);
        assert_eq!(before.available, two);
        g.act(staged(action, uses));
        let on_stack = g.top(a);
        let spell = g.view(a);
        assert_eq!(spell.mana_values[&on_stack], 2);
        assert_eq!(
            spell.characteristics[&on_stack].types,
            [CardType::Artifact].into()
        );
        assert!(spell.characteristics[&on_stack].colors.is_empty());
        assert_eq!(mana(&g, a, tombs[1]).amount, 2);
        let next = first(&g, a, Hand, BOLT);
        assert_eq!(g.query_cast(a, next).cost.generic, 0);
        g.pair();

        let permanent = first(&g, a, Battlefield, SPHERE);
        assert_ne!(on_stack, permanent);
        assert_eq!(count(&g, a), 2);
        assert_eq!(g.query_cast(a, next).cost.generic, 2);
        assert_eq!(mana(&g, a, tombs[1]).amount, 1);
        let remaining_mountain = ids(&g, a, Battlefield, MOUNTAIN)[1];
        let bolt_uses = vec![
            use_mana(tombs[1].0, Mana::Colorless),
            use_mana(remaining_mountain.0, Mana::Red),
        ];
        let action = cast(next.0, Target::Player(b), [0, 0, 0, 1, 0, 2]);
        let projected = preview(&g, a, &action, &bolt_uses);
        assert_eq!(projected.cost.generic, 2);
        assert_eq!(projected.available, [0, 0, 0, 1, 0, 1]);
        g.reject(a, g.0.revision, staged(action, bolt_uses));
        assert_eq!(count(&g, a), 2);

        g.pass();
        let destroy = first(&g, b, Hand, "Disenchant");
        assert_eq!(g.query_cast(b, destroy).cost.generic, 2);
        let action = cast(destroy.0, Target::Object(permanent), [1, 2, 0, 0, 0, 0]);
        let funds = vec![
            use_mana(first(&g, b, Battlefield, "Plains").0, Mana::White),
            use_mana(islands[1].0, Mana::Blue),
            use_mana(islands[2].0, Mana::Blue),
        ];
        g.act(staged(action, funds));
        g.pair();
        assert_eq!([count(&g, a), count(&g, b)], [2, 2]);
        assert_eq!(public(&g.view(a), SPHERE, Graveyard), 1);
        assert_eq!(g.query_cast(a, next).cost.generic, 0);
        assert_eq!(mana(&g, a, tombs[1]).amount, 2);
        replay(&g);
    }
}

#[test]
fn a_stack_copy_is_not_taxed_but_a_cast_card_copy_is() {
    const TWIN: &str = "Twincast";
    const OFFER: &str = "Copy and cast from graveyard";
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        TWIN.into(),
        Definition::Instant {
            cost: ManaCost {
                required: [0, 2, 0, 0, 0, 0],
                ..Default::default()
            },
            effect: Effect::CopyInstantOrSorcery {
                count: 1,
                may_choose_new_targets: true,
            },
        },
    );
    defs.insert(
        OFFER.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::CopyCardAndMayCast {
                zone: CardCopyZone::Graveyard,
                without_mana_cost: true,
            },
        },
    );
    for a in SEATS {
        let b = a.opponent();
        let mut g = case(
            &defs,
            a,
            "cast-versus-copy",
            file!(),
            vec![
                object(BOLT, a, Hand),
                object(SPHERE, a, Battlefield),
                object(MOUNTAIN, a, Battlefield),
                object(TWIN, b, Hand),
                object(OFFER, b, Hand),
                object(BOLT, b, Graveyard),
                object(ISLAND, b, Battlefield),
                object(ISLAND, b, Battlefield),
                object(ISLAND, b, Battlefield),
                object(ISLAND, b, Battlefield),
                object(TOMB, b, Battlefield),
            ],
        );
        let bolt = first(&g, a, Hand, BOLT);
        let mountain = first(&g, a, Battlefield, MOUNTAIN);
        g.act(staged(
            cast(bolt.0, Target::Player(b), RED),
            vec![use_mana(mountain.0, Mana::Red)],
        ));
        let original = g.top(a);
        g.pass();
        let twin = first(&g, b, Hand, TWIN);
        let islands = ids(&g, b, Battlefield, ISLAND);
        let blue_two = [0, 2, 0, 0, 0, 0];
        assert_eq!(g.query_cast(b, twin).cost.generic, 0);
        g.act(staged(
            cast(twin.0, Target::Object(original), blue_two),
            islands[..2]
                .iter()
                .map(|id| use_mana(id.0, Mana::Blue))
                .collect(),
        ));
        g.pair();
        g.act(Action::Resolve {
            choice: ResolutionChoice::CopyTarget { target: None },
        });
        let view = g.view(b);
        let [original_on_stack, copy] = view.stack.as_slice() else {
            panic!("expected the original and its spell copy");
        };
        assert_eq!(original_on_stack.object, original);
        assert_ne!(original, copy.object);
        assert_eq!(copy.controller, b);
        assert_eq!(count(&g, b), 1);
        g.pair();
        g.pass();
        let offer = first(&g, b, Hand, OFFER);
        let template = first(&g, b, Graveyard, BOLT);
        assert_eq!(g.query_cast(b, offer).cost.generic, 1);
        g.act(staged(
            cast(offer.0, Target::Object(template), [0, 1, 0, 0, 0, 0]),
            vec![use_mana(islands[2].0, Mana::Blue)],
        ));
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::CastCardCopy(copy))) =
            g.0.observe(b).unwrap().prompt
        else {
            panic!("expected a card copy offer");
        };
        let Some(CardCopyOptions::Targeted(prompt)) = copy.options else {
            panic!("expected a targeted spell");
        };
        assert_eq!(prompt.cost.generic, 2);
        assert_eq!(prompt.cost.required, [0; 6]);
        let action = Action::Resolve {
            choice: ResolutionChoice::CastCardCopy {
                cast: Some(Box::new(cast(copy.copy.0, Target::Player(a), [0; 6]))),
            },
        }
        .with_mana_allocation([0, 1, 0, 0, 0, 1])
        .unwrap();
        let tomb = first(&g, b, Battlefield, TOMB);
        let mut uses = vec![use_mana(tomb.0, Mana::Colorless)];
        // The opponent's Tomb also produces one. A free cast still cannot pay
        // this tax with one mana, and the checked activation never commits.
        let projected = preview(&g, b, &action, &uses);
        assert_eq!(projected.cost, prompt.cost);
        assert_eq!(projected.available[Mana::Colorless.index()], 1);
        g.reject(b, g.0.revision, staged(action.clone(), uses.clone()));
        assert_eq!(count(&g, b), 2);
        uses.push(use_mana(islands[3].0, Mana::Blue));
        g.act(staged(action, uses));
        assert_eq!(count(&g, b), 3);
        assert_eq!(g.view(a).mana_values[&g.top(a)], 1);
        assert_eq!(g.view(a).state.life[b.index()], 15);
        g.pair();
        g.pair();
        assert_eq!(g.view(a).state.life[a.index()], 17);
        assert_eq!(g.view(a).state.life[b.index()], 12);
        replay(&g);
    }
}
