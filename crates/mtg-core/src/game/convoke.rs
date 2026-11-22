//! Creature contributions to a locked spell cost (CR 702.51).
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConvokeCandidate {
    pub creature: ObjectId,
    pub card: String,
    pub colors: BTreeSet<Color>,
}

/// A payment window where the spell forbids spending mana.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConvokePrompt {
    pub candidates: Vec<ConvokeCandidate>,
}

const COLOR_SETS: usize = 1 << Color::ALL.len();
const FIRST_GROUP: usize = 1 + 5 + HYBRID_COLORS.len();
const SINK: usize = FIRST_GROUP + COLOR_SETS;
type ColoredSymbols = [(usize, u16); FIRST_GROUP - 1];

impl ConvokeCandidate {
    fn color_mask(&self) -> usize {
        self.colors
            .iter()
            .fold(0, |mask, &color| mask | (1 << Mana::from(color).index()))
    }
}

impl ConvokePrompt {
    /// A deterministic complete payment, using as much delve as possible.
    pub fn payment(
        &self,
        cost: &ManaCost,
        delve_available: usize,
    ) -> Option<(Vec<ObjectId>, usize)> {
        let exile_count = delve_available.min(usize::from(cost.generic));
        let (colored, generic) = symbols(cost, exile_count)?;
        if self.candidates.len() < symbol_count(&colored) + generic {
            return None;
        }
        let mut groups: [Vec<_>; COLOR_SETS] = std::array::from_fn(|_| Vec::new());
        for candidate in &self.candidates {
            groups[candidate.color_mask()].push(candidate.creature);
        }
        let used = match_colors(&colored, groups.each_ref().map(Vec::len))?;
        let mut creatures: Vec<_> = groups
            .iter()
            .zip(used)
            .flat_map(|(group, count)| group.iter().take(count).copied())
            .collect();
        creatures.extend(
            groups
                .iter()
                .zip(used)
                .flat_map(|(group, count)| group.iter().skip(count).copied())
                .take(generic),
        );
        Some((creatures, exile_count))
    }

    /// Each selected creature covers one symbol. No object can pay twice.
    pub fn validate(&self, cost: &ManaCost, creatures: &[ObjectId]) -> Result<(), Error> {
        let (colored, generic) = symbols(cost, 0).ok_or(Error::Payment)?;
        if creatures.len() != symbol_count(&colored) + generic {
            return Err(Error::Payment);
        }
        let mut chosen: BTreeSet<_> = creatures.iter().copied().collect();
        if chosen.len() != creatures.len() {
            return Err(Error::Payment);
        }
        let mut counts = [0; COLOR_SETS];
        for candidate in &self.candidates {
            if chosen.remove(&candidate.creature) {
                counts[candidate.color_mask()] += 1;
            }
        }
        if !chosen.is_empty() || match_colors(&colored, counts).is_none() {
            return Err(Error::Payment);
        }
        Ok(())
    }
}

fn symbols(cost: &ManaCost, exile_count: usize) -> Option<(ColoredSymbols, usize)> {
    let cost = cost.mana_payment_cost([0; 5]).ok()?;
    if cost.required[Mana::Colorless.index()] != 0 {
        return None;
    }
    let colored = std::array::from_fn(|i| {
        if i < Color::ALL.len() {
            (1 << i, cost.required[i])
        } else {
            let hybrid = i - Color::ALL.len();
            let (left, right) = HYBRID_COLORS[hybrid];
            ((1 << left) | (1 << right), cost.hybrid[hybrid])
        }
    });
    Some((colored, usize::from(cost.generic) - exile_count))
}

fn symbol_count(colored: &[(usize, u16)]) -> usize {
    colored.iter().map(|&(_, count)| usize::from(count)).sum()
}

/// Match colored symbols to distinct creatures grouped by their current colors.
/// A residual path can move a hybrid symbol to a different group when necessary.
fn match_colors(
    colored: &[(usize, u16)],
    groups: [usize; COLOR_SETS],
) -> Option<[usize; COLOR_SETS]> {
    let mut residual = [[0; SINK + 1]; SINK + 1];
    let needed = symbol_count(colored);
    for (i, &(colors, amount)) in colored.iter().enumerate() {
        let symbol = i + 1;
        residual[0][symbol] = u32::from(amount);
        if amount != 0 {
            for (group, count) in groups.iter().enumerate() {
                if group & colors != 0 && *count != 0 {
                    residual[symbol][FIRST_GROUP + group] = u32::from(amount);
                }
            }
        }
    }
    for (group, count) in groups.into_iter().enumerate() {
        residual[FIRST_GROUP + group][SINK] = count.min(needed) as u32;
    }
    if payments::match_payment(&mut residual, SINK) as usize != needed {
        return None;
    }
    Some(std::array::from_fn(|group| {
        residual[SINK][FIRST_GROUP + group] as usize
    }))
}

pub(super) fn candidates(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
) -> Result<ConvokePrompt, Error> {
    let current = continuous::active(defs, &s.state)
        .then(|| continuous::evaluate_state(defs, &s.state))
        .transpose()?;
    Ok(ConvokePrompt {
        candidates: s
            .state
            .objects
            .values()
            .filter(|o| o.zone == Zone::Battlefield && !o.tapped)
            .filter_map(|o| {
                let faces = s.state.faces(o);
                let value = current.as_ref().map(|values| &values[&o.id]);
                let controlled = value.map_or(o.controller, |v| v.controller) == actor;
                let creature = value.map_or_else(
                    || {
                        faces
                            .definition(defs)
                            .card_types()
                            .contains(&CardType::Creature)
                    },
                    |v| v.types.contains(&CardType::Creature),
                );
                (controlled && creature).then(|| ConvokeCandidate {
                    creature: o.id,
                    card: o.card.clone(),
                    colors: value.map_or_else(|| faces.colors(defs), |v| v.colors.clone()),
                })
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hybrid_match_can_reassign_a_creature_to_reserve_its_color() {
        let candidate = |id, colors: &[Color]| ConvokeCandidate {
            creature: ObjectId(id),
            card: format!("Creature {id}"),
            colors: colors.iter().copied().collect(),
        };
        let prompt = ConvokePrompt {
            candidates: vec![
                candidate(1, &[Color::White, Color::Green]),
                candidate(2, &[Color::Blue, Color::Green]),
                candidate(3, &[]),
            ],
        };
        let mut cost = ManaCost {
            generic: 2,
            ..Default::default()
        };
        cost.hybrid[0] = 1; // W/U can use either colored creature.
        cost.hybrid[1] = 1; // W/B can only use the first creature.
        assert!(prompt.payment(&cost, 0).is_none());
        let (taps, delves) = prompt.payment(&cost, 1).unwrap();
        assert_eq!(delves, 1);
        cost.generic -= 1;
        assert_eq!(prompt.validate(&cost, &taps), Ok(()));
        assert_eq!(
            prompt.validate(&cost, &[ObjectId(1), ObjectId(3)]),
            Err(Error::Payment)
        );
        cost.generic = 0;
        cost.required[Mana::Colorless.index()] = 1;
        assert_eq!(prompt.validate(&cost, &taps), Err(Error::Payment));
    }
}
