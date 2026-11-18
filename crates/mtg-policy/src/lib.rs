//! Bounded actor-view policies for development games; no qualification claims.
pub mod controlled;
pub mod decisions;
pub mod generalist;
pub mod match_play;
pub mod opening;
pub mod rules;
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct WorkBudget {
    pub remaining: u64,
}
impl WorkBudget {
    pub const EXHAUSTED: &'static str = "policy work budget exhausted";

    pub fn spend(&mut self, units: u64) -> Result<(), &'static str> {
        self.remaining = self.remaining.checked_sub(units).ok_or(Self::EXHAUSTED)?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn budget_is_work_not_time() {
        let mut b = WorkBudget { remaining: 3 };
        assert!(b.spend(4).is_err());
        assert_eq!(b.remaining, 3);
        assert!(b.spend(3).is_ok());
    }
}
