//! Crew costs use current creature power. The animation is a separate stack effect.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrewCandidate {
    pub creature: ObjectId,
    pub power: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrewPrompt {
    pub actor: Player,
    pub source: ObjectId,
    pub required_power: u16,
    pub candidates: Vec<CrewCandidate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrewSource {
    pub source: ObjectId,
    pub required_power: u16,
    pub ready_to_attack: bool,
}

impl CrewPrompt {
    pub fn selected_power(&self, selected: &[ObjectId]) -> Option<i64> {
        let mut unique = BTreeSet::new();
        selected.iter().try_fold(0, |total, id| {
            if !unique.insert(id) {
                return None;
            }
            let candidate = self.candidates.iter().find(|c| c.creature == *id)?;
            Some(total + i64::from(candidate.power))
        })
    }

    pub(super) fn can_pay(&self) -> bool {
        self.candidates
            .iter()
            .map(|c| i64::from(c.power.max(0)))
            .sum::<i64>()
            >= i64::from(self.required_power)
    }

    pub(super) fn source_option(&self, defs: &Definitions, s: &Snapshot) -> CrewSource {
        let source = self.source;
        CrewSource {
            source,
            required_power: self.required_power,
            ready_to_attack: !s.state.objects[&source].tapped
                && (!s.tap_unready.contains(&source)
                    || continuous::current(defs, &s.state, source)
                        .is_some_and(|value| value.abilities.contains("Haste"))),
        }
    }
}

fn prompt(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<CrewPrompt, Error> {
    if s.turn.is_none() {
        return Err(Error::Timing);
    }
    let vehicle = s
        .state
        .objects
        .get(&source)
        .filter(|o| o.zone == Zone::Battlefield && o.controller == actor)
        .ok_or(Error::IllegalObject)?;
    let Definition::Vehicle { crew, .. } = s.state.faces(vehicle).definition(defs) else {
        return Err(Error::IllegalObject);
    };
    prohibitions::check_nonmana_activation(defs, s, source)?;
    let candidates = s
        .state
        .objects
        .values()
        .filter(|o| {
            o.id != source && o.zone == Zone::Battlefield && o.controller == actor && !o.tapped
        })
        .filter_map(|o| {
            let (power, _) = creature_stats(defs, &s.state, o.id)?;
            Some(CrewCandidate {
                creature: o.id,
                power,
            })
        })
        .collect();
    Ok(CrewPrompt {
        actor,
        source,
        required_power: *crew,
        candidates,
    })
}

impl Game<'_> {
    pub fn crew_prompt(&self, actor: Player, source: ObjectId) -> Result<CrewPrompt, Error> {
        self.require_priority(actor)?;
        prompt(self.definitions, &self.snapshot, actor, source)
    }
}

pub(super) fn activate(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    creatures: &[ObjectId],
) -> Result<(), Error> {
    let prompt = prompt(defs, s, actor, source)?;
    if !prompt
        .selected_power(creatures)
        .is_some_and(|power| power >= i64::from(prompt.required_power))
    {
        return Err(Error::Payment);
    }
    let source_card = s.state.objects[&source].card.clone();
    for id in creatures {
        s.state.objects.get_mut(id).unwrap().tapped = true;
    }
    artifacts::push(
        s,
        actor,
        SpellKind::Ability {
            source,
            source_card,
            instructions: vec![Instruction::Crew],
        },
    )
}

pub(super) fn resolve(
    defs: &Definitions,
    s: &mut Snapshot,
    source: ObjectId,
    actor: Player,
) -> Result<(), Error> {
    if s.state
        .objects
        .get(&source)
        .is_some_and(|o| o.zone == Zone::Battlefield)
    {
        continuous::install(
            defs,
            s,
            source,
            actor,
            continuous::Selection::Source,
            vec![layers::Change::Types {
                add: [CardType::Artifact, CardType::Creature].into(),
                remove: BTreeSet::new(),
            }],
            continuous::Duration::UntilCleanup,
        )?;
    }
    Ok(())
}
