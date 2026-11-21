use super::*;
use crate::CounterKind::{PlusOnePlusOne, Void};
use Player::{One as A, Two as B};
use Zone::*;

const DELVER: &str = "Delver fixture";
const BOLT: &str = "Instant fixture";
const BOTH: &str = "Instant sorcery fixture";

fn definitions() -> Definitions {
    Definitions::from([
        (
            DELVER.into(),
            Definition::Creature {
                additional_types: BTreeSet::new(),
                stats: Stats::Fixed {
                    power: 3,
                    toughness: 3,
                },
                cost: ManaCost {
                    generic: 2,
                    required: [0, 2, 0, 0, 0, 0],
                    ..Default::default()
                },
                keywords: [Keyword::Flying].into(),
                abilities: CreatureAbilities {
                    static_abilities: [
                        StaticAbility::Delve,
                        StaticAbility::EnterWithCountersForDelvedSpells,
                    ]
                    .into(),
                    your_graveyard_spell_departure: Some(TriggeredAbility {
                        instructions: vec![Instruction::PutCountersOnSource {
                            kind: PlusOnePlusOne,
                            amount: 1,
                        }],
                    }),
                    ..Default::default()
                },
            },
        ),
        (
            BOLT.into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Damage { amount: 1 },
            },
        ),
        (
            BOTH.into(),
            Definition::GraveyardFixture {
                types: vec![CardType::Instant, CardType::Sorcery],
            },
        ),
        (
            "counter".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Counter,
            },
        ),
        ("land".into(), Definition::BasicLand { mana: Mana::Blue }),
    ])
}

