use super::turns::Pending;
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Keyword {
    Shadow,
    Defender,
    Flying,
    Reach,
    Haste,
    Vigilance,
    Menace,
    FirstStrike,
    DoubleStrike,
    Trample,
    Deathtouch,
    Lifelink,
    Indestructible,
    Flash,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttackPrompt {
    pub actor: Player,
    pub candidates: Vec<ObjectId>,
    /// Eligible creatures that must attack under the supported restrictions.
    #[serde(default)]
    pub required: Vec<ObjectId>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Block {
    pub blocker: ObjectId,
    pub attacker: ObjectId,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockPrompt {
    pub actor: Player,
    pub legal_pairs: Vec<Block>,
    /// Any blocked member of this set must receive at least two blockers.
    pub menace_attackers: Vec<ObjectId>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamagePortion {
    pub recipient: Target,
    pub amount: u32,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamageAssignment {
    pub source: ObjectId,
    pub damage: Vec<DamagePortion>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamageSource {
    pub source: ObjectId,
    pub power: u32,
    pub recipients: Vec<Target>,
    pub trample_to: Option<Player>,
    /// These lethal thresholds apply only when assigning trample damage to a
    /// player. Ordinary multi-block damage can be divided freely (CR 510.1c).
    pub trample_thresholds: Vec<(ObjectId, u32)>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamagePrompt {
    pub actor: Player,
    pub sources: Vec<DamageSource>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AttackState {
    pub blocked: bool,
    pub blockers: BTreeSet<ObjectId>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Combat {
    pub attackers: BTreeMap<ObjectId, AttackState>,
    /// A blocker remains blocking even if every creature it blocked leaves combat.
    pub blockers: BTreeMap<ObjectId, BTreeSet<ObjectId>>,
    pub(super) attackers_were_declared: bool,
    first_strikers: BTreeSet<ObjectId>,
    had_first_step: bool,
    pending_damage: Vec<DamageAssignment>,
}
impl Combat {
    pub(super) fn public_view(&self) -> Self {
        self.clone()
    }
}
pub(super) fn has_keyword(
    defs: &Definitions,
    state: &State,
    id: ObjectId,
    keyword: Keyword,
) -> bool {
    characteristics::has_keyword(defs, state, id, keyword)
}
fn is_creature(defs: &Definitions, s: &Snapshot, id: ObjectId, actor: Player) -> bool {
    creature_stats(defs, &s.state, id).is_some()
        && s.state
            .objects
            .get(&id)
            .is_some_and(|o| o.controller == actor)
}
pub(super) fn prune(defs: &Definitions, s: &mut Snapshot) {
    let Some(mut turn) = s.turn.take() else {
        return;
    };
    turn.combat.attackers.retain(|id, attack| {
        attack
            .blockers
            .retain(|blocker| is_creature(defs, s, *blocker, s.active.opponent()));
        is_creature(defs, s, *id, s.active)
    });
    turn.combat.blockers.retain(|id, attackers| {
        attackers.retain(|attacker| is_creature(defs, s, *attacker, s.active));
        is_creature(defs, s, *id, s.active.opponent())
    });
    s.turn = Some(turn);
}
pub(super) fn attack_prompt(defs: &Definitions, s: &Snapshot) -> AttackPrompt {
    let turn = s.turn.as_ref().unwrap();
    let candidates: Vec<_> = s
        .state
        .objects
        .values()
        .filter(|o| {
            o.controller == s.active
                && o.zone == Zone::Battlefield
                && !o.tapped
                && creature_stats(defs, &s.state, o.id).is_some()
                && !has_keyword(defs, &s.state, o.id, Keyword::Defender)
                && (turn.ready.contains(&o.id) || has_keyword(defs, &s.state, o.id, Keyword::Haste))
        })
        .map(|o| o.id)
        .collect();
    let required = candidates
        .iter()
        .copied()
        .filter(|id| characteristics::must_attack(defs, &s.state, *id))
        .collect();
    AttackPrompt {
        actor: s.active,
        required,
        candidates,
    }
}
pub(super) fn declare_attackers(
    defs: &Definitions,
    s: &mut Snapshot,
    attackers: &[ObjectId],
) -> Result<(), Error> {
    let prompt = attack_prompt(defs, s);
    let candidates: BTreeSet<_> = prompt.candidates.into_iter().collect();
    let chosen: BTreeSet<_> = attackers.iter().copied().collect();
    if chosen.len() != attackers.len()
        || !chosen.is_subset(&candidates)
        || prompt.required.iter().any(|id| !chosen.contains(id))
    {
        return Err(Error::Choice);
    }
    for id in &chosen {
        if !has_keyword(defs, &s.state, *id, Keyword::Vigilance) {
            s.state.objects.get_mut(id).unwrap().tapped = true;
        }
    }
    let turn = s.turn.as_mut().unwrap();
    turn.combat.attackers_were_declared = !chosen.is_empty();
    turn.combat.attackers = chosen
        .into_iter()
        .map(|id| (id, AttackState::default()))
        .collect();
    turn.pending = None;
    s.state.priority = s.active;
    s.passes = 0;
    Ok(())
}
pub(super) fn block_prompt(defs: &Definitions, s: &Snapshot) -> BlockPrompt {
    let mut pairs = vec![];
    let mut menace = vec![];
    for attacker in s.turn.as_ref().unwrap().combat.attackers.keys() {
        if !is_creature(defs, s, *attacker, s.active) {
            continue;
        }
        if has_keyword(defs, &s.state, *attacker, Keyword::Menace) {
            menace.push(*attacker);
        }
        for blocker in s.state.objects.values() {
            if blocker.tapped || !is_creature(defs, s, blocker.id, s.active.opponent()) {
                continue;
            }
            if defs[&blocker.card]
                .static_abilities()
                .is_some_and(|abilities| abilities.contains(&StaticAbility::CantBlock))
            {
                continue;
            }
            if has_keyword(defs, &s.state, *attacker, Keyword::Shadow)
                != has_keyword(defs, &s.state, blocker.id, Keyword::Shadow)
            {
                continue;
            }
            if has_keyword(defs, &s.state, *attacker, Keyword::Flying)
                && !(has_keyword(defs, &s.state, blocker.id, Keyword::Flying)
                    || has_keyword(defs, &s.state, blocker.id, Keyword::Reach))
            {
                continue;
            }
            pairs.push(Block {
                blocker: blocker.id,
                attacker: *attacker,
            });
        }
    }
    BlockPrompt {
        actor: s.active.opponent(),
        legal_pairs: pairs,
        menace_attackers: menace,
    }
}
pub(super) fn declare_blockers(
    defs: &Definitions,
    s: &mut Snapshot,
    blocks: &[Block],
) -> Result<(), Error> {
    let prompt = block_prompt(defs, s);
    let mut used = BTreeSet::new();
    let mut counts = BTreeMap::new();
    for pair in blocks {
        if !used.insert(pair.blocker) || !prompt.legal_pairs.contains(pair) {
            return Err(Error::Choice);
        }
        *counts.entry(pair.attacker).or_insert(0usize) += 1;
    }
    if prompt
        .menace_attackers
        .iter()
        .any(|a| counts.get(a) == Some(&1))
    {
        return Err(Error::Choice);
    }
    let turn = s.turn.as_mut().unwrap();
    for pair in blocks {
        let attack = turn.combat.attackers.get_mut(&pair.attacker).unwrap();
        attack.blocked = true;
        attack.blockers.insert(pair.blocker);
        turn.combat
            .blockers
            .entry(pair.blocker)
            .or_default()
            .insert(pair.attacker);
    }
    turn.pending = None;
    s.state.priority = s.active; // CR 509.2: active player, not the blocking player.
    s.passes = 0;
    Ok(())
}
fn participants(s: &Snapshot) -> BTreeSet<ObjectId> {
    let combat = &s.turn.as_ref().unwrap().combat;
    combat
        .attackers
        .keys()
        .copied()
        .chain(combat.blockers.keys().copied())
        .collect()
}
pub(super) fn begin_damage(defs: &Definitions, s: &mut Snapshot, first: bool) {
    prune(defs, s);
    if first {
        let strikers: BTreeSet<_> = participants(s)
            .into_iter()
            .filter(|id| {
                has_keyword(defs, &s.state, *id, Keyword::FirstStrike)
                    || has_keyword(defs, &s.state, *id, Keyword::DoubleStrike)
            })
            .collect();
        let combat = &mut s.turn.as_mut().unwrap().combat;
        combat.had_first_step = !strikers.is_empty();
        combat.first_strikers = strikers;
    }
    let turn = s.turn.as_mut().unwrap();
    turn.step = if first && turn.combat.had_first_step {
        Step::FirstStrikeDamage
    } else {
        Step::CombatDamage
    };
    turn.combat.pending_damage.clear();
    turn.pending = Some(Pending::Damage(s.active));
}
fn deals_this_step(defs: &Definitions, s: &Snapshot, id: ObjectId) -> bool {
    let turn = s.turn.as_ref().unwrap();
    if turn.step == Step::FirstStrikeDamage {
        return turn.combat.first_strikers.contains(&id);
    }
    !turn.combat.had_first_step
        || !turn.combat.first_strikers.contains(&id)
        || has_keyword(defs, &s.state, id, Keyword::DoubleStrike)
}
pub(super) fn damage_prompt(defs: &Definitions, s: &Snapshot, actor: Player) -> DamagePrompt {
    let combat = &s.turn.as_ref().unwrap().combat;
    let mut sources = vec![];
    for id in participants(s) {
        if !is_creature(defs, s, id, actor) || !deals_this_step(defs, s, id) {
            continue;
        }
        let (power, _) = creature_stats(defs, &s.state, id).unwrap();
        if power <= 0 {
            continue;
        }
        let mut recipients = vec![];
        let mut trample_to = None;
        let mut thresholds = vec![];
        if let Some(attack) = combat.attackers.get(&id) {
            let trample = has_keyword(defs, &s.state, id, Keyword::Trample);
            recipients.extend(attack.blockers.iter().copied().map(Target::Object));
            if !attack.blocked || trample {
                recipients.push(Target::Player(s.active.opponent()));
            }
            if trample && attack.blocked {
                trample_to = Some(s.active.opponent());
                for blocker in &attack.blockers {
                    let (_, toughness) = creature_stats(defs, &s.state, *blocker).unwrap();
                    let remaining = i64::from(toughness)
                        - i64::from(s.damage.get(blocker).copied().unwrap_or(0));
                    let lethal = remaining.max(0) as u32;
                    thresholds.push((
                        *blocker,
                        if has_keyword(defs, &s.state, id, Keyword::Deathtouch) {
                            lethal.min(1)
                        } else {
                            lethal
                        },
                    ));
                }
            }
        } else {
            recipients.extend(combat.blockers[&id].iter().copied().map(Target::Object));
        }
        if !recipients.is_empty() {
            sources.push(DamageSource {
                source: id,
                power: power as u32,
                recipients,
                trample_to,
                trample_thresholds: thresholds,
            });
        }
    }
    DamagePrompt { actor, sources }
}
pub(super) fn assign_damage(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    assignments: &[DamageAssignment],
) -> Result<(), Error> {
    let prompt = damage_prompt(defs, s, actor);
    if assignments.len() != prompt.sources.len() {
        return Err(Error::Choice);
    }
    let mut seen = BTreeSet::new();
    let mut total_to_creatures: BTreeMap<ObjectId, u64> = BTreeMap::new();
    let mut deathtouch_assigned = BTreeSet::new();
    for assignment in assignments {
        if !seen.insert(assignment.source) {
            return Err(Error::Choice);
        }
        let source = prompt
            .sources
            .iter()
            .find(|p| p.source == assignment.source)
            .ok_or(Error::Choice)?;
        let mut recipients = vec![];
        let mut total = 0u64;
        for part in &assignment.damage {
            if !source.recipients.contains(&part.recipient) || recipients.contains(&part.recipient)
            {
                return Err(Error::Choice);
            }
            recipients.push(part.recipient);
            total += u64::from(part.amount);
            if let Target::Object(id) = part.recipient {
                *total_to_creatures.entry(id).or_default() += u64::from(part.amount);
                if part.amount > 0
                    && has_keyword(defs, &s.state, assignment.source, Keyword::Deathtouch)
                {
                    deathtouch_assigned.insert(id);
                }
            }
        }
        if total != u64::from(source.power) {
            return Err(Error::Choice);
        }
    }
    // Check the whole player's assignment; prior marked damage and damage
    // assigned by other creatures count toward trample's lethal threshold.
    for source in &prompt.sources {
        if let Some(player) = source.trample_to {
            let assignment = assignments
                .iter()
                .find(|a| a.source == source.source)
                .unwrap();
            if assignment
                .damage
                .iter()
                .any(|p| p.recipient == Target::Player(player) && p.amount > 0)
            {
                for (blocker, _) in &source.trample_thresholds {
                    let (_, toughness) = creature_stats(defs, &s.state, *blocker).unwrap();
                    let total = u64::from(s.damage.get(blocker).copied().unwrap_or(0))
                        + total_to_creatures.get(blocker).copied().unwrap_or(0);
                    if total < toughness.max(0) as u64 && !deathtouch_assigned.contains(blocker) {
                        return Err(Error::Choice);
                    }
                }
            }
        }
    }
    s.turn
        .as_mut()
        .unwrap()
        .combat
        .pending_damage
        .extend_from_slice(assignments);
    if actor == s.active {
        s.turn.as_mut().unwrap().pending = Some(Pending::Damage(s.active.opponent()));
        return Ok(());
    }
    let assignments = std::mem::take(&mut s.turn.as_mut().unwrap().combat.pending_damage);
    // All sources and keywords are read before SBAs: creatures that die to this
    // damage still deal their assigned damage and still cause lifelink life gain.
    for assignment in assignments {
        let owner = s.state.objects[&assignment.source].controller;
        let lifelink = has_keyword(defs, &s.state, assignment.source, Keyword::Lifelink);
        let deathtouch = has_keyword(defs, &s.state, assignment.source, Keyword::Deathtouch);
        for part in assignment.damage {
            deal_damage(defs, s, part.recipient, part.amount)?;
            if part.amount > 0 {
                if let Target::Object(id) = part.recipient
                    && deathtouch
                {
                    s.deathtouch_damage.insert(id);
                }
                if lifelink {
                    life::gain(defs, s, owner, part.amount)?;
                }
                if let Target::Player(player) = part.recipient {
                    combat_triggers::detect(defs, s, assignment.source, player, part.amount)?;
                }
            }
        }
    }
    s.turn.as_mut().unwrap().pending = None;
    state_based_actions(defs, s)?;
    s.state.priority = s.active;
    s.passes = 0;
    Ok(())
}
