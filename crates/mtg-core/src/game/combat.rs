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
    Hexproof,
    Flash,
}
impl Keyword {
    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::Shadow => "Shadow",
            Self::Defender => "Defender",
            Self::Flying => "Flying",
            Self::Reach => "Reach",
            Self::Haste => "Haste",
            Self::Vigilance => "Vigilance",
            Self::Menace => "Menace",
            Self::FirstStrike => "FirstStrike",
            Self::DoubleStrike => "DoubleStrike",
            Self::Trample => "Trample",
            Self::Deathtouch => "Deathtouch",
            Self::Lifelink => "Lifelink",
            Self::Indestructible => "Indestructible",
            Self::Hexproof => "Hexproof",
            Self::Flash => "Flash",
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attack {
    pub attacker: ObjectId,
    pub destination: Target,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttackPrompt {
    pub actor: Player,
    pub candidates: Vec<ObjectId>,
    /// Shared by human and bot declarations; combat is not spell targeting.
    pub destinations: Vec<Target>,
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
    pub trample_to: Option<Target>,
    /// These lethal thresholds apply only when assigning trample damage to a
    /// destination. Ordinary multi-block damage can be divided freely (CR 510.1c).
    pub trample_thresholds: Vec<(ObjectId, u32)>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamagePrompt {
    pub actor: Player,
    pub sources: Vec<DamageSource>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AttackState {
    /// None after the defending permanent leaves combat (CR 506.4c).
    pub destination: Option<Target>,
    pub defending_player: Option<Player>,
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
    !damageable::is_type(defs, &s.state, id, CardType::Battle)
        && creature_stats(defs, &s.state, id).is_some()
        && s.state
            .objects
            .get(&id)
            .is_some_and(|o| o.controller == actor)
}
/// Forget a defending permanent without removing its attackers or blockers.
pub(super) fn remove_destination(s: &mut Snapshot, id: ObjectId) {
    if let Some(turn) = s.turn.as_mut() {
        for attack in turn.combat.attackers.values_mut() {
            if attack.destination == Some(Target::Object(id)) {
                attack.destination = None;
            }
        }
    }
}
pub(super) fn remove_creature(s: &mut Snapshot, id: ObjectId) {
    if let Some(turn) = s.turn.as_mut() {
        let combat = &mut turn.combat;
        combat.attackers.remove(&id);
        combat.blockers.remove(&id);
        combat.first_strikers.remove(&id);
        for attack in combat.attackers.values_mut() {
            // The attack remains blocked if its last blocker is removed.
            attack.blockers.remove(&id);
        }
        for attackers in combat.blockers.values_mut() {
            attackers.remove(&id);
        }
    }
}
pub(super) fn is_attacked(s: &Snapshot, id: ObjectId) -> bool {
    s.turn.as_ref().is_some_and(|turn| {
        turn.combat
            .attackers
            .values()
            .any(|a| a.destination == Some(Target::Object(id)))
    })
}
fn defender(defs: &Definitions, s: &Snapshot, destination: Target) -> Option<Player> {
    match destination {
        Target::Player(p) => Some(p),
        Target::Object(id) if damageable::is_type(defs, &s.state, id, CardType::Battle) => {
            s.battle_protectors.get(&id).copied()
        }
        Target::Object(id) if damageable::is_type(defs, &s.state, id, CardType::Planeswalker) => {
            Some(s.state.objects[&id].controller)
        }
        _ => None,
    }
}
/// CR 506.3 and 508.4. Neither a missed destination nor a changed entrant
/// makes a new combat declaration.
pub(super) fn put_attacking(
    defs: &Definitions,
    s: &mut Snapshot,
    id: ObjectId,
    destination: Target,
) {
    let defending_player = s.active.opponent();
    if defender(defs, s, destination) == Some(defending_player)
        && is_creature(defs, s, id, s.active)
    {
        s.turn.as_mut().unwrap().combat.attackers.insert(
            id,
            AttackState {
                destination: Some(destination),
                defending_player: Some(defending_player),
                ..Default::default()
            },
        );
    }
}
pub(super) fn prune(defs: &Definitions, s: &mut Snapshot) {
    let Some(mut turn) = s.turn.take() else {
        return;
    };
    turn.combat.attackers.retain(|id, attack| {
        if attack
            .destination
            .is_some_and(|d| defender(defs, s, d) != attack.defending_player)
        {
            attack.destination = None;
        }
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
                && is_creature(defs, s, o.id, s.active)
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
        destinations: std::iter::once(Target::Player(s.active.opponent()))
            .chain(
                s.state
                    .objects
                    .keys()
                    .copied()
                    .map(Target::Object)
                    .filter(|d| defender(defs, s, *d) == Some(s.active.opponent())),
            )
            .collect(),
    }
}
pub(super) fn declare_attackers(
    defs: &Definitions,
    s: &mut Snapshot,
    attackers: &[ObjectId],
) -> Result<(), Error> {
    let attacks: Vec<_> = attackers
        .iter()
        .map(|id| Attack {
            attacker: *id,
            destination: Target::Player(s.active.opponent()),
        })
        .collect();
    declare_attacks(defs, s, &attacks)
}
pub(super) fn declare_attacks(
    defs: &Definitions,
    s: &mut Snapshot,
    attacks: &[Attack],
) -> Result<(), Error> {
    let prompt = attack_prompt(defs, s);
    let candidates: BTreeSet<_> = prompt.candidates.into_iter().collect();
    let chosen: BTreeSet<_> = attacks.iter().map(|a| a.attacker).collect();
    if chosen.len() != attacks.len()
        || attacks
            .iter()
            .any(|a| !prompt.destinations.contains(&a.destination))
        || !chosen.is_subset(&candidates)
        || prompt.required.iter().any(|id| !chosen.contains(id))
    {
        return Err(Error::Choice);
    }
    for id in &chosen {
        if !has_keyword(defs, &s.state, *id, Keyword::Vigilance) {
            s.state.set_tapped(*id, true);
        }
    }
    let declared = attacks
        .iter()
        .map(|a| {
            (
                a.attacker,
                AttackState {
                    destination: Some(a.destination),
                    defending_player: defender(defs, s, a.destination),
                    ..Default::default()
                },
            )
        })
        .collect();
    let turn = s.turn.as_mut().unwrap();
    turn.combat.attackers_were_declared = !chosen.is_empty();
    if let Some(attacked) = &mut turn.attacked_this_turn {
        *attacked |= !chosen.is_empty();
    }
    turn.combat.attackers = declared;
    turn.pending = None;
    s.state.priority = s.active;
    s.passes = 0;
    for attack in attacks {
        combat_triggers::declared_attack(defs, s, attack.attacker, attack.destination)?;
    }
    Ok(())
}
pub(super) fn block_prompt(defs: &Definitions, s: &Snapshot) -> BlockPrompt {
    struct BlockerInfo {
        id: ObjectId,
        controller: Player,
        blocks_only_flying: bool,
        shadow: bool,
        flying_or_reach: bool,
        qualities: Option<targeting::SourceQualities>,
    }

    let attackers = &s.turn.as_ref().unwrap().combat.attackers;
    let mut pairs = vec![];
    let mut menace = vec![];
    let mut valid_attackers = Vec::with_capacity(attackers.len());
    let mut defending_players = [false; 2];
    let mut any_protection = false;
    for (&attacker, attack) in attackers {
        if !is_creature(defs, s, attacker, s.active) {
            continue;
        }
        if has_keyword(defs, &s.state, attacker, Keyword::Menace) {
            menace.push(attacker);
        }
        let Some(defending_player) = attack.defending_player else {
            continue;
        };
        defending_players[defending_player.index()] = true;
        let flies = has_keyword(defs, &s.state, attacker, Keyword::Flying);
        let shadow = has_keyword(defs, &s.state, attacker, Keyword::Shadow);
        let has_prot = targeting::has_any_protection(defs, s, Target::Object(attacker));
        any_protection |= has_prot;
        valid_attackers.push((attacker, defending_player, flies, shadow, has_prot));
    }

    if valid_attackers.is_empty() {
        return BlockPrompt {
            actor: s.active.opponent(),
            legal_pairs: pairs,
            menace_attackers: menace,
        };
    }

    // Collect eligible untapped defending creatures once in deterministic ObjectId order.
    let mut blockers = Vec::new();
    for blocker in s.state.objects.values() {
        if blocker.tapped
            || blocker.zone != Zone::Battlefield
            || !defending_players[blocker.controller.index()]
            || !is_creature(defs, s, blocker.id, blocker.controller)
        {
            continue;
        }
        let mut cant_block = false;
        let mut blocks_only_flying = false;
        if let Some(abilities) = defs[&blocker.card].static_abilities() {
            let has_cant = abilities.contains(&StaticAbility::CantBlock);
            let has_only_flying = abilities.contains(&StaticAbility::BlocksOnlyFlying);
            if (has_cant || has_only_flying) && continuous::printed_abilities(defs, &s.state, blocker.id) {
                cant_block = has_cant;
                blocks_only_flying = has_only_flying;
            }
        }
        if cant_block {
            continue;
        }
        let shadow = has_keyword(defs, &s.state, blocker.id, Keyword::Shadow);
        let flying_or_reach = has_keyword(defs, &s.state, blocker.id, Keyword::Flying)
            || has_keyword(defs, &s.state, blocker.id, Keyword::Reach);
        let qualities = any_protection
            .then(|| targeting::SourceQualities::object(defs, &s.state, blocker.id));
        blockers.push(BlockerInfo {
            id: blocker.id,
            controller: blocker.controller,
            blocks_only_flying,
            shadow,
            flying_or_reach,
            qualities,
        });
    }

    for (attacker, defending_player, attacker_flies, attacker_shadow, has_prot) in valid_attackers {
        for blocker in &blockers {
            if blocker.controller != defending_player {
                continue;
            }
            if has_prot
                && targeting::protections(
                    defs,
                    s,
                    Target::Object(attacker),
                    blocker.qualities.as_ref().unwrap(),
                )
                .next()
                .is_some()
            {
                continue;
            }
            if blocker.blocks_only_flying && !attacker_flies {
                continue;
            }
            if attacker_shadow != blocker.shadow {
                continue;
            }
            if attacker_flies && !blocker.flying_or_reach {
                continue;
            }
            pairs.push(Block {
                blocker: blocker.id,
                attacker,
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
    let legal: std::collections::HashSet<(u64, u64)> = prompt
        .legal_pairs
        .iter()
        .map(|pair| (pair.blocker.0, pair.attacker.0))
        .collect();
    let mut used = BTreeSet::new();
    let mut counts = BTreeMap::new();
    for pair in blocks {
        if !used.insert(pair.blocker) || !legal.contains(&(pair.blocker.0, pair.attacker.0)) {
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
            if (!attack.blocked || trample)
                && let Some(destination) = attack.destination
            {
                recipients.push(destination);
            }
            if trample && attack.blocked {
                trample_to = attack.destination;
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
        if let Some(destination) = source.trample_to {
            let assignment = assignments
                .iter()
                .find(|a| a.source == source.source)
                .unwrap();
            if assignment
                .damage
                .iter()
                .any(|p| p.recipient == destination && p.amount > 0)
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
    let sources: BTreeMap<_, _> = assignments
        .iter()
        .map(|assignment| {
            (
                assignment.source,
                prevention::Source::object(defs, s, assignment.source),
            )
        })
        .collect();
    let events: Vec<_> = assignments
        .iter()
        .flat_map(|assignment| {
            let source = &sources[&assignment.source];
            assignment.damage.iter().map(|part| prevention::Damage {
                source,
                target: part.recipient,
                amount: part.amount,
            })
        })
        .collect();
    let results = prevention::plan(defs, s, &events)?;
    for packets in results.chunk_by(|left, right| left.source == right.source) {
        // Redirection can bring a source's divided portions back together. Its
        // combat damage to that recipient is one occurrence with the total dealt.
        let mut dealt = Vec::<DamageEvent>::new();
        for packet in packets.iter().filter(|packet| packet.amount > 0) {
            if let Some(previous) = dealt.iter_mut().find(|d| d.target == packet.target) {
                previous.amount = previous
                    .amount
                    .checked_add(packet.amount)
                    .ok_or(Error::Capacity)?;
            } else {
                dealt.push(*packet);
            }
        }
        let source = packets[0].source;
        for damage in dealt {
            prevention::apply_result(defs, s, &sources[&source], damage)?;
            if let Target::Player(player) = damage.target {
                combat_triggers::detect(defs, s, source, player, damage.amount)?;
            }
        }
    }
    s.turn.as_mut().unwrap().pending = None;
    state_based_actions(defs, s)?;
    s.state.priority = s.active;
    s.passes = 0;
    Ok(())
}

#[cfg(test)]
mod tests;
