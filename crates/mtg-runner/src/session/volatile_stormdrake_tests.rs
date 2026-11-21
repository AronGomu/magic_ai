//! Ordinary Session announcements, trigger targets, and resolution choices.
use super::*;
use mtg_core::{PlayerCounterKind::Energy, PublicObject};
use serde_json::{Value, json};

const CARD: &str = "Volatile Stormdrake";
const BEARS: &str = "Grizzly Bears";
const WURM: &str = "Craw Wurm";
const CHILD: &str = "Child of Night";
const RAY: &str = "Ray of Command";
const STIFLE: &str = "Stifle";
const SEATS: [Player; 2] = [Player::One, Player::Two];
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const TWO_BLUE: [u16; 6] = [0, 2, 0, 0, 0, 0];
const FOUR_BLUE: [u16; 6] = [0, 4, 0, 0, 0, 0];

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Reply {
    SourceBolt,
    TargetBolt,
    StealSource,
    StealTarget,
    Stifle,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    name: String,
    target: Option<String>,
    pay: Option<bool>,
    response: Option<Reply>,
    support: Option<String>,
}

fn fixture<'a>(
    defs: &'a Definitions,
    case: &str,
    caster: Player,
    objects: Vec<SetupObject>,
) -> Fixture<'a> {
    Fixture::with_source(
        defs,
        caster,
        [20; 2],
        objects,
        rules::Source {
            engine: "project-original".into(),
            revision: "C03 Volatile Stormdrake windows v1".into(),
            file: file!().into(),
            method: format!("{case}-{caster:?}"),
            license: "project".into(),
        },
    )
}

fn defs() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // Authored partner card. Only its immediate resolution is observed.
    defs.insert(
        RAY.into(),
        Definition::TargetedSpell {
            cost: ManaCost {
                generic: 3,
                required: BLUE,
                ..Default::default()
            },
            timing: SpellTiming::Instant,
            effect: Effect::GainControlOfPermanent {
                types: [CardType::Creature].into(),
                untap: true,
            },
        },
    );
    defs.insert(
        "Ornithopter".into(),
        Definition::Creature {
            additional_types: [CardType::Artifact].into(),
            cost: ManaCost::default(),
            stats: Stats::Fixed {
                power: 0,
                toughness: 2,
            },
            keywords: [Keyword::Flying].into(),
            abilities: CreatureAbilities::default(),
        },
    );
    defs
}

fn setup(caster: Player) -> Vec<SetupObject> {
    vec![
        object(CARD, caster, Hand),
        object("Island", caster, Battlefield),
        object("Island", caster, Battlefield),
        object(CHILD, caster, Battlefield),
        object("Swamp", caster, Library),
        object("Plains", caster.opponent(), Library),
    ]
}

fn resolve_cast(g: &mut Fixture<'_>, caster: Player, spell: Id, lands: [Id; 2]) -> Id {
    let cast = Action::CastCreature {
        spell,
        payment: TWO_BLUE,
    };
    let uses: Vec<_> = lands
        .into_iter()
        .map(|id| use_mana(id.0, Mana::Blue))
        .collect();
    let query = Query::ManaPayment {
        action: Box::new(cast.clone()),
        abilities: uses.clone(),
    };
    let before = g.0.inspect().unwrap();
    let Prompt::ManaPayment(funds) =
        g.0.query_for_payment(g.0.revision, caster, query, true)
            .unwrap()
    else {
        panic!("expected Stormdrake casting payment");
    };
    assert_eq!(funds.cost.required, BLUE);
    assert_eq!(funds.cost.generic, 1);
    assert_eq!(g.0.inspect().unwrap(), before);
    g.reject(caster, g.0.revision, staged(cast.clone(), vec![uses[0]]));
    g.act(staged(cast, uses));
    let stack_id = g.top(caster);
    assert_ne!(spell, stack_id);
    assert_eq!(g.view(caster).mana_values[&stack_id], 2);
    assert!(!g.view(caster).state.own_hand.iter().any(|o| o.id == spell));
    g.pair();

    let view = g.view(caster);
    let drake = view
        .state
        .public_objects
        .iter()
        .filter(|o| o.owner == caster && o.card == CARD && o.zone == Battlefield)
        .max_by_key(|o| o.id)
        .unwrap();
    assert_ne!(drake.id, stack_id);
    let current = &view.characteristics[&drake.id];
    assert_eq!(current.stats, Some((3, 2)));
    assert_eq!(current.colors, [Color::Blue].into());
    assert_eq!(current.types, [CardType::Creature].into());
    assert_eq!(current.subtypes, ["Drake".into()].into());
    assert!(current.abilities.contains("Flying"));
    assert!(view.targeting_restrictions.contains(&TargetingGrant {
        target: Target::Object(drake.id),
        restriction: TargetingRestriction::HexproofFromAbilities,
    }));
    drake.id
}

