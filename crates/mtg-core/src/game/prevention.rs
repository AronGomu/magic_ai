//! Plan damage replacements before committing any part of a simultaneous event.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamagePrevention {
    pub target: Target,
    pub from_colors: Option<BTreeSet<Color>>,
}

/// A resolving spell or ability can install either effect through cleanup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DamageReplacementKind {
    Shield {
        remaining: u32,
        from_colors: Option<BTreeSet<Color>>,
    },
    Redirect {
        to: Target,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamageReplacement {
    pub target: Target,
    pub source: ObjectId,
    pub source_card: String,
    pub kind: DamageReplacementKind,
}

impl DamageReplacement {
    pub(super) fn references(&self, target: Target) -> bool {
        self.target == target
            || matches!(self.kind, DamageReplacementKind::Redirect { to } if to == target)
    }
}

pub(super) fn prepare(
    defs: &Definitions,
    s: &Snapshot,
    spell: &Spell,
    target: Target,
    kind: DamageReplacementKind,
) -> Option<DamageReplacement> {
    if !legal_target(defs, &s.state, target) {
        return None;
    }
    match kind {
        DamageReplacementKind::Shield { remaining: 0, .. } => return None,
        DamageReplacementKind::Redirect { to }
            if to == target || !legal_target(defs, &s.state, to) =>
        {
            return None;
        }
        _ => {}
    }
    let source = spell.kind.source().unwrap_or(spell.object);
    let source_card = match &spell.kind {
        SpellKind::Ability { source_card, .. }
        | SpellKind::TargetedAbility { source_card, .. }
        | SpellKind::TriggeredAbility { source_card, .. }
        | SpellKind::TargetedTrigger { source_card, .. } => source_card,
        _ => &s.state.objects[&spell.object].card,
    };
    Some(DamageReplacement {
        target,
        source,
        source_card: source_card.clone(),
        kind,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Source {
    object: ObjectId,
    pub(super) qualities: targeting::SourceQualities,
    controller: Player,
    lifelink: bool,
    deathtouch: bool,
    unpreventable: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    counters: BTreeMap<crate::CounterKind, u16>,
}
impl Source {
    pub(super) fn object(defs: &Definitions, s: &Snapshot, id: ObjectId) -> Self {
        let object = &s.state.objects[&id];
        Self {
            object: id,
            qualities: targeting::SourceQualities::object(defs, &s.state, id),
            controller: object.controller,
            counters: object.counters.clone(),
            lifelink: combat::has_keyword(defs, &s.state, id, Keyword::Lifelink),
            deathtouch: combat::has_keyword(defs, &s.state, id, Keyword::Deathtouch),
            unpreventable: object.zone == Zone::Battlefield
                && continuous::printed_abilities(defs, &s.state, id)
                && defs[&object.card]
                    .static_abilities()
                    .is_some_and(|abilities| {
                        abilities.contains(&StaticAbility::ThisDamageCantBePrevented)
                    }),
        }
    }
    pub(super) fn counter_count(&self, kind: crate::CounterKind) -> u16 {
        self.counters.get(&kind).copied().unwrap_or(0)
    }

    pub(super) fn spell(defs: &Definitions, s: &Snapshot, spell: &Spell) -> Self {
        let id = spell.kind.source().unwrap_or(spell.object);
        if s.state.objects.contains_key(&id) {
            return Self::object(defs, s, id);
        }
        if let Some(source) = s.departed_damage_sources.get(&id) {
            return source.clone();
        }
        // Printed characteristics for sources outside the battlefield LKI path.
        let card = match &spell.kind {
            SpellKind::Ability { source_card, .. }
            | SpellKind::TargetedAbility { source_card, .. }
            | SpellKind::TriggeredAbility { source_card, .. }
            | SpellKind::TargetedTrigger { source_card, .. }
            | SpellKind::PendingTargetedTrigger { source_card, .. } => Some(source_card),
            _ => None,
        };
        Self {
            object: id,
            qualities: card.map_or_else(Default::default, |card| {
                targeting::SourceQualities::card(defs, card)
            }),
            controller: spell.controller,
            counters: BTreeMap::new(),
            lifelink: false,
            deathtouch: false,
            unpreventable: false,
        }
    }
}

pub(super) fn retain_departed_sources(s: &mut Snapshot) {
    if s.departed_damage_sources.is_empty() {
        return;
    }
    let referenced: BTreeSet<_> = s
        .stack
        .iter()
        .chain(&s.waiting_triggers)
        .chain(&s.ordered_triggers)
        .chain(&s.next_trigger_batch)
        .chain(s.resolving.iter().map(|r| &r.spell))
        .filter_map(|spell| spell.kind.source())
        .chain(s.delayed_triggers.iter().map(|trigger| trigger.source))
        .chain(s.attack_debuffs.iter().map(|trigger| trigger.source))
        .collect();
    s.departed_damage_sources
        .retain(|id, _| referenced.contains(id));
}

pub(super) fn apply_result(
    defs: &Definitions,
    s: &mut Snapshot,
    source: &Source,
    damage: DamageEvent,
) -> Result<(), Error> {
    if damage.amount == 0 {
        return Ok(());
    }
    apply_damage(defs, s, damage.target, damage.amount)?;
    if source.deathtouch
        && let Target::Object(id) = damage.target
        && creature_stats(defs, &s.state, id).is_some()
    {
        s.deathtouch_damage.insert(id);
    }
    if source.lifelink {
        life::gain(defs, s, source.controller, damage.amount)?;
    }
    Ok(())
}
pub(super) struct Damage<'a> {
    pub source: &'a Source,
    pub target: Target,
    pub amount: u32,
}

#[derive(Clone, Copy)]
enum Adjustment {
    PreventAll,
    Prevent(u16),
    Double,
    Shield(usize),
    Redirect(Target),
}

struct Candidate {
    option: ReplacementOption,
    adjustment: Adjustment,
}

struct Packet<'a> {
    source: &'a Source,
    damage: DamageEvent,
    used: BTreeSet<ReplacementId>,
    unpreventable: bool,
}

impl Packet<'_> {
    fn actor(&self, s: &Snapshot) -> Player {
        match self.damage.target {
            Target::Player(player) => player,
            Target::Object(id) => s.state.objects[&id].controller,
        }
    }

    fn candidates(
        &self,
        defs: &Definitions,
        s: &Snapshot,
        temporary: &[DamageReplacement],
    ) -> Vec<Candidate> {
        let mut candidates = Vec::new();
        let mut add = |id, card: &str, description, adjustment| {
            if !self.used.contains(&id) {
                candidates.push(Candidate {
                    option: zones::option(id, card, description),
                    adjustment,
                });
            }
        };
        for (object, id, rule) in zones::static_replacements(defs, s) {
            match rule {
                StaticAbility::DoubleDamage => {
                    add(id, &object.card, "Double damage".into(), Adjustment::Double);
                }
                StaticAbility::PreventDamageFromColor(color)
                    if !self.unpreventable
                        && self.damage.target == Target::Object(object.id)
                        && self.source.qualities.colors.contains(&color) =>
                {
                    add(
                        id,
                        &object.card,
                        "Prevent all damage".into(),
                        Adjustment::PreventAll,
                    );
                }
                StaticAbility::PreventDamageToThis { amount }
                    if !self.unpreventable
                        && amount > 0
                        && self.damage.target == Target::Object(object.id) =>
                {
                    add(
                        id,
                        &object.card,
                        format!("Prevent {amount} damage"),
                        Adjustment::Prevent(amount),
                    );
                }
                _ => {}
            }
        }
        if !self.unpreventable
            && let Target::Object(target) = self.damage.target
        {
            for (ability, effect) in s.damage_prevention.iter().enumerate() {
                if effect.target == self.damage.target && self.matches(&effect.from_colors) {
                    add(
                        ReplacementId {
                            source: target,
                            ability,
                            temporary: true,
                        },
                        &s.state.objects[&target].card,
                        "Prevent all damage this turn".into(),
                        Adjustment::PreventAll,
                    );
                }
            }
        }
        for (index, effect) in temporary.iter().enumerate() {
            if effect.target != self.damage.target {
                continue;
            }
            let (description, adjustment) = match &effect.kind {
                DamageReplacementKind::Shield {
                    remaining,
                    from_colors,
                } if !self.unpreventable && *remaining > 0 && self.matches(from_colors) => (
                    format!("Prevent up to {remaining} damage"),
                    Adjustment::Shield(index),
                ),
                DamageReplacementKind::Redirect { to } if legal_target(defs, &s.state, *to) => {
                    let label = match to {
                        Target::Player(player) => format!("Player {player:?}"),
                        Target::Object(id) => format!("{} (#{})", s.state.objects[id].card, id.0),
                    };
                    (
                        format!("Redirect damage to {label}"),
                        Adjustment::Redirect(*to),
                    )
                }
                _ => continue,
            };
            add(
                ReplacementId {
                    source: effect.source,
                    ability: s.damage_prevention.len() + index,
                    temporary: true,
                },
                &effect.source_card,
                description,
                adjustment,
            );
        }
        if !self.unpreventable {
            let (source, label) = match self.damage.target {
                Target::Object(id) => (id, s.state.objects[&id].card.as_str()),
                Target::Player(_) => (self.source.object, "Player"),
            };
            for (ability, ()) in
                targeting::protections(defs, s, self.damage.target, &self.source.qualities)
                    .enumerate()
            {
                add(
                    ReplacementId {
                        source,
                        ability: s.damage_prevention.len() + temporary.len() + ability,
                        temporary: true,
                    },
                    label,
                    "Prevent damage from a source matching protection".into(),
                    Adjustment::PreventAll,
                );
            }
        }
        candidates.sort_by_key(|c| c.option.id);
        candidates
    }

    fn matches(&self, colors: &Option<BTreeSet<Color>>) -> bool {
        colors
            .as_ref()
            .is_none_or(|colors| !colors.is_disjoint(&self.source.qualities.colors))
    }
}

pub(super) fn plan(
    defs: &Definitions,
    s: &mut Snapshot,
    events: &[Damage<'_>],
) -> Result<Vec<DamageEvent>, Error> {
    let bypass = zones::static_replacements(defs, s)
        .any(|(_, _, rule)| rule == StaticAbility::DamageCantBePrevented);
    let mut packets = Vec::with_capacity(events.len());
    for event in events {
        if event.amount > 0 && !legal_target(defs, &s.state, event.target) {
            return Err(Error::Target);
        }
        packets.push(Packet {
            source: event.source,
            damage: DamageEvent {
                source: event.source.object,
                target: event.target,
                amount: event.amount,
            },
            used: BTreeSet::new(),
            unpreventable: bypass || event.source.unpreventable,
        });
    }

    // Spending is staged with the packets. A suspended plan publishes no damage
    // and spends no shield, and the journal replays the whole plan on resume.
    let mut temporary = s.damage_replacements.clone();
    while let Some((actor, choices)) = next_choices(defs, s, &packets, &temporary) {
        let (index, chosen) = choose(s, actor, &packets, choices)?;
        let id = chosen.option.id;
        if let Adjustment::Shield(shield) = chosen.adjustment {
            spend_shield(
                s,
                actor,
                &mut packets,
                &mut temporary[shield],
                chosen.option,
            )?;
            continue;
        }
        let packet = &mut packets[index];
        packet.used.insert(id);
        let damage = &mut packet.damage;
        match chosen.adjustment {
            Adjustment::PreventAll => damage.amount = 0,
            Adjustment::Prevent(n) => damage.amount = damage.amount.saturating_sub(n.into()),
            Adjustment::Double => {
                damage.amount = damage.amount.checked_mul(2).ok_or(Error::Capacity)?
            }
            Adjustment::Redirect(to) => damage.target = to,
            Adjustment::Shield(_) => unreachable!(),
        }
    }
    temporary.retain(|effect| {
        !matches!(
            effect.kind,
            DamageReplacementKind::Shield { remaining: 0, .. }
        )
    });
    s.damage_replacements = temporary;
    Ok(packets.into_iter().map(|p| p.damage).collect())
}

fn next_choices(
    defs: &Definitions,
    s: &Snapshot,
    packets: &[Packet<'_>],
    temporary: &[DamageReplacement],
) -> Option<(Player, Vec<(usize, Candidate)>)> {
    for actor in [s.active, s.active.opponent()] {
        let choices = packets
            .iter()
            .enumerate()
            .filter(|(_, packet)| packet.damage.amount > 0 && packet.actor(s) == actor)
            .filter_map(|(index, packet)| {
                let candidates = packet.candidates(defs, s, temporary);
                (!candidates.is_empty()).then_some((index, candidates))
            });
        let mut choices = choices;
        let Some(first) = choices.next() else {
            continue;
        };
        // A shield is one replacement across all eligible packets. When one
        // competes with other effects, the actor can order those effects on
        // any of their packets before applying the shield.
        let mut groups = vec![first];
        if temporary.iter().any(|effect| {
            matches!(
                effect.kind,
                DamageReplacementKind::Shield { remaining: 1.., .. }
            )
        }) {
            groups.extend(choices);
            if !groups.iter().any(|(_, candidates)| {
                candidates
                    .iter()
                    .any(|c| matches!(c.adjustment, Adjustment::Shield(_)))
            }) {
                groups.truncate(1);
            }
        }
        let mut shields = BTreeSet::new();
        let options = groups
            .into_iter()
            .flat_map(|(index, candidates)| {
                candidates
                    .into_iter()
                    .map(move |candidate| (index, candidate))
            })
            .filter(|(_, candidate)| match candidate.adjustment {
                Adjustment::Shield(index) => shields.insert(index),
                _ => true,
            })
            .collect();
        return Some((actor, options));
    }
    None
}

fn choose(
    s: &mut Snapshot,
    actor: Player,
    packets: &[Packet<'_>],
    choices: Vec<(usize, Candidate)>,
) -> Result<(usize, Candidate), Error> {
    let first = choices[0].0;
    let grouped = choices.iter().any(|(index, _)| *index != first);
    let event = if grouped {
        ReplacementEvent::DamageBatch {
            damage_batch: choices
                .iter()
                .map(|(index, _)| *index)
                .collect::<BTreeSet<_>>()
                .into_iter()
                .map(|index| packets[index].damage)
                .collect(),
        }
    } else {
        ReplacementEvent::Damage {
            damage: packets[first].damage,
        }
    };
    let mut options = Vec::with_capacity(choices.len());
    for (ordinal, (index, candidate)) in choices.iter().enumerate() {
        let mut option = candidate.option.clone();
        if grouped {
            // The same static effect can be offered for several packets.
            // Prompt-local IDs distinguish those applications; the candidate
            // retains the underlying effect ID for once-per-event tracking.
            option.id.ability = ordinal;
            if !matches!(candidate.adjustment, Adjustment::Shield(_)) {
                option.damage = Some(packets[*index].damage);
            }
        }
        options.push(option);
    }
    let chosen = zones::choose(s, actor, event, options)?.unwrap();
    Ok(if grouped {
        choices.into_iter().nth(chosen.ability).unwrap()
    } else {
        choices
            .into_iter()
            .find(|(_, candidate)| candidate.option.id == chosen)
            .unwrap()
    })
}

fn spend_shield(
    s: &mut Snapshot,
    actor: Player,
    packets: &mut [Packet<'_>],
    shield: &mut DamageReplacement,
    option: ReplacementOption,
) -> Result<(), Error> {
    let DamageReplacementKind::Shield {
        remaining,
        from_colors,
    } = &mut shield.kind
    else {
        unreachable!()
    };
    let eligible: Vec<_> = packets
        .iter_mut()
        .filter(|packet| {
            packet.damage.amount > 0
                && !packet.unpreventable
                && packet.damage.target == shield.target
                && !packet.used.contains(&option.id)
                && packet.matches(from_colors)
        })
        .collect();
    let total: u64 = eligible
        .iter()
        .map(|packet| u64::from(packet.damage.amount))
        .sum();
    let amounts = if eligible.len() > 1 && total > u64::from(*remaining) {
        let allocation = DamageShieldAllocation {
            amount: *remaining,
            packets: eligible.iter().map(|packet| packet.damage).collect(),
        };
        Some(zones::allocate_damage_shield(
            s,
            actor,
            allocation,
            option.clone(),
        )?)
    } else {
        None
    };
    for (index, packet) in eligible.into_iter().enumerate() {
        let prevented = amounts
            .as_ref()
            .map_or(packet.damage.amount.min(*remaining), |amounts| {
                amounts[index]
            });
        packet.used.insert(option.id);
        packet.damage.amount -= prevented;
        *remaining -= prevented;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finite_shield_covers_only_preventable_packets_in_a_simultaneous_batch() {
        let defs =
            Definitions::from([("signal".into(), Definition::BasicLand { mana: Mana::Red })]);
        let actor = Player::One;
        let mut game = Game::with_turns(
            &defs,
            &Setup {
                active: actor,
                life: [20; 2],
                objects: (0..3)
                    .map(|_| SetupObject {
                        card: "signal".into(),
                        owner: actor,
                        zone: Zone::Battlefield,
                    })
                    .collect(),
            },
        )
        .unwrap();
        let target = Target::Player(actor);
        let mut sources = [1, 2, 3].map(|id| Source::object(&defs, &game.snapshot, ObjectId(id)));
        sources[0].unpreventable = true;
        let events = sources.each_ref().map(|source| Damage {
            source,
            target,
            amount: 2,
        });
        game.snapshot.damage_replacements.push(DamageReplacement {
            target,
            source: ObjectId(1),
            source_card: "signal".into(),
            kind: DamageReplacementKind::Shield {
                remaining: 3,
                from_colors: None,
            },
        });
        let Err(Error::ReplacementRequired(prompt)) = plan(&defs, &mut game.snapshot, &events)
        else {
            panic!("the shield must ask how to split among the two preventable packets");
        };
        let ReplacementEvent::DamageShield { damage_shield } = &prompt.event else {
            panic!("expected a shield allocation");
        };
        assert_eq!(damage_shield.amount, 3);
        assert_eq!(
            damage_shield
                .packets
                .iter()
                .map(|packet| packet.source)
                .collect::<Vec<_>>(),
            [ObjectId(2), ObjectId(3)]
        );
        game.snapshot
            .zone_decisions
            .push_back(zones::Decision::DamageShield {
                prompt: *prompt,
                amounts: vec![2, 1],
            });
        let results = deal_damage_batch(&defs, &mut game.snapshot, &events).unwrap();
        assert_eq!(
            results
                .into_iter()
                .map(|result| result.amount)
                .collect::<Vec<_>>(),
            [2, 0, 1]
        );
        assert!(game.snapshot.damage_replacements.is_empty());
        assert_eq!(game.snapshot.state.life, [17, 20]);
    }

    #[test]
    fn a_redirection_cycle_applies_each_effect_only_once() {
        let defs =
            Definitions::from([("signal".into(), Definition::BasicLand { mana: Mana::Red })]);
        let mut game = Game::with_turns(
            &defs,
            &Setup {
                active: Player::One,
                life: [20; 2],
                objects: vec![SetupObject {
                    card: "signal".into(),
                    owner: Player::One,
                    zone: Zone::Battlefield,
                }],
            },
        )
        .unwrap();
        let source = Source::object(&defs, &game.snapshot, ObjectId(1));
        let one = Target::Player(Player::One);
        let two = Target::Player(Player::Two);
        game.snapshot.damage_replacements = [(one, two), (two, one)]
            .map(|(target, to)| DamageReplacement {
                target,
                source: ObjectId(1),
                source_card: "signal".into(),
                kind: DamageReplacementKind::Redirect { to },
            })
            .to_vec();
        let result = deal_damage_batch(
            &defs,
            &mut game.snapshot,
            &[Damage {
                source: &source,
                target: one,
                amount: 3,
            }],
        )
        .unwrap();
        assert_eq!(
            result,
            vec![DamageEvent {
                source: ObjectId(1),
                target: one,
                amount: 3
            }]
        );
        assert_eq!(game.snapshot.state.life, [17, 20]);
    }
}
