//! Synthetic projections only. No Game, Session, random tape, files or privileged source.
use super::Case;
use crate::live::{PaymentDraft, State, Update};
use mtg_core::{ObjectId, Player, PublicObject, Zone, game::*};
use mtg_policy::match_play;
use mtg_runner::{
    matches::Summary,
    session::{Control, Frame, Prompt, Status},
};
use serde_json::{from_value, json};

pub const HIDDEN: &str = "Unseen Sentinel";
pub const REVISION: u64 = 7;

fn card(id: u64, name: &str, owner: Player, zone: Zone) -> PublicObject {
    from_value(json!({
        "id": id, "card": name, "owner": owner, "controller": owner, "zone": zone,
        "tapped": false, "token": false, "class_level": 0
    }))
    .unwrap()
}

fn board(actor: Player) -> View {
    let other = actor.opponent();
    // Use the same serialized defaults as the transport for unused rules fields.
    from_value(json!({
        "state": {
            "actor": actor, "priority": actor, "life": [20, 20],
            "hand_sizes": [3, 3], "library_sizes": [54, 54],
            "own_hand": [
                card(1, "Twin Currents", actor, Zone::Hand),
                card(2, "River Ward", actor, Zone::Hand),
                card(3, "Island", actor, Zone::Hand)
            ],
            "public_objects": [
                card(4, "Cliff Sentry", other, Zone::Battlefield),
                card(5, "River Scout", actor, Zone::Battlefield),
                card(6, "Island", actor, Zone::Battlefield)
            ]
        },
        "creatures": [
            {"object": 4, "power": 3, "toughness": 3, "damage": 0},
            {"object": 5, "power": 2, "toughness": 2, "damage": 0}
        ],
        "mana": ([[0; 6]; 2]), "delayed_triggers": [], "stack": [], "progress": "Active",
        "turn": {
            "number": 4, "active": actor, "step": "PrecombatMain", "spells_cast": [0, 0],
            "lands_played": 0, "combat": Combat::default()
        }
    }))
    .unwrap()
}

fn priority(actor: Player) -> Prompt {
    Prompt::Priority(
        from_value(json!({
            "actor": actor, "mana_sources": [6], "spells": [2], "modal_spells": [1],
            "lands": [3], "creature_spells": [], "untargeted_spells": [],
            "class_sources": [], "equip_sources": [], "artifact_ability_sources": []
        }))
        .unwrap(),
    )
}

fn trigger(actor: Player, id: u64, source: u64, name: &str) -> Spell {
    Spell {
        object: ObjectId(id),
        controller: actor,
        cost_choice: None,
        kind: SpellKind::TriggeredAbility {
            source: ObjectId(source),
            source_card: name.into(),
            instructions: vec![Instruction::Draw { count: 1 }],
        },
    }
}

fn match_view(actor: Player) -> match_play::View {
    let main = match_play::Counts::from([
        ("Island".into(), 48),
        ("River Scout".into(), 4),
        ("Twin Currents".into(), 4),
        ("River Ward".into(), 4),
    ]);
    let side = match_play::Counts::from([("Forest".into(), 15)]);
    match_play::View {
        actor,
        wins: [1, 0],
        draws: 0,
        completed_games: 1,
        main_sizes: [60; 2],
        sideboard_sizes: [15; 2],
        own_main: main.clone(),
        own_sideboard: side.clone(),
        registered_main: main,
        registered_sideboard: side,
        seen_opponent: Default::default(),
    }
}

