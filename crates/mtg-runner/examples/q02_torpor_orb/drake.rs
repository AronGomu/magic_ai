use super::{ORB, keep_cards, staged_cast};
use mtg_core::{
    ObjectId,
    Player::{One, Two},
    PublicObject, Zone,
    game::{Action, Effect, Mana, ManaCost, SpellKind, Target, View},
};
use mtg_runner::{
    matches::{Config, Event, MatchRecording},
    session::{Frame, Prompt, Query, Response, Session},
};

const DRAKE: &str = "Gilded Drake";
const BOLT: &str = "Lightning Bolt";

#[derive(PartialEq, Eq)]
enum Branch {
    Suppress,
    Exchange,
    Recheck,
}

pub(super) struct Script {
    branch: Branch,
    cast: Option<(u32, usize, ObjectId)>,
    choice: Option<(usize, ObjectId, ObjectId)>,
    response: Option<usize>,
}

impl Script {
    pub(super) fn new(mode: &str) -> Self {
        let branch = match mode {
            "suppress" => Branch::Suppress,
            "exchange" => Branch::Exchange,
            "recheck" => Branch::Recheck,
            _ => panic!("expected suppress, exchange or recheck"),
        };
        Self {
            branch,
            cast: None,
            choice: None,
            response: None,
        }
    }

    pub(super) fn uses_orb(&self) -> bool {
        self.branch == Branch::Suppress
    }

    pub(super) fn configure(&self, config: &mut Config) {
        let bring_in = &mut config.plans[Two.index()].rules[0].bring_in;
        let replaced = if self.uses_orb() { "Pyrokinesis" } else { ORB };
        assert_eq!(bring_in.remove(replaced), Some(1));
        assert!(bring_in.insert(DRAKE.into(), 1).is_none());
        if !self.uses_orb() {
            let bring_in = &mut config.plans[One.index()].rules[0].bring_in;
            assert_eq!(bring_in.remove(ORB), Some(1));
            assert!(bring_in.insert("Abrade".into(), 1).is_none());
        }
    }

    pub(super) fn retain(&self, frame: &Frame, fallback: &mut Action) {
        if self.cast.is_none() {
            let keep: &[&str] = match self.branch {
                Branch::Suppress => &[ORB, DRAKE],
                Branch::Exchange => &[DRAKE],
                Branch::Recheck => &[DRAKE, BOLT],
            };
            keep_cards(frame, fallback, keep);
            // Hold the witness pieces until both spells can be played in order.
            let announced = match &*fallback {
                Action::PayWithManaAbilities { action, .. } => &**action,
                action => action,
            };
            let hand = &frame.game.as_ref().unwrap().state.own_hand;
            let holds = |id, card| hand.iter().any(|o| o.id == id && o.card == card);
            let reserve = match announced {
                Action::CastCreature { spell, .. } => holds(*spell, DRAKE),
                Action::Cast { spell, .. } if self.branch == Branch::Recheck => {
                    holds(*spell, BOLT) && hand.iter().filter(|o| o.card == BOLT).count() == 1
                }
                _ => false,
            };
            if reserve {
                *fallback = Action::Pass;
            }
        }
    }