fn choose_target(g: &mut Fixture<'_>, caster: Player, choices: &[Target], target: Id) -> Id {
    let Some(Prompt::TriggerTarget(prompt)) = g.0.observe(caster).unwrap().prompt else {
        panic!("expected mandatory trigger target");
    };
    assert_eq!(prompt.minimum, 1);
    assert_eq!(prompt.targets, choices);
    let trigger = prompt.ability.object;
    assert!(g.view(caster).stack.is_empty());
    for illegal in [
        None,
        Some(Target::Object(Id(4))),
        Some(Target::Object(Id(5))),
    ] {
        g.reject(
            caster,
            g.0.revision,
            Action::ChooseTriggerTarget {
                ability: trigger,
                target: illegal,
            },
        );
    }
    g.act(Action::ChooseTriggerTarget {
        ability: trigger,
        target: Some(Target::Object(target)),
    });
    trigger
}

fn public(g: &Fixture<'_>, caster: Player, id: Id) -> PublicObject {
    g.view(caster)
        .state
        .public_objects
        .into_iter()
        .find(|o| o.id == id)
        .unwrap()
}

fn role(caster: Player, player: Player) -> &'static str {
    if caster == player {
        "caster"
    } else {
        "opponent"
    }
}

fn energy(g: &Fixture<'_>, viewer: Player, player: Player) -> u32 {
    g.view(viewer).state.player_counters[player.index()]
        .get(&Energy)
        .copied()
        .unwrap_or(0)
}

fn board(g: &Fixture<'_>, caster: Player) -> Value {
    let view = g.view(caster);
    let mut creatures: Vec<_> = view
        .creatures
        .iter()
        .map(|c| {
            let o = view
                .state
                .public_objects
                .iter()
                .find(|o| o.id == c.object)
                .unwrap();
            [
                o.card.as_str(),
                role(caster, o.owner),
                role(caster, o.controller),
            ]
        })
        .collect();
    creatures.sort_unstable();
    let players = [caster, caster.opponent()];
    let in_zone = |zone| {
        players.map(|p| {
            let mut cards: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.owner == p && o.zone == zone)
                .map(|o| o.card.as_str())
                .collect();
            cards.sort_unstable();
            cards
        })
    };
    json!({
        "creatures": creatures,
        "graveyards": in_zone(Graveyard),
        "exile": in_zone(Exile),
        "energy": players.map(|p| energy(g, caster, p)),
        "stack_size": view.stack.len(),
    })
}

fn pay_energy(pay: bool) -> Action {
    Action::Resolve {
        choice: ResolutionChoice::PayEnergy { pay },
    }
}

fn export(variable: &str, name: &str, data: &[u8]) {
    if let Some(dir) = std::env::var_os(variable) {
        std::fs::write(
            std::path::Path::new(&dir).join(format!("{name}.json")),
            data,
        )
        .unwrap();
    }
}

fn replay(g: &Fixture<'_>) -> rules::Recording {
    let active = g.0.game.as_ref().unwrap();
    let defs = g.0.definitions;
    let record = active.log.finish_prepared(&active.game, defs).unwrap();
    let serialized = serde_json::to_vec(&record).unwrap();
    let decoded = serde_json::from_slice(&serialized).unwrap();
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(record, decoded);
    assert_eq!(rules::execute(&record.case, defs).unwrap(), record);
    assert!(record.case.random_outcomes.is_empty());
    for (index, expected) in &g.1 {
        assert_eq!(&record.case.decisions[*index], expected);
    }
    for checkpoint in &record.checkpoints {
        let [one, two] = &checkpoint.observations;
        assert_eq!(one.state.public_objects, two.state.public_objects);
        assert_eq!(one.state.player_counters, two.state.player_counters);
        for (own, other) in [(one, two), (two, one)] {
            for hidden in &other.state.own_hand {
                assert_no_private_id(own, hidden.id);
                assert!(!own.mana_values.contains_key(&hidden.id));
            }
        }
    }
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        SEATS.map(|p| g.view(p))
    );
    export("STORMDRAKE_RECORDINGS", &record.case.name, &serialized);
    record
}

