//! Staged casting and verified Session recordings for the registered sorcery.
use super::*;

const DEFEAT: &str = "Liliana's Defeat";
const WALKER: &str = "Liliana planeswalker fixture";

#[test]
fn lilianas_defeat_stages_black_mana_and_replays_both_target_types_in_both_seats() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        WALKER.into(),
        Definition::Planeswalker {
            subtype: Some("Liliana".into()),
            cost: ManaCost {
                required: [0, 0, 1, 0, 0, 0],
                ..Default::default()
            },
            loyalty: 3,
            static_abilities: Default::default(),
        },
    );
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for (target, life) in [(2, 17), (3, 20)] {
            let mut session = Fixture::new(
                &defs,
                &format!("lilianas-defeat-{caster:?}-{target}"),
                caster,
                [20; 2],
                vec![
                    object(DEFEAT, caster, Hand),
                    object(WALKER, opponent, Battlefield),
                    object("Orcish Bowmasters", opponent, Battlefield),
                    object("Delver of Secrets", opponent, Battlefield),
                    object("Swamp", caster, Battlefield),
                    object("Island", caster, Battlefield),
                ],
            );
            let prompt = session.query_cast(caster, Id(1));
            assert_eq!(
                prompt.targets,
                [Target::Object(Id(2)), Target::Object(Id(3))]
            );
            let cast = |id, source, mana| {
                staged(
                    cast(1, Target::Object(Id(id)), [0, 0, 1, 0, 0, 0]),
                    vec![use_mana(source, mana)],
                )
            };
            let action = cast(target, 5, Mana::Black);
            let revision = session.0.revision;
            session.reject(caster, revision, cast(4, 5, Mana::Black));
            session.reject(caster, revision, cast(target, 6, Mana::Blue));
            session.reject(opponent, revision, action.clone());
            session.act(action);

            let view = session.view(caster);
            let spell = view.stack.last().unwrap();
            assert_eq!(spell.controller, caster);
            assert!(view.state.public_objects.iter().any(|card| {
                card.id == spell.object && card.zone == Stack && card.card == DEFEAT
            }));
            assert!(
                view.state
                    .public_objects
                    .iter()
                    .find(|card| card.id == Id(5))
                    .unwrap()
                    .tapped
            );
            session.pair();
            for viewer in [caster, opponent] {
                let state = session.view(viewer).state;
                assert_eq!(state.life[opponent.index()], life);
                assert_eq!(state.life[caster.index()], 20);
                let card = if target == 2 {
                    WALKER
                } else {
                    "Orcish Bowmasters"
                };
                assert!(state.public_objects.iter().any(|object| {
                    object.card == card && object.zone == Graveyard && object.id != Id(target)
                }));
                assert!(
                    state
                        .public_objects
                        .iter()
                        .any(|object| { object.card == DEFEAT && object.zone == Graveyard })
                );
            }
            session.replay_to("LILIANAS_DEFEAT_EVIDENCE_DIR");
        }
    }
}
