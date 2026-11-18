//! Supported artifact tap-and-sacrifice abilities with player targets.
use super::*;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArtifactAbility {
    LookAndDelayedDraw { look: usize, draw: usize },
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
    named::require_nonmana_activation(defs, s, source)?;
    Ok(ability)
}
impl Game<'_> {
    pub fn artifact_activation_prompt(
        &self,
        actor: Player,
        source: ObjectId,
    ) -> Result<ArtifactActivationPrompt, Error> {
        self.require_priority(actor)?;
        ability(self.definitions, &self.snapshot, actor, source)?;
        Ok(ArtifactActivationPrompt {
            actor,
            source,
            targets: [Player::One, Player::Two]
                .into_iter()
                .filter(|p| {
                    targeting::permits(
                        self.definitions,
                        &self.snapshot,
                        &targeting::Source::object(self.definitions, &self.snapshot, actor, source),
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
    let ArtifactAbility::LookAndDelayedDraw { look, draw } = *ability(defs, s, actor, source)?;
    if !targeting::permits(
        defs,
        s,
        &targeting::Source::object(defs, s, actor, source),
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
            effect: Effect::LookAndDelayedDraw { look, draw },
        },
    });
    s.passes = 0;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn defs() -> Definitions {
        Definitions::from([(
            "bauble".into(),
            Definition::Artifact {
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: Default::default(),
                cost: ManaCost::default(),
                ability: Some(ArtifactAbility::LookAndDelayedDraw { look: 1, draw: 1 }),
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
        let defs = defs();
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
        let defs = defs();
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
}