#[test]
fn shared_windows_in_both_seats() {
    let defs = defs();
    let windows: Vec<Window> = serde_json::from_str(include_str!(
        "../../../../fixtures/volatile-stormdrake/windows.json"
    ))
    .unwrap();
    for window in &windows {
        for caster in SEATS {
            let opponent = caster.opponent();
            let mut objects = setup(caster);
            let target = window.target.as_deref().map(|name| {
                objects.push(object(name, opponent, Battlefield));
                Id(objects.len() as u64)
            });
            if let Some(support) = &window.support {
                objects.push(object(support, opponent, Battlefield));
            }
            let reply = window.response.map(|reply| {
                let responder = if matches!(reply, Reply::StealTarget) {
                    caster
                } else {
                    opponent
                };
                let (name, land, count, mana, payment) = match reply {
                    Reply::SourceBolt | Reply::TargetBolt => (BOLT, "Mountain", 1, Mana::Red, RED),
                    Reply::Stifle => (STIFLE, "Island", 1, Mana::Blue, BLUE),
                    Reply::StealSource | Reply::StealTarget => {
                        (RAY, "Island", 4, Mana::Blue, FOUR_BLUE)
                    }
                };
                objects.push(object(name, responder, Hand));
                let hand = objects.len() as u64;
                let uses: Vec<_> = (1..=count).map(|i| use_mana(hand + i, mana)).collect();
                objects.extend((0..count).map(|_| object(land, responder, Battlefield)));
                (reply, responder, hand, uses, payment)
            });
            let mut g = fixture(&defs, &window.name, caster, objects);
            let drake = resolve_cast(&mut g, caster, Id(1), [Id(2), Id(3)]);
            let mut projection = json!({"mana_value": 2, "mana_paid": 2});
            let selected = target.filter(|_| {
                window.target.as_deref() != Some(CARD)
                    && window.support.as_deref() != Some("Torpor Orb")
            });
            if let Some(target) = selected {
                let trigger = choose_target(&mut g, caster, &[Target::Object(target)], target);
                projection["trigger_target"] = json!(window.target);
                assert_eq!(energy(&g, opponent, caster), 0);
                if let Some((reply, responder, spell, uses, cost)) = reply {
                    let recipient = match reply {
                        Reply::SourceBolt | Reply::StealSource => drake,
                        Reply::TargetBolt | Reply::StealTarget => target,
                        Reply::Stifle => trigger,
                    };
                    if responder == opponent {
                        g.pass();
                    }
                    assert!(
                        g.query_cast(responder, Id(spell))
                            .targets
                            .contains(&Target::Object(recipient))
                    );
                    g.act(staged(cast(spell, Target::Object(recipient), cost), uses));
                    g.pair();
                    projection["after_response"] = board(&g, caster);
                }
                if !g.view(caster).stack.is_empty() {
                    g.pair();
                }
                if let Some(pay) = window.pay {
                    let taken = public(&g, caster, target);
                    let swapped = public(&g, caster, drake);
                    assert_eq!(
                        (taken.owner, taken.controller, taken.zone),
                        (opponent, caster, Battlefield)
                    );
                    assert_eq!(
                        (swapped.owner, swapped.controller, swapped.zone),
                        (caster, opponent, Battlefield)
                    );
                    assert_eq!(g.view(caster).resolving.unwrap().object, trigger);
                    assert_eq!(g.view(caster).stack.len(), 1);
                    let amount = if window.target.as_deref() == Some(BEARS) {
                        2
                    } else {
                        0
                    };
                    let prompt = ResolutionPrompt::PayEnergy {
                        actor: caster,
                        target,
                        amount,
                        available: 4,
                    };
                    let revision = g.0.revision;
                    assert_eq!(
                        g.0.observe(caster).unwrap().prompt,
                        Some(Prompt::Resolution(prompt))
                    );
                    assert!(g.0.observe(opponent).unwrap().prompt.is_none());
                    for (actor, revision, action) in [
                        (opponent, revision, pay_energy(pay)),
                        (caster, revision - 1, pay_energy(pay)),
                        (caster, revision, Action::Pass),
                        (
                            caster,
                            revision,
                            Action::Resolve {
                                choice: ResolutionChoice::TapMana {
                                    source: Id(2),
                                    mana: Mana::Blue,
                                },
                            },
                        ),
                    ] {
                        g.reject(actor, revision, action);
                    }
                    assert_eq!(energy(&g, opponent, caster), 4);
                    projection["payment"] = json!({
                        "amount": amount, "available": 4, "pay": pay,
                        "target_controller": role(caster, taken.controller),
                        "drake_controller": role(caster, swapped.controller),
                    });
                    g.act(pay_energy(pay));
                    assert_eq!(
                        energy(&g, opponent, caster),
                        if pay { 4 - amount } else { 4 }
                    );
                    if pay {
                        assert_eq!(public(&g, caster, target), taken);
                    } else {
                        assert_sacrificed(
                            &g,
                            caster,
                            opponent,
                            target,
                            &taken.card,
                            window.support.is_some(),
                        );
                    }
                } else if window.response.is_none() {
                    assert_eq!(public(&g, caster, drake).controller, opponent);
                    assert_eq!(energy(&g, opponent, caster), 4);
                    assert_sacrificed(&g, caster, opponent, target, WURM, false);
                    g.reject(caster, g.0.revision, pay_energy(true));
                } else {
                    assert_eq!(energy(&g, opponent, caster), 0);
                    assert_eq!(
                        projection["after_response"]["creatures"],
                        board(&g, caster)["creatures"]
                    );
                }
            } else {
                assert!(matches!(
                    g.0.observe(caster).unwrap().prompt,
                    Some(Prompt::Priority(_))
                ));
                assert_eq!(energy(&g, caster, caster), 0);
                assert_eq!(public(&g, caster, drake).controller, caster);
            }

            assert!(g.view(caster).stack.is_empty());
            assert!(g.view(caster).resolving.is_none());
            assert_eq!(energy(&g, caster, opponent), 0);
            projection["final"] = board(&g, caster);
            let record = replay(&g);
            if let Some(pay) = window.pay {
                let mut changed = record.clone();
                changed.case.decisions.last_mut().unwrap().action = pay_energy(!pay);
                assert!(rules::verify(&changed, &defs).is_err());
            }
            export(
                "STORMDRAKE_PROJECTIONS",
                &record.case.name,
                &serde_json::to_vec(&projection).unwrap(),
            );
        }
    }
}

