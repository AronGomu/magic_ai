use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    Zone,
    game::*,
};
const TALENT: &str = "Stormchaser's Talent";
fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn setup(objects: Vec<SetupObject>) -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects,
    }
}
fn pair(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
fn blue(g: &mut Game<'_>, actor: Player, count: usize) {
    let ids: Vec<_> = g
        .observe(actor)
        .state
        .public_objects
        .iter()
        .filter(|o| {
            o.card == "Island" && o.controller == actor && o.zone == Zone::Battlefield && !o.tapped
        })
        .take(count)
        .map(|o| o.id)
        .collect();
    assert_eq!(ids.len(), count);
    for source in ids {
        g.act(actor, &Action::TapForMana { source }).unwrap();
    }
}
fn level(g: &mut Game<'_>, n: u16) {
    blue(g, A, usize::from(n));
    g.act(
        A,
        &Action::GainClassLevel {
            source: Id(1),
            payment: [0, n, 0, 0, 0, 0],
        },
    )
    .unwrap();
}
fn class_setup(mut extras: Vec<SetupObject>) -> Setup {
    let mut objects = vec![object(TALENT, A, Zone::Battlefield)];
    objects.append(&mut extras);
    objects.extend((0..12).map(|_| object("Island", A, Zone::Battlefield)));
    setup(objects)
}
fn public_level(g: &Game<'_>) -> u8 {
    g.observe(A)
        .state
        .public_objects
        .iter()
        .find(|o| o.id == Id(1))
        .unwrap()
        .class_level
}
fn choose(g: &mut Game<'_>, target: Id) {
    let p = g.trigger_target_prompt(A).unwrap().unwrap();
    g.act(
        A,
        &Action::ChooseTriggerTarget {
            ability: p.ability.object,
            target: Some(Target::Object(target)),
        },
    )
    .unwrap();
}
fn order(g: &mut Game<'_>) {
    if let Some(p) = g.trigger_prompt(A).unwrap() {
        g.act(
            A,
            &Action::OrderTriggers {
                abilities: p.abilities.iter().map(|t| t.object).collect(),
            },
        )
        .unwrap();
    }
}
#[test]
fn entry_uses_stack_and_creates_blue_red_otter_without_self_prowess() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object(TALENT, A, Zone::Hand),
            object("Island", A, Zone::Battlefield),
        ]),
    )
    .unwrap();
    blue(&mut g, A, 1);
    assert!(
        g.priority_prompt(A)
            .unwrap()
            .untargeted_spells
            .contains(&Id(1))
    );
    g.act(
        A,
        &Action::CastSpell {
            spell: Id(1),
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    assert!(g.observe(A).creatures.is_empty());
    assert!(matches!(
        g.observe(A).stack[0].kind,
        SpellKind::TriggeredAbility { .. }
    ));
    pair(&mut g);
    assert_eq!(g.observe(A).creatures[0].power, 1);
    assert_eq!(g.observe(A).turn.unwrap().spells_cast, [1, 0]);
    let Definition::TokenCreature {
        colors, subtypes, ..
    } = &defs["Otter Token"]
    else {
        panic!()
    };
    assert_eq!(colors, &[Color::Blue, Color::Red].into());
    assert_eq!(subtypes, &["Otter".into()].into());
}
#[test]
fn level_two_targets_only_own_instant_or_sorcery_before_priority_and_returns_fresh_card() {
    let defs = mtg_cards::turn_scenario_definitions();
    let input = class_setup(vec![
        object("Lightning Bolt", A, Zone::Graveyard),
        object("Ponder", A, Zone::Graveyard),
        object("Lightning Bolt", B, Zone::Graveyard),
        object("Mishra's Bauble", A, Zone::Graveyard),
    ]);
    let mut g = Game::with_turns(&defs, &input).unwrap();
    level(&mut g, 4);
    assert_eq!(public_level(&g), 1);
    pair(&mut g);
    assert_eq!(public_level(&g), 2);
    let p = g.trigger_target_prompt(A).unwrap().unwrap();
    assert_eq!(
        p.targets,
        vec![Target::Object(Id(2)), Target::Object(Id(3))]
    );
    assert!(g.observe(A).stack.is_empty());
    assert_eq!(g.decision_actor(), Some(A));
    let before = g.snapshot().clone();
    for action in [
        Action::Pass,
        Action::ChooseTriggerTarget {
            ability: p.ability.object,
            target: Some(Target::Object(Id(4))),
        },
    ] {
        assert!(g.act(A, &action).is_err());
        assert_eq!(g.snapshot(), &before);
    }
    assert!(g.trigger_target_prompt(B).is_err());
    choose(&mut g, Id(3));
    assert!(matches!(
        g.observe(A).stack[0].kind,
        SpellKind::TargetedTrigger {
            target: Some(Target::Object(Id(3))),
            ..
        }
    ));
    pair(&mut g);
    let v = g.observe(A);
    assert_eq!(v.state.own_hand[0].card, "Ponder");
    assert_ne!(v.state.own_hand[0].id, Id(3));
    assert_eq!(v.turn.unwrap().spells_cast, [0, 0]);
}
#[test]
fn empty_graveyard_drops_return_trigger_and_levels_are_paid_sequentially() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(&defs, &class_setup(vec![])).unwrap();
    let before = g.snapshot().clone();
    assert!(
        g.act(
            A,
            &Action::GainClassLevel {
                source: Id(1),
                payment: [0; 6]
            }
        )
        .is_err()
    );
    assert_eq!(g.snapshot(), &before);
    level(&mut g, 4);
    pair(&mut g);
    assert_eq!(public_level(&g), 2);
    assert!(g.observe(A).stack.is_empty());
    assert!(g.trigger_target_prompt(A).unwrap().is_none());
    level(&mut g, 6);
    pair(&mut g);
    assert_eq!(public_level(&g), 3);
    assert!(g.class_level_prompt(A, Id(1)).is_err());
    assert!(g.priority_prompt(A).unwrap().class_sources.is_empty());
}
#[test]
fn stifle_level_activation_and_return_trigger_have_different_outcomes() {
    let defs = mtg_cards::turn_scenario_definitions();
    for counter_return in [false, true] {
        let mut g = Game::with_turns(
            &defs,
            &class_setup(vec![
                object("Lightning Bolt", A, Zone::Graveyard),
                object("Stifle", B, Zone::Hand),
                object("Island", B, Zone::Battlefield),
            ]),
        )
        .unwrap();
        level(&mut g, 4);
        if counter_return {
            pair(&mut g);
            choose(&mut g, Id(2));
        }
        let target = g.observe(A).stack.last().unwrap().object;
        g.act(A, &Action::Pass).unwrap();
        blue(&mut g, B, 1);
        g.act(
            B,
            &Action::Cast {
                spell: Id(3),
                target: Target::Object(target),
                payment: [0, 1, 0, 0, 0, 0],
            },
        )
        .unwrap();
        pair(&mut g);
        assert_eq!(public_level(&g), if counter_return { 2 } else { 1 });
        assert!(g.observe(A).stack.is_empty());
        assert!(g.observe(A).state.own_hand.is_empty());
        assert!(
            g.observe(A)
                .state
                .public_objects
                .iter()
                .any(|o| o.id == Id(2) && o.zone == Zone::Graveyard)
        );
    }
}
#[test]
fn level_three_triggers_on_instant_sorcery_but_prowess_on_any_noncreature() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &class_setup(vec![
            object("Otter Token", A, Zone::Battlefield),
            object("Mishra's Bauble", A, Zone::Hand),
            object("Boomerang Basics", A, Zone::Hand),
            object("Ponder", A, Zone::Library),
        ]),
    )
    .unwrap();
    level(&mut g, 4);
    pair(&mut g);
    level(&mut g, 6);
    pair(&mut g);
    g.act(
        A,
        &Action::CastSpell {
            spell: Id(3),
            payment: [0; 6],
        },
    )
    .unwrap();
    assert_eq!(g.observe(A).stack.len(), 2);
    pair(&mut g);
    pair(&mut g);
    assert_eq!(g.observe(A).creatures.len(), 1);
    assert_eq!(g.observe(A).creatures[0].power, 2);
    let bauble = g
        .observe(A)
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "Mishra's Bauble")
        .unwrap()
        .id;
    blue(&mut g, A, 1);
    g.act(
        A,
        &Action::Cast {
            spell: Id(4),
            target: Target::Object(bauble),
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    assert_eq!(g.trigger_prompt(A).unwrap().unwrap().abilities.len(), 2);
    order(&mut g);
    pair(&mut g);
    pair(&mut g);
    let mut powers: Vec<_> = g.observe(A).creatures.iter().map(|c| c.power).collect();
    powers.sort();
    assert_eq!(powers, vec![1, 3]); // New token was absent when the spell was cast.
    pair(&mut g);
    assert_eq!(g.observe(A).creatures.len(), 2);
}
#[test]
fn bouncing_class_resets_level_and_recasting_triggers_entry_again() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &class_setup(vec![
            object("Boomerang Basics", A, Zone::Hand),
            object("Ponder", A, Zone::Library),
        ]),
    )
    .unwrap();
    level(&mut g, 4);
    pair(&mut g);
    blue(&mut g, A, 1);
    g.act(
        A,
        &Action::Cast {
            spell: Id(2),
            target: Target::Object(Id(1)),
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    let talent = g
        .observe(A)
        .state
        .own_hand
        .iter()
        .find(|o| o.card == TALENT)
        .unwrap()
        .clone();
    assert_ne!(talent.id, Id(1));
    assert_eq!(talent.class_level, 1);
    blue(&mut g, A, 1);
    g.act(
        A,
        &Action::CastSpell {
            spell: talent.id,
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    pair(&mut g);
    assert_eq!(g.observe(A).creatures.len(), 1);
    assert_eq!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .find(|o| o.card == TALENT)
            .unwrap()
            .class_level,
        1
    );
}