fn setup<'a>(defs: &'a Definitions, objects: &[(&str, Player, Zone)]) -> Game<'a> {
    Game::with_turns(
        defs,
        &Setup {
            active: A,
            life: [20; 2],
            objects: objects
                .iter()
                .map(|&(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
        },
    )
    .unwrap()
}

fn pair(game: &mut Game<'_>) {
    for _ in 0..2 {
        game.act(game.decision_actor().unwrap(), &Action::Pass)
            .unwrap();
    }
}

fn delver(game: &Game<'_>) -> ObjectId {
    game.snapshot
        .state
        .objects
        .values()
        .find(|o| o.card == DELVER && o.zone == Battlefield)
        .unwrap()
        .id
}

#[test]
fn entry_checks_the_linked_exile_identities_and_counts_a_dual_type_once() {
    let defs = definitions();
    let mut game = setup(
        &defs,
        &[
            (DELVER, A, Hand),
            (BOTH, A, Graveyard),
            (BOLT, A, Graveyard),
            (BOLT, A, Exile),
        ],
    );
    game.snapshot.mana[A.index()][Mana::Blue.index()] = 2;
    let action = Action::CastCreatureWithDelve {
        spell: ObjectId(1),
        exile: vec![ObjectId(2), ObjectId(3)],
        payment: [0, 2, 0, 0, 0, 0],
    };
    game.act(A, &action).unwrap();
    let Some(CastCostChoice::Delve { exiled, .. }) = &game.snapshot.stack[0].cost_choice else {
        panic!("expected the delved exile identities");
    };
    let original = exiled[1];
    let hand = zones::move_object(&defs, &mut game.snapshot, original, Hand).unwrap();
    let returned = zones::move_object(&defs, &mut game.snapshot, hand, Exile).unwrap();
    assert_ne!(returned, original);

    pair(&mut game);
    let id = delver(&game);
    assert_eq!(
        game.snapshot.state.objects[&id].counters[&PlusOnePlusOne],
        1
    );
    let fresh = zones::move_object(&defs, &mut game.snapshot, id, Exile).unwrap();
    let entrant = entries::enter_battlefield(&defs, &mut game.snapshot, fresh)
        .unwrap()
        .unwrap();
    assert!(game.snapshot.state.objects[&entrant].counters.is_empty());
}

#[test]
fn matching_graveyard_departures_use_live_control_and_pre_event_types() {
    let defs = definitions();
    let mut game = setup(
        &defs,
        &[
            (DELVER, A, Battlefield),
            (BOLT, A, Graveyard),
            (BOLT, B, Graveyard),
            (BOTH, B, Graveyard),
            ("land", B, Graveyard),
        ],
    );
    let source = ObjectId(1);
    assert!(control::gain(&mut game.snapshot, source, B));
    // Exile from the owner's graveyard no longer matches the stolen Regent.
    zones::move_object(&defs, &mut game.snapshot, ObjectId(2), Exile).unwrap();
    assert!(game.snapshot.waiting_triggers.is_empty());
    // A move to hand, away from the exile path, still counts and the dual
    // instant/sorcery card matches once. A land in the same batch is ignored.
    zones::move_batch(&defs, &mut game.snapshot, &[ObjectId(4), ObjectId(5)], Hand).unwrap();
    assert_eq!(game.snapshot.waiting_triggers.len(), 1);
    assert_eq!(game.snapshot.waiting_triggers[0].controller, B);
    // A simultaneous departure of a watcher and a matching card still
    // triggers. Neither pending trigger can find a new Regent identity.
    let moved =
        zones::move_batch(&defs, &mut game.snapshot, &[source, ObjectId(3)], Exile).unwrap();
    assert_eq!(game.snapshot.waiting_triggers.len(), 2);
    assert!(
        game.snapshot
            .waiting_triggers
            .iter()
            .all(|item| { item.controller == B && item.kind.source() == Some(source) })
    );
    let new = entries::enter_battlefield(&defs, &mut game.snapshot, moved[0])
        .unwrap()
        .unwrap();
    triggers::prepare(&defs, &mut game.snapshot).unwrap();
    let pending = game.trigger_prompt(B).unwrap().unwrap();
    game.act(
        B,
        &Action::OrderTriggers {
            abilities: pending.abilities.iter().map(|item| item.object).collect(),
        },
    )
    .unwrap();
    pair(&mut game);
    pair(&mut game);
    assert_eq!(game.snapshot.state.objects[&new].controller, A);
    assert!(game.snapshot.state.objects[&new].counters.is_empty());
}

#[test]
fn countering_a_delver_keeps_exile_costs_paid() {
    let defs = definitions();
    let mut game = setup(
        &defs,
        &[
            (DELVER, A, Hand),
            (BOLT, A, Graveyard),
            (BOTH, A, Graveyard),
            ("counter", B, Hand),
        ],
    );
    game.snapshot.mana[A.index()][Mana::Blue.index()] = 2;
    game.act(
        A,
        &Action::CastCreatureWithDelve {
            spell: ObjectId(1),
            exile: vec![ObjectId(2), ObjectId(3)],
            payment: [0, 2, 0, 0, 0, 0],
        },
    )
    .unwrap();
    let spell = game.snapshot.stack[0].object;
    game.act(A, &Action::Pass).unwrap();
    game.act(
        B,
        &Action::Cast {
            spell: ObjectId(4),
            target: Target::Object(spell),
            payment: [0; 6],
        },
    )
    .unwrap();
    pair(&mut game);
    assert!(game.snapshot.stack.is_empty());
    let view = game.observe(A);
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.card == DELVER && o.zone == Graveyard)
    );
    assert_eq!(
        view.state
            .public_objects
            .iter()
            .filter(|o| o.zone == Exile)
            .count(),
        2
    );
}