fn assert_sacrificed(
    g: &Fixture<'_>,
    caster: Player,
    owner: Player,
    previous: Id,
    card: &str,
    exiled: bool,
) {
    let view = g.view(caster);
    assert!(!view.characteristics.contains_key(&previous));
    let destination = if exiled { Exile } else { Graveyard };
    let moved = view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == card && o.owner == owner && o.zone == destination)
        .unwrap();
    assert_ne!(moved.id, previous);
    assert_eq!(moved.controller, owner);
}

#[test]
fn accumulated_energy_persists_across_turns_and_funds_bot_payment() {
    let defs = defs();
    for caster in SEATS {
        let other = caster.opponent();
        let mut objects = setup(caster);
        objects.extend([
            object(BEARS, other, Battlefield),
            object(WURM, other, Battlefield),
            object(CARD, caster, Hand),
        ]);
        let mut g = fixture(&defs, "banked-energy", caster, objects);
        let first_drake = resolve_cast(&mut g, caster, Id(1), [Id(2), Id(3)]);
        choose_target(
            &mut g,
            caster,
            &[Target::Object(Id(7)), Target::Object(Id(8))],
            Id(7),
        );
        g.pair();
        g.act(pay_energy(true));

        for _ in 0..80 {
            let view = g.view(caster);
            if view
                .turn
                .is_some_and(|t| t.number == 3 && t.step == Step::PrecombatMain)
            {
                break;
            }
            let actor = g.game().decision_actor().unwrap();
            match g.0.observe(actor).unwrap().prompt {
                Some(Prompt::Priority(_)) => g.pass(),
                Some(Prompt::Turn(TurnPrompt::Attackers(prompt))) => {
                    let attackers = if actor == other {
                        assert!(prompt.candidates.contains(&first_drake));
                        vec![first_drake]
                    } else {
                        vec![]
                    };
                    g.act(Action::DeclareAttackers { attackers });
                }
                Some(Prompt::Turn(TurnPrompt::Blockers(prompt))) => {
                    assert_eq!(actor, caster);
                    assert!(prompt.legal_pairs.is_empty());
                    g.reject(
                        caster,
                        g.0.revision,
                        Action::DeclareBlockers {
                            blocks: vec![Block {
                                blocker: Id(7),
                                attacker: first_drake,
                            }],
                        },
                    );
                    g.act(Action::DeclareBlockers { blocks: vec![] });
                }
                Some(Prompt::Turn(TurnPrompt::CombatDamage(prompt))) => {
                    let assignments = if actor == other {
                        assert_eq!(prompt.sources.len(), 1);
                        vec![DamageAssignment {
                            source: first_drake,
                            damage: vec![DamagePortion {
                                recipient: Target::Player(caster),
                                amount: 3,
                            }],
                        }]
                    } else {
                        assert!(prompt.sources.is_empty());
                        vec![]
                    };
                    g.act(Action::AssignCombatDamage { assignments });
                }
                prompt => panic!("unexpected turn action: {prompt:?}"),
            }
        }
        let turn = g.view(caster).turn.unwrap();
        assert_eq!((turn.number, turn.step), (3, Step::PrecombatMain));
        assert_eq!(g.view(caster).state.life[caster.index()], 17);
        assert_eq!(energy(&g, other, caster), 2);
        resolve_cast(&mut g, caster, Id(9), [Id(2), Id(3)]);
        // The first drake now belongs to the opponent, and its hexproof
        // prevents this second trigger from targeting it.
        choose_target(&mut g, caster, &[Target::Object(Id(8))], Id(8));
        g.pair();
        assert_eq!(
            g.0.observe(caster).unwrap().prompt,
            Some(Prompt::Resolution(ResolutionPrompt::PayEnergy {
                actor: caster,
                target: Id(8),
                amount: 6,
                available: 6
            },))
        );
        g.bot(&pay_energy(true));
        assert!(!g.view(other).state.player_counters[caster.index()].contains_key(&Energy));
        assert_eq!(public(&g, other, Id(8)).controller, caster);
        replay(&g);
    }
}

