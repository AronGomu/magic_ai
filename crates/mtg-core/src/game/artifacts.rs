//! Supported artifact tap-and-sacrifice abilities with player targets.
use super::*;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArtifactAbility {
    LookAndDelayedDraw { look: usize, draw: usize },
    LookAtRandomHandCardAndDelayedDraw { draw: usize },
    ExileTargetGraveyard,
}

impl ArtifactAbility {
    fn effect(&self) -> Effect {
        match *self {
            Self::LookAndDelayedDraw { look, draw } => Effect::LookAndDelayedDraw { look, draw },
            Self::LookAtRandomHandCardAndDelayedDraw { draw } => {
                Effect::LookAtRandomHandCardAndDelayedDraw { draw }
            }
            Self::ExileTargetGraveyard => Effect::ExileTargetGraveyard,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactActivationPrompt {
    pub actor: Player,
    pub source: ObjectId,
    pub targets: Vec<Player>,
}
fn ability<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<&'a ArtifactAbility, Error> {
    if s.turn.is_none() {
        return Err(Error::Timing);
    }
    let object = s.state.objects.get(&source).ok_or(Error::Object)?;
    if object.zone != Zone::Battlefield
        || object.controller != actor
        || object.tapped
        || !continuous::tap_ready(defs, s, source)
    {
        return Err(Error::IllegalObject);
    }
    let Definition::Artifact {
        ability: Some(ability),
        ..
    } = &defs[&object.card]
    else {
        return Err(Error::IllegalObject);
    };
    prohibitions::check_nonmana_activation(defs, s, source)?;
    Ok(ability)
}
impl Game<'_> {
    pub fn artifact_activation_prompt(
        &self,
        actor: Player,
        source: ObjectId,
    ) -> Result<ArtifactActivationPrompt, Error> {
        self.require_priority(actor)?;
        let effect = ability(self.definitions, &self.snapshot, actor, source)?.effect();
        let targeting_source =
            targeting::Source::ability(self.definitions, &self.snapshot, actor, source);
        Ok(ArtifactActivationPrompt {
            actor,
            source,
            targets: [Player::One, Player::Two]
                .into_iter()
                .filter(|p| {
                    spell_target(
                        self.definitions,
                        &self.snapshot,
                        &targeting_source,
                        &effect,
                        Target::Player(*p),
                    )
                })
                .collect(),
        })
    }
}
pub(super) fn activate(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    target: Player,
) -> Result<(), Error> {
    let effect = ability(defs, s, actor, source)?.effect();
    if !spell_target(
        defs,
        s,
        &targeting::Source::ability(defs, s, actor, source),
        &effect,
        Target::Player(target),
    ) {
        return Err(Error::Target);
    }
    let source_card = s.state.objects[&source].card.clone();
    // A noncreature artifact may pay a tap cost on the turn it enters.
    s.state.objects.get_mut(&source).unwrap().tapped = true;
    zones::move_cost(defs, s, source, ZoneCost::Sacrifice)?;
    let object = ObjectId(s.state.next_id);
    s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
    s.stack.push(Spell {
        cost_choice: None,
        object,
        controller: actor,
        kind: SpellKind::TargetedAbility {
            source,
            source_card,
            target: Target::Player(target),
            effect,
        },
    });
    s.passes = 0;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn defs(ability: ArtifactAbility) -> Definitions {
        Definitions::from([(
            "bauble".into(),
            Definition::Artifact {
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: Default::default(),
                cost: ManaCost::default(),
                ability: Some(ability),
            },
        )])
    }
    fn setup() -> Setup {
        Setup {
            active: Player::One,
            life: [20, 20],
            objects: vec![SetupObject {
                card: "bauble".into(),
                owner: Player::One,
                zone: Zone::Battlefield,
            }],
        }
    }
    #[test]
    fn sacrifice_and_ability_allocation_rollback_together_and_tapped_sources_fail() {
        let defs = defs(ArtifactAbility::ExileTargetGraveyard);
        let mut g = Game::with_turns(&defs, &setup()).unwrap();
        let action = Action::ActivateArtifact {
            source: ObjectId(1),
            target: Player::Two,
        };
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(1))
            .unwrap()
            .tapped = true;
        let before = g.snapshot().clone();
        assert_eq!(g.act(Player::One, &action), Err(Error::IllegalObject));
        assert_eq!(g.snapshot(), &before);
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(1))
            .unwrap()
            .tapped = false;
        for next in [u64::MAX - 1, u64::MAX] {
            g.snapshot.state.next_id = next;
            let before = g.snapshot().clone();
            assert_eq!(g.act(Player::One, &action), Err(Error::Capacity));
            assert_eq!(g.snapshot(), &before);
        }
    }
    #[test]
    fn failed_upkeep_trigger_allocation_restores_turn_and_delayed_effect() {
        let defs = defs(ArtifactAbility::LookAndDelayedDraw { look: 1, draw: 1 });
        let mut g = Game::with_turns(&defs, &setup()).unwrap();
        g.act(
            Player::One,
            &Action::ActivateArtifact {
                source: ObjectId(1),
                target: Player::Two,
            },
        )
        .unwrap();
        g.act(Player::One, &Action::Pass).unwrap();
        g.act(Player::Two, &Action::Pass).unwrap();
        assert_eq!(g.snapshot.delayed_triggers.len(), 1);
        // Controlled phase/allocator fixture: drive the real end-step transition transaction.
        g.snapshot.turn.as_mut().unwrap().step = Step::End;
        g.act(Player::One, &Action::Pass).unwrap();
        g.snapshot.state.next_id = u64::MAX;
        let before = g.snapshot().clone();
        assert_eq!(g.act(Player::Two, &Action::Pass), Err(Error::Capacity));
        assert_eq!(g.snapshot(), &before);
    }

    #[test]
    fn no_legal_player_omits_the_source_and_rejects_activation_atomically() {
        let defs = defs(ArtifactAbility::ExileTargetGraveyard);
        let mut g = Game::with_turns(&defs, &setup()).unwrap();
        for player in [Player::One, Player::Two] {
            targeting::grant(
                &mut g.snapshot,
                player,
                TargetingRestriction::Shroud,
                true,
                false,
            );
        }
        let actor = Player::One;
        let source = ObjectId(1);
        assert!(
            g.priority_prompt(actor)
                .unwrap()
                .artifact_ability_sources
                .is_empty()
        );
        assert!(
            g.artifact_activation_prompt(actor, source)
                .unwrap()
                .targets
                .is_empty()
        );
        let before = g.snapshot().clone();
        for target in [Player::One, Player::Two] {
            assert_eq!(
                g.act(actor, &Action::ActivateArtifact { source, target }),
                Err(Error::Target)
            );
            assert_eq!(g.snapshot(), &before);
        }
    }
}
