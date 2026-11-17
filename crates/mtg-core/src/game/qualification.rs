//! Opt-in fixture operations, not gameplay actions. All rules work delegates to
//! the authoritative modules; no target/counter/grant implementation is copied.
use super::*;
impl Game<'_> {
    /// Query a saved source's effect predicate independently of payment/priority.
    /// Like the native adapters, this is target enumeration, not a legal cast.
    pub fn qualification_targets(&self, actor: Player, card: &str, effect: &Effect) -> Vec<Target> {
        casting::legal_targets(
            self.definitions,
            &self.snapshot,
            &targeting::Source::card(self.definitions, actor, card),
            effect,
        )
    }
    /// Non-targeted fixture control change; does not claim a companion spell.
    pub fn qualification_control(&mut self, object: ObjectId, actor: Player) -> Result<(), Error> {
        if control::gain(&mut self.snapshot, object, actor) {
            Ok(())
        } else {
            Err(Error::Object)
        }
    }
    /// Non-targeted fixture zone transition through the normal zone machinery.
    pub fn qualification_move(&mut self, object: ObjectId, zone: Zone) -> Result<ObjectId, Error> {
        let id = zones::move_object(self.definitions, &mut self.snapshot, object, zone)?;
        state_based_actions(self.definitions, &mut self.snapshot)?;
        Ok(id)
    }
    /// Empty-stack end-step to next upkeep boundary, matching M02's bounded
    /// native Cleanup/Untap component comparison. It is not a full native turn.
    pub fn qualification_cleanup(&mut self) -> Result<(), Error> {
        if !self.snapshot.stack.is_empty() || self.snapshot.resolving.is_some() {
            return Err(Error::Timing);
        }
        self.snapshot.turn.as_mut().ok_or(Error::Timing)?.step = Step::End;
        self.snapshot.passes = 0;
        let p = self.snapshot.state.priority;
        self.act(p, &Action::Pass)?;
        self.act(p.opponent(), &Action::Pass)
    }
}
