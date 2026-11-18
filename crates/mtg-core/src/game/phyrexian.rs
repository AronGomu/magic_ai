//! Printed Phyrexian symbols and their announced mana/life payment choices.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhyrexianPrompt {
    /// Each selected symbol costs two life. Selecting fewer remains legal,
    /// provided the remaining colored and generic mana can be paid.
    pub maximum_life_symbols: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhyrexianPayment {
    pub life_symbols: [u16; 5],
    pub payment: [u16; 6],
}

pub(super) fn no_symbols(symbols: &[u16; 5]) -> bool {
    *symbols == [0; 5]
}

impl ManaCost {
    pub fn has_phyrexian(&self) -> bool {
        !no_symbols(&self.phyrexian)
    }

    /// Replace announced life-paid symbols with life, and the others with
    /// colored mana (CR 601.2b). This does not alter the printed card definition.
    pub fn mana_payment_cost(&self, life_symbols: [u16; 5]) -> Result<Self, Error> {
        let mut result = self.clone();
        for (i, life) in life_symbols.into_iter().enumerate() {
            let mana = self.phyrexian[i].checked_sub(life).ok_or(Error::Payment)?;
            result.required[i] = result.required[i]
                .checked_add(mana)
                .ok_or(Error::Capacity)?;
        }
        result.phyrexian = [0; 5];
        Ok(result)
    }

    /// A bounded feasibility witness with the fewest life-paid symbols for
    /// this pool and total cost. Does not enumerate payment combinations.
    /// Policies may choose this witness; every other legal allocation remains
    /// available to humans and is independently validated by casting.
    pub fn minimum_life_payment(&self, available: [u16; 6], life: i32) -> Option<PhyrexianPayment> {
        if self.has_hybrid() {
            return payments::allocate(self, available, life);
        }
        let mut remaining = available;
        for (left, required) in remaining.iter_mut().zip(self.required) {
            *left = left.checked_sub(required)?;
        }
        let mut life_symbols = self.phyrexian;
        let mut colored_symbols = [0; 5];
        for i in 0..5 {
            colored_symbols[i] = remaining[i].min(self.phyrexian[i]);
            life_symbols[i] -= colored_symbols[i];
            remaining[i] -= colored_symbols[i];
        }
        let surplus: u32 = remaining.into_iter().map(u32::from).sum();
        let mut short = u32::from(self.generic).saturating_sub(surplus);
        // A symbol paid with life can free one colored mana for a generic cost.
        for i in 0..5 {
            let release = short.min(u32::from(colored_symbols[i])) as u16;
            life_symbols[i] += release;
            short -= u32::from(release);
        }
        let life_paid = life_symbols.into_iter().map(u32::from).sum::<u32>() * 2;
        if short != 0 || i64::from(life_paid) > i64::from(life) {
            return None;
        }
        let adjusted = self.mana_payment_cost(life_symbols).ok()?;
        let mut payment = adjusted.required;
        let mut generic = adjusted.generic;
        for i in [5, 0, 1, 2, 3, 4] {
            let spend = generic.min(available[i] - payment[i]);
            payment[i] += spend;
            generic -= spend;
        }
        (generic == 0).then_some(PhyrexianPayment {
            life_symbols,
            payment,
        })
    }
}

pub(super) fn prompt(
    cost: &ManaCost,
    available: Option<[u16; 6]>,
    life: i32,
) -> Option<PhyrexianPrompt> {
    if !cost.has_phyrexian()
        || available.is_some_and(|pool| cost.minimum_life_payment(pool, life).is_none())
    {
        return None;
    }
    Some(PhyrexianPrompt {
        maximum_life_symbols: (life.max(0) as u32 / 2)
            .min(cost.phyrexian.into_iter().map(u32::from).sum()),
    })
}

#[cfg(test)]
mod tests;