#[test]
fn activated_abilities_use_the_drakes_current_controller_for_hexproof() {
    let mut defs = defs();
    let walker = "Stormdrake Test Planeswalker";
    defs.insert(
        walker.into(),
        Definition::Planeswalker {
            subtype: None,
            cost: ManaCost::default(),
            loyalty: 3,
            static_abilities: Default::default(),
        },
    );
    defs.set_loyalty_abilities(
        walker,
        vec![LoyaltyAbility {
            variable: None,
            delta: 1,
            effect: Some(Effect::DamageCreature { amount: 1 }),
            instructions: vec![],
        }],
    )
    .unwrap();
    for caster in SEATS {
        let other = caster.opponent();
        let mut objects = vec![
            object(walker, caster, Battlefield),
            object(CARD, caster, Battlefield),
            object(CARD, other, Battlefield),
            object(RAY, other, Hand),
        ];
        objects.extend((0..4).map(|_| object("Island", other, Battlefield)));
        let mut g = fixture(&defs, "activated-hexproof-recheck", caster, objects);
        let activate = |target| Action::ActivateLoyalty {
            source: Id(1),
            ability: 0,
            target: Some(Target::Object(Id(target))),
        };
        let Some(Prompt::Priority(prompt)) = g.0.observe(caster).unwrap().prompt else {
            panic!("expected loyalty activation priority");
        };
        assert_eq!(prompt.loyalty_actions, [activate(2)]);
        g.reject(caster, g.0.revision, activate(3));
        g.act(activate(2));
        g.pass();
        g.act(staged(
            cast(4, Target::Object(Id(2)), FOUR_BLUE),
            (5..=8).map(|id| use_mana(id, Mana::Blue)).collect(),
        ));
        g.pair();
        assert_eq!(public(&g, caster, Id(2)).controller, other);
        g.pair();
        assert_eq!(
            g.view(caster)
                .creatures
                .iter()
                .find(|c| c.object == Id(2))
                .unwrap()
                .damage,
            0
        );
        replay(&g);
    }
}