#[test]
fn free_permission_can_pay_a_generic_tax_with_delve_from_the_casters_graveyard() {
    let mut defs = definitions();
    defs.insert(
        "tax".into(),
        Definition::Artifact {
            cost: ManaCost::default(),
            mana_ability: None,
            static_abilities: [StaticAbility::ModifySpellCost {
                player: SpellCostPlayer::Any,
                change: GenericCostChange::Increase(1),
            }]
            .into(),
            enter_triggers: vec![],
            ability: None,
        },
    );
    let mut game = setup(
        &defs,
        &[
            (DELVER, B, Exile),
            (BOLT, A, Graveyard),
            ("tax", B, Battlefield),
        ],
    );
    let spell = ObjectId(1);
    game.snapshot.state.add_counters(spell, Void, 1).unwrap();
    permissions::grant(&mut game.snapshot, A, Void, spell).unwrap();
    let prompt = game.creature_cast_prompt(A, spell).unwrap();
    assert_eq!(prompt.cost.generic, 1);
    assert_eq!(prompt.cost.required, [0; 6]);
    game.act(
        A,
        &Action::CastCreatureWithDelve {
            spell,
            exile: vec![ObjectId(2)],
            payment: [0; 6],
        },
    )
    .unwrap();
    let Some(CastCostChoice::Delve {
        without_mana_cost: true,
        exiled,
    }) = &game.snapshot.stack[0].cost_choice
    else {
        panic!("expected an applied generic tax and a free base cost");
    };
    assert_eq!(exiled.len(), 1);
    pair(&mut game);
    let entrant = &game.snapshot.state.objects[&delver(&game)];
    assert_eq!(entrant.controller, A);
    assert_eq!(entrant.owner, B);
    assert_eq!(entrant.counters[&PlusOnePlusOne], 1);
}

fn linked_delve_definitions() -> Definitions {
    let mut defs = definitions();
    let mut creature = defs[DELVER].clone();
    let Definition::Creature { abilities, .. } = &mut creature else {
        unreachable!();
    };
    *abilities = CreatureAbilities {
        static_abilities: [StaticAbility::Delve].into(),
        attack_triggers: vec![TriggeredAbility {
            instructions: vec![Instruction::MayReturnLinkedInstantOrSorcery { link: None }],
        }],
        ..Default::default()
    };
    defs.insert(DELVER.into(), creature);
    defs
}

fn cast_linked_delver(game: &mut Game<'_>) -> Vec<ObjectId> {
    game.snapshot.mana[A.index()][Mana::Blue.index()] = 2;
    game.act(
        A,
        &Action::CastCreatureWithDelve {
            spell: ObjectId(1),
            exile: vec![ObjectId(2), ObjectId(3)],
            payment: [0, 2, 0, 0, 0, 0],
        },
    )
    .unwrap();
    let Some(CastCostChoice::Delve { exiled, .. }) = &game.snapshot.stack[0].cost_choice else {
        panic!("missing delve cost");
    };
    exiled.clone()
}

fn declare_linked_attack(game: &mut Game<'_>, source: ObjectId) {
    // Start the combat test with the entrant ready to attack.
    game.snapshot.turn.as_mut().unwrap().ready.insert(source);
    pair(game);
    pair(game);
    game.act(
        A,
        &Action::DeclareAttackers {
            attackers: vec![source],
        },
    )
    .unwrap();
}

#[test]
fn linked_delve_excludes_objects_reexiled_before_entry_or_attack_resolution() {
    let defs = linked_delve_definitions();
    let mut game = setup(
        &defs,
        &[
            (DELVER, A, Hand),
            (BOTH, A, Graveyard),
            (BOLT, A, Graveyard),
        ],
    );
    let delved = cast_linked_delver(&mut game);
    let pre_entry = zones::move_object(&defs, &mut game.snapshot, delved[1], Exile).unwrap();
    pair(&mut game);
    let source = delver(&game);
    let link = ExileLink::of(&game.snapshot.state.objects[&source]);
    assert_eq!(
        game.snapshot.state.objects[&delved[0]].exiled_with,
        Some(link)
    );
    assert_eq!(game.snapshot.state.objects[&pre_entry].exiled_with, None);
    declare_linked_attack(&mut game, source);
    let during_attack = zones::move_object(&defs, &mut game.snapshot, delved[0], Exile).unwrap();
    assert_eq!(
        game.snapshot.state.objects[&during_attack].exiled_with,
        None
    );
    pair(&mut game);
    assert!(game.snapshot.stack.is_empty());
    assert!(game.resolution_prompt(A).unwrap().is_none());
}