    pub(super) fn action(
        &mut self,
        session: &mut Session<'_>,
        frame: &Frame,
        number: u32,
        index: usize,
    ) -> Option<Action> {
        let view = frame.game.as_ref().unwrap();
        if self.cast.is_none() {
            let staged = session.observe_for_payment(Two, true).unwrap();
            let Some(Prompt::Priority(priority)) = staged.prompt else {
                return None;
            };
            let spell = view
                .state
                .own_hand
                .iter()
                .find(|o| o.card == DRAKE && priority.creature_spells.contains(&o.id))?
                .id;
            if battlefield_orb(view).is_some() != self.uses_orb()
                || !view.creatures.iter().any(|c| {
                    let object = public_object(view, c.object).unwrap();
                    object.controller == One && (self.branch != Branch::Recheck || c.toughness <= 3)
                })
                || (self.branch == Branch::Recheck
                    && !view.state.own_hand.iter().any(|o| o.card == BOLT))
            {
                return None;
            }
            let Prompt::CreatureCast(prompt) = session
                .query(frame.revision, Two, Query::CreatureCast(spell))
                .unwrap()
            else {
                unreachable!();
            };
            assert_eq!(
                prompt.cost,
                ManaCost {
                    generic: 1,
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                }
            );
            let action = staged_cast(
                session,
                Two,
                frame.revision,
                Action::CastCreature {
                    spell,
                    payment: [0; 6],
                },
                Some(Mana::Blue),
                (self.branch == Branch::Recheck).then_some(Mana::Red),
            )?;
            assert_eq!(frame.match_view.registered_main.get(DRAKE), None);
            assert_eq!(frame.match_view.registered_sideboard.get(DRAKE), Some(&1));
            assert_eq!(frame.match_view.own_main.get(DRAKE), Some(&1));
            assert_eq!(frame.match_view.main_sizes, [60, 60]);
            assert_eq!(frame.match_view.sideboard_sizes, [15, 15]);
            self.cast = Some((number, index, spell));
            return Some(action);
        }

        if self.uses_orb() || self.cast.unwrap().0 != number {
            return None;
        }
        if self.choice.is_none()
            && let Some(Prompt::TriggerTarget(prompt)) = &frame.prompt
            && let SpellKind::PendingTargetedTrigger {
                source,
                effect: Effect::ExchangeControlOrSacrificeSource,
                ..
            } = prompt.ability.kind
        {
            assert_eq!(prompt.minimum, 0);
            let target = prompt
                .targets
                .iter()
                .filter_map(|target| match target {
                    Target::Object(id) => view.creatures.iter().find(|c| c.object == *id),
                    Target::Player(_) => unreachable!("Drake requested a player target"),
                })
                .min_by_key(|c| c.toughness)
                .expect("the witness needs an opposing creature at entry")
                .object;
            let before = session.inspect().unwrap();
            let choose = |target| Action::ChooseTriggerTarget {
                ability: prompt.ability.object,
                target,
            };
            assert!(
                session
                    .submit(
                        frame.revision,
                        Two,
                        Response::Game(choose(Some(Target::Object(source))))
                    )
                    .is_err()
            );
            assert_eq!(session.inspect().unwrap(), before);
            self.choice = Some((index, source, target));
            return Some(choose(Some(Target::Object(target))));
        }

        if self.branch == Branch::Recheck
            && self.response.is_none()
            && let Some((_, source, target)) = self.choice
            && matches!(view.stack.last().map(|s| &s.kind),
                Some(SpellKind::TargetedTrigger { source: id, .. }) if *id == source)
        {
            let spell = view.state.own_hand.iter().find(|o| o.card == BOLT)?.id;
            let target = Target::Object(target);
            let Prompt::TargetedCast(prompt) = session
                .query(frame.revision, Two, Query::TargetedCast(spell))
                .ok()?
            else {
                unreachable!();
            };
            if prompt.targets.contains(&target) {
                let action = staged_cast(
                    session,
                    Two,
                    frame.revision,
                    Action::Cast {
                        spell,
                        target,
                        payment: [0; 6],
                    },
                    Some(Mana::Red),
                    None,
                )?;
                self.response = Some(index);
                return Some(action);
            }
        }
        None
    }

    pub(super) fn verify(&self, recording: &MatchRecording) {
        let (number, cast, hand_id) = self.cast.expect("no scripted registered Drake cast");
        let game = recording
            .events
            .iter()
            .filter_map(|event| match event {
                Event::Game(game) => Some(game),
                _ => None,
            })
            .nth(number as usize - 1)
            .unwrap();
        let view = |index: usize| &game.checkpoints[index].observations[Two.index()];
        let before = view(cast);
        assert!(
            before
                .state
                .own_hand
                .iter()
                .any(|o| o.id == hand_id && o.card == DRAKE)
        );
        assert!(
            !game.checkpoints[cast].observations[One.index()]
                .characteristics
                .contains_key(&hand_id)
        );
        let stack_id = view(cast + 1)
            .state
            .public_objects
            .iter()
            .find(|o| o.card == DRAKE && o.zone == Zone::Stack && o.owner == Two)
            .unwrap()
            .id;
        assert_ne!(stack_id, hand_id);
        let (entry, drake) = (cast + 2..game.checkpoints.len())
            .find_map(|i| {
                view(i)
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.card == DRAKE && o.owner == Two && o.zone == Zone::Battlefield)
                    .map(|drake| (i, drake))
            })
            .expect("Drake spell did not resolve");
        assert_ne!(drake.id, stack_id);
        assert_ne!(drake.id, hand_id);
        assert!(public_object(view(entry), stack_id).is_none());
        assert_eq!(drake.controller, Two);
        let entrant = view(entry)
            .creatures
            .iter()
            .find(|c| c.object == drake.id)
            .unwrap();
        assert_eq!((entrant.power, entrant.toughness), (3, 3));
        assert!(
            view(entry).characteristics[&drake.id]
                .abilities
                .contains("Flying")
        );
        assert_eq!(
            public_object(&game.checkpoints[entry].observations[One.index()], drake.id),
            Some(drake)
        );
        if self.uses_orb() {
            let orb = battlefield_orb(before).unwrap();
            assert_eq!(battlefield_orb(view(entry - 1)), Some(orb));
            assert_eq!(battlefield_orb(view(entry)), Some(orb));
            assert!(
                view(entry).characteristics[&orb.id]
                    .abilities
                    .contains("printed")
            );
            assert!(
                view(entry)
                    .creatures
                    .iter()
                    .any(|c| public_object(view(entry), c.object).unwrap().controller == One)
            );
            assert!(game.checkpoints[entry].trigger_target_prompt.is_none());
            assert!(game.checkpoints[entry].trigger_prompt.is_none());
            assert!(view(entry).stack.is_empty());
            println!(
                "Drake suppressed: game {number}, cast {cast}, entry {entry}, IDs {hand_id:?} -> {stack_id:?} -> {:?}, Orb {:?}",
                drake.id, orb.id
            );
            return;
        }

