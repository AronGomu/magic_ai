//! Fixed-size matching for ordinary two-colored hybrid symbols. Capacities are
//! counts, so payment work does not grow with the number of printed symbols.
use super::*;

/// W/U, W/B, W/R, W/G, U/B, U/R, U/G, B/R, B/G, R/G.
/// Monocolored, colorless and Phyrexian hybrid symbols are not represented.
pub const HYBRID_COLORS: [(usize, usize); 10] = [
    (0, 1),
    (0, 2),
    (0, 3),
    (0, 4),
    (1, 2),
    (1, 3),
    (1, 4),
    (2, 3),
    (2, 4),
    (3, 4),
];

pub(super) fn no_hybrid(symbols: &[u16; 10]) -> bool {
    *symbols == [0; 10]
}

const SOURCE: usize = 0;
const COLORS: usize = 11;
const SINK: usize = 16;
const PHYREXIAN: usize = 17;
const N: usize = 18;

struct Matching {
    residual: [[u32; N]; N],
}
impl Matching {
    fn new(hybrid: [u16; 10], pool: [u16; 6]) -> Self {
        let mut result = Self {
            residual: [[0; N]; N],
        };
        for (i, (a, b)) in HYBRID_COLORS.into_iter().enumerate() {
            let count = u32::from(hybrid[i]);
            result.residual[SOURCE][i + 1] = count;
            result.residual[i + 1][COLORS + a] = count;
            result.residual[i + 1][COLORS + b] = count;
        }
        for (i, amount) in pool.into_iter().take(5).enumerate() {
            result.residual[COLORS + i][SINK] = u32::from(amount);
        }
        result
    }

    // Edmonds–Karp on 18 vertices, independent of numeric capacities. Residual
    // paths reassign earlier hybrid choices when a later symbol needs a color.
    fn fill(&mut self) -> u32 {
        match_payment(&mut self.residual, SINK)
    }
}

/// Fill a payment network rooted at 0, leaving the matching in its residual edges.
pub(super) fn match_payment<const N: usize>(residual: &mut [[u32; N]; N], sink: usize) -> u32 {
    let mut total = 0;
    loop {
        let mut parent = [N; N];
        parent[SOURCE] = SOURCE;
        let mut queue = std::collections::VecDeque::from([SOURCE]);
        while let Some(from) = queue.pop_front() {
            for (to, previous) in parent.iter_mut().enumerate() {
                if *previous == N && residual[from][to] > 0 {
                    *previous = from;
                    queue.push_back(to);
                }
            }
        }
        if parent[sink] == N {
            return total;
        }
        let mut amount = u32::MAX;
        let mut to = sink;
        while to != SOURCE {
            let from = parent[to];
            amount = amount.min(residual[from][to]);
            to = from;
        }
        let mut to = sink;
        while to != SOURCE {
            let from = parent[to];
            residual[from][to] -= amount;
            residual[to][from] += amount;
            to = from;
        }
        total += amount;
    }
}

impl ManaCost {
    pub fn has_hybrid(&self) -> bool {
        !no_hybrid(&self.hybrid)
    }

    /// Deterministic mana-only witness, with colorless spent on generic first.
    /// The validator also accepts every other legal allocation.
    pub fn mana_payment(&self, available: [u16; 6]) -> Option<[u16; 6]> {
        let cost = self.mana_payment_cost([0; 5]).ok()?;
        allocate(&cost, available, 0).map(|p| p.payment)
    }

    /// Validate an exact mana-only allocation, including hybrid matching.
    pub fn validate_mana_payment(
        &self,
        payment: [u16; 6],
        available: [u16; 6],
    ) -> Result<(), Error> {
        let cost = self.mana_payment_cost([0; 5])?;
        let amount: u32 = payment.into_iter().map(u32::from).sum();
        let needed = u32::from(cost.generic)
            + cost.required.into_iter().map(u32::from).sum::<u32>()
            + cost.hybrid.into_iter().map(u32::from).sum::<u32>();
        if amount != needed
            || payment.into_iter().zip(available).any(|(p, a)| p > a)
            || allocate(&cost, payment, 0).is_none()
        {
            return Err(Error::Payment);
        }
        Ok(())
    }

    /// Missing mandatory colored/colorless symbols, ignoring generic costs.
    /// Treats ordinary Phyrexian symbols as mana, for public mana-source choices.
    pub fn colored_shortfall(&self, available: [u16; 6]) -> u32 {
        let Ok(cost) = self.mana_payment_cost([0; 5]) else {
            return u32::MAX;
        };
        let mut remaining = available;
        let mut missing = 0;
        for (left, required) in remaining.iter_mut().zip(cost.required) {
            missing += u32::from(required.saturating_sub(*left));
            *left = left.saturating_sub(required);
        }
        let mut matching = Matching::new(cost.hybrid, remaining);
        missing + cost.hybrid.into_iter().map(u32::from).sum::<u32>() - matching.fill()
    }
}

/// Reserve required mana, then satisfy every hybrid symbol before maximizing
/// mana-paid Phyrexian symbols. The second flow may reroute hybrid assignments,
/// but never unsatisfies one. Reserve generic capacity before that second flow.
pub(super) fn allocate(
    cost: &ManaCost,
    available: [u16; 6],
    life: i32,
) -> Option<PhyrexianPayment> {
    if !cost.has_hybrid() {
        return cost.minimum_life_payment(available, life);
    }
    let mut remaining = available;
    for (left, required) in remaining.iter_mut().zip(cost.required) {
        *left = left.checked_sub(required)?;
    }
    let hybrids: u32 = cost.hybrid.into_iter().map(u32::from).sum();
    let surplus: u32 = remaining.into_iter().map(u32::from).sum();
    let optional = surplus.checked_sub(hybrids + u32::from(cost.generic))?;
    let mut matching = Matching::new(cost.hybrid, remaining);
    if matching.fill() != hybrids {
        return None;
    }
    matching.residual[SOURCE][PHYREXIAN] = optional;
    for (i, count) in cost.phyrexian.into_iter().enumerate() {
        matching.residual[PHYREXIAN][COLORS + i] = u32::from(count);
    }
    matching.fill();
    let mut life_symbols = cost.phyrexian;
    for (i, count) in life_symbols.iter_mut().enumerate() {
        *count -= matching.residual[COLORS + i][PHYREXIAN] as u16;
    }
    let life_paid = life_symbols.into_iter().map(u32::from).sum::<u32>() * 2;
    if i64::from(life_paid) > i64::from(life) {
        return None;
    }
    let mut payment = cost.required;
    for (i, paid) in payment.iter_mut().take(5).enumerate() {
        // Each color's flow is bounded by its remaining u16 pool capacity.
        *paid += matching.residual[SINK][COLORS + i] as u16;
    }
    let mut generic = cost.generic;
    for i in [5, 0, 1, 2, 3, 4] {
        let used = generic.min(available[i] - payment[i]);
        payment[i] += used;
        generic -= used;
    }
    (generic == 0).then_some(PhyrexianPayment {
        life_symbols,
        payment,
    })
}

#[cfg(test)]
mod tests;