#[test]
fn attack_copy_keeps_original_link_after_a_new_permanent_copy_effect() {
    let defs = linked_delve_definitions();
    let mut game = setup(
        &defs,
        &[
            (DELVER, A, Hand),
            (BOTH, A, Graveyard),
            (BOLT, A, Graveyard),
            (DELVER, A, Battlefield),
        ],
    );
    let delved = cast_linked_delver(&mut game);
    pair(&mut game);
    let template = ObjectId(4);
    let source = game
        .snapshot
        .state
        .objects
        .values()
        .find(|card| card.id != template && card.card == DELVER && card.zone == Battlefield)
        .unwrap()
        .id;
    declare_linked_attack(&mut game, source);
    let original = game.snapshot.stack[0].clone();
    permanent_copy::resolve(&defs, &mut game.snapshot, source, template, ObjectId(99)).unwrap();
    let copied_link = ExileLink::of(&game.snapshot.state.objects[&source]);
    assert!(copied_link.copy.is_some());
    assert!(
        zones::linked_cards(&game.snapshot.state, copied_link)
            .next()
            .is_none()
    );
    stack_copy::place(
        &defs,
        &mut game.snapshot,
        B,
        &original,
        DELVER,
        stack_copy::NewTargets::Keep,
    )
    .unwrap();
    pair(&mut game);
    let Some(ResolutionPrompt::ReturnLinkedCardToHand { actor: B, cards }) =
        game.resolution_prompt(B).unwrap()
    else {
        panic!("missing copied attack decision");
    };
    assert_eq!(cards.iter().map(|card| card.id).collect::<Vec<_>>(), delved);
    game.act(
        B,
        &Action::Resolve {
            choice: ResolutionChoice::ReturnLinkedCardToHand {
                card: Some(delved[0]),
            },
        },
    )
    .unwrap();
    let owner = game
        .snapshot
        .state
        .objects
        .values()
        .find(|card| card.card == BOTH)
        .unwrap();
    assert_eq!((owner.zone, owner.owner, owner.controller), (Hand, A, A));
    pair(&mut game);
    let Some(ResolutionPrompt::ReturnLinkedCardToHand { actor: A, cards }) =
        game.resolution_prompt(A).unwrap()
    else {
        panic!("missing original attack decision");
    };
    assert_eq!(
        cards.iter().map(|card| card.id).collect::<Vec<_>>(),
        [delved[1]]
    );
}

#[test]
fn returning_a_linked_card_applies_exile_to_hand_replacements() {
    let mut defs = linked_delve_definitions();
    defs.insert(
        "exile guard".into(),
        Definition::Artifact {
            cost: ManaCost::default(),
            mana_ability: None,
            enter_triggers: vec![],
            ability: None,
            static_abilities: [StaticAbility::ExileInsteadOfPuttingInHand {
                from: HandMoveOrigin::Exile,
                player: ReplacementPlayer::Opponent,
            }]
            .into(),
        },
    );
    let mut game = setup(
        &defs,
        &[
            (DELVER, A, Hand),
            (BOTH, A, Graveyard),
            (BOLT, A, Graveyard),
            ("exile guard", B, Battlefield),
        ],
    );
    let delved = cast_linked_delver(&mut game);
    pair(&mut game);
    let source = delver(&game);
    declare_linked_attack(&mut game, source);
    pair(&mut game);
    game.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::ReturnLinkedCardToHand {
                card: Some(delved[1]),
            },
        },
    )
    .unwrap();
    let replaced = game
        .snapshot
        .state
        .objects
        .values()
        .find(|card| card.card == BOLT)
        .unwrap();
    assert_ne!(replaced.id, delved[1]);
    assert_eq!((replaced.zone, replaced.exiled_with), (Exile, None));
    let link = ExileLink::of(&game.snapshot.state.objects[&source]);
    assert_eq!(zones::linked_cards(&game.snapshot.state, link).count(), 1);
}