        let (choice, source, target) = self.choice.expect("no Drake target decision");
        assert_eq!(source, drake.id);
        assert_eq!(entry, choice);
        let target_before = public_object(view(choice), target).unwrap();
        assert_eq!(target_before.controller, One);
        let trigger = &game.checkpoints[choice]
            .trigger_target_prompt
            .as_ref()
            .unwrap()
            .ability;
        let chosen = view(choice + 1).stack.last().unwrap();
        assert_eq!(chosen.object, trigger.object);
        assert!(
            matches!(chosen.kind, SpellKind::TargetedTrigger { target: Some(Target::Object(id)), .. } if id == target)
        );
        let resolved = (choice + 2..game.checkpoints.len())
            .find(|&i| view(i).stack.iter().all(|s| s.object != trigger.object))
            .unwrap();
        assert!((cast..=resolved).all(|i| battlefield_orb(view(i)).is_none()));
        if self.branch == Branch::Exchange {
            let drake_after = public_object(view(resolved), source).unwrap();
            let target_after = public_object(view(resolved), target).unwrap();
            assert_eq!(
                (drake_after.zone, drake_after.owner, drake_after.controller),
                (Zone::Battlefield, Two, One)
            );
            assert_eq!(
                (
                    target_after.zone,
                    target_after.owner,
                    target_after.controller
                ),
                (Zone::Battlefield, target_before.owner, Two)
            );
        } else {
            let response = self
                .response
                .expect("no Bolt in response to the selected exchange");
            assert!(response < resolved);
            let after_bolt = (response + 1..resolved)
                .find(|&i| public_object(view(i), target).is_none())
                .expect("the target did not leave while the exchange was on stack");
            assert!(
                view(after_bolt)
                    .stack
                    .iter()
                    .any(|s| s.object == trigger.object)
            );
            assert_eq!(public_object(view(after_bolt), source), Some(drake));
            assert_eq!(public_object(view(resolved - 1), source), Some(drake));
            assert!(public_object(view(resolved - 1), target).is_none());
            assert!(public_object(view(resolved), source).is_none());
            let grave = view(resolved)
                .state
                .public_objects
                .iter()
                .find(|o| o.card == DRAKE && o.zone == Zone::Graveyard && o.owner == Two)
                .unwrap();
            assert!(![hand_id, stack_id, source].contains(&grave.id));
            println!(
                "Bolt response {response}, target loss {after_bolt}, Drake graveyard ID {:?}",
                grave.id
            );
        }
        println!(
            "Drake unsuppressed: game {number}, cast {cast}, entry {entry}, target {target:?}, trigger {:?}, resolve {resolved}, IDs {hand_id:?} -> {stack_id:?} -> {source:?}",
            trigger.object
        );
    }
}

fn public_object(view: &View, id: ObjectId) -> Option<&PublicObject> {
    view.state.public_objects.iter().find(|o| o.id == id)
}

fn battlefield_orb(view: &View) -> Option<&PublicObject> {
    view.state
        .public_objects
        .iter()
        .find(|o| o.card == ORB && o.zone == Zone::Battlefield)
}