pub fn update(case: Case, actor: Player) -> Update {
    let mut frame = Frame {
        revision: REVISION,
        status: Status::Decision {
            actor,
            control: Control::Human,
        },
        match_view: match_view(actor),
        game: None,
        prompt: None,
    };
    let mut state = State::Running;
    let mut query = None;
    let mut payment_draft = None;
    let mut error = None;
    let mut view = board(actor);
    let cost = ManaCost {
        generic: 1,
        ..Default::default()
    };
    let mut cast = CastPrompt {
        actor,
        spell: ObjectId(1),
        targets: vec![Target::Object(ObjectId(4)), Target::Object(ObjectId(5))],
        target_count: TargetCount {
            minimum: 2,
            maximum: 2,
        },
        cost: cost.clone(),
        available: [0; 6],
        mana_payable: true,
        alternative: None,
        alternative_mana: ManaCost::default(),
        target_costs: vec![],
        gift: None,
        kicker: None,
        discard_or_life: None,
        adventure: None,
        phyrexian: None,
        replicate: None,
    };
    frame.prompt = match case {
        Case::Starter => Some(Prompt::Match(match_play::Prompt::ChooseStarter { actor })),
        Case::Sideboard => Some(Prompt::Match(match_play::Prompt::Sideboard { actor })),
        Case::Opening => {
            view.turn = None;
            view.creatures.clear();
            view.state.public_objects.clear();
            for id in 4..=7 {
                view.state
                    .own_hand
                    .push(card(id, "Island", actor, Zone::Hand));
            }
            view.state.hand_sizes = [7; 2];
            view.state.library_sizes = [53; 2];
            view.opening = Some(OpeningView {
                actor,
                stage: OpeningStage::Declare,
                mulligans: [0; 2],
                kept: [false; 2],
                declarations: [None; 2],
            });
            Some(Prompt::Opening(OpeningPrompt::Mulligan {
                actor,
                mulligans: 0,
                may_mulligan: true,
            }))
        }
        Case::Priority => Some(priority(actor)),
        Case::Targets => {
            query = Some(Prompt::ModeCast { mode: 0, cast });
            Some(priority(actor))
        }
        Case::Alternative => {
            cast.spell = ObjectId(2);
            cast.target_count = TargetCount::default();
            cast.alternative = Some(AlternativePrompt::ExileCard {
                life: 1,
                candidates: vec![ObjectId(1)],
            });
            query = Some(Prompt::TargetedCast(cast));
            Some(priority(actor))
        }
        Case::Funding => {
            payment_draft = Some(PaymentDraft {
                action: Box::new(cast.mode_action(0, &cast.targets, [0; 6]).unwrap()),
                abilities: vec![],
            });
            query = Some(Prompt::ManaPayment(ManaPaymentPrompt {
                actor,
                cost,
                available: [0; 6],
                mana_sources: vec![ManaPrompt {
                    actor,
                    source: ObjectId(6),
                    choices: vec![Mana::Blue],
                    amount: 1,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 0,
                }],
                life: None,
                adventure: None,
                convoke: None,
                delve: None,
                escape: None,
            }));
            Some(priority(actor))
        }
        Case::Combat => {
            view.turn.as_mut().unwrap().step = Step::DeclareAttackers;
            Some(Prompt::Turn(TurnPrompt::Attackers(AttackPrompt {
                actor,
                candidates: vec![ObjectId(5)],
                destinations: vec![Target::Player(actor.opponent())],
                required: vec![],
            })))
        }
        Case::Resolution => {
            view.resolving = Some(ResolutionView {
                object: ObjectId(9),
                controller: actor,
                decision_actor: actor,
            });
            Some(Prompt::Resolution(ResolutionPrompt::Scry {
                actor,
                cards: vec![
                    card(7, "Forest", actor, Zone::Library),
                    card(8, "River Scout", actor, Zone::Library),
                ],
            }))
        }
        Case::Triggers => Some(Prompt::Triggers(TriggerPrompt {
            actor,
            abilities: vec![
                trigger(actor, 7, 5, "River Scout"),
                trigger(actor, 8, 6, "Island"),
            ],
        })),
        Case::Terminal => {
            state = State::Finished;
            frame.match_view.wins = [2, 1];
            frame.match_view.completed_games = 3;
            frame.status = Status::Finished(Summary {
                wins: [2, 1],
                draws: 0,
                games: 3,
                winner: Some(Player::One),
            });
            None
        }
        Case::Failure => {
            state = State::Failed;
            error = Some("Desktop worker stopped before startup".into());
            None
        }
        Case::Home | Case::Invalid | Case::Checking | Case::Prepared => unreachable!("selector"),
    };
    if state == State::Running && !matches!(frame.prompt, Some(Prompt::Match(_))) {
        frame.game = Some(view);
    }

    // Leave a stale, explicitly separate inspection projection in the mailbox.
    // Nothing from it may reach either output while inspection is off.
    let other = actor.opponent();
    let mut private = match_view(other);
    private.own_main = [(HIDDEN.to_string(), 60)].into();
    private.own_sideboard = [(HIDDEN.to_string(), 15)].into();
    let inspection = Frame {
        revision: REVISION,
        status: frame.status.clone(),
        match_view: private,
        prompt: None,
        game: frame.game.as_ref().map(|_| {
            let mut view = board(other);
            view.state.own_hand = vec![card(99, HIDDEN, other, Zone::Hand)];
            view
        }),
    };
    Update {
        sequence: 1,
        acknowledged: 0,
        state,
        frame: (state != State::Failed).then_some(frame),
        inspection: (state != State::Failed).then_some(inspection),
        query,
        payment_draft,
        error,
        saved: None,
        saved_sha256: None,
    }
}

/// A deliberately crowded presentation fixture, independent of engine state.
pub fn crowded(actor: Player, hand: usize) -> Update {
    let mut snapshot = update(Case::Priority, actor);
    let frame = snapshot.frame.as_mut().unwrap();
    let view = frame.game.as_mut().unwrap();
    if hand == 0 {
        view.state.own_hand.clear();
        let Some(Prompt::Priority(p)) = &mut frame.prompt else {
            unreachable!()
        };
        p.spells.clear();
        p.lands.clear();
        p.modal_spells.clear();
    }
    while view.state.own_hand.len() < hand {
        let i = view.state.own_hand.len() as u64;
        view.state
            .own_hand
            .push(card(100 + i, "Grove Keeper", actor, Zone::Hand));
    }
    view.state.hand_sizes[actor.index()] = hand;
    view.state.hand_sizes[actor.opponent().index()] = 7;
    for i in 0..27 {
        let owner = if i % 2 == 0 { actor.opponent() } else { actor };
        let name = if i % 3 == 0 { "Forest" } else { "Sentinel" };
        let mut item = card(20 + i, name, owner, Zone::Battlefield);
        item.tapped = i % 5 == 0;
        item.token = i % 4 == 0;
        view.state.public_objects.push(item);
    }
    view.state.public_objects[0]
        .counters
        .insert(mtg_core::CounterKind::PlusOnePlusOne, 2);
    view.transformed_fronts
        .insert(ObjectId(4), "Watchtower".into());
    view.state.public_objects[3].attached_to = Some(ObjectId(4));
    view.creatures[0].damage = 1;
    view.stack = (0..12)
        .map(|i| trigger(actor, 200 + i, 5, "River Scout"))
        .collect();
    snapshot
}
