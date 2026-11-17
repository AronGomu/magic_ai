# M03A — Validate the spell-damage target/state domain

Status: implemented; parent review required. This batch is not full M03 acceptance.
Owner: M03. Base: accepted M01/M02 main, not the unmerged U02 branch.

## Scope and acceptance

- Real planeswalker definition, public loyalty counters, signed atomic loyalty
  cost primitive; VEIL owns activation metadata/Liliana/search.
- Distinct `NonSiegeBattle` and `Siege` definitions; defense and protector state,
  last-defense trigger event/lifetime, countered-trigger fallback, exact source
  identity, exile and momentary transformed permanent-cast permission.
- Normal Bolt/Heat legality and source restrictions, both observations, ordinary
  replay, illegal-choice atomicity and current creatures/players remain intact.
- Execute authored paid target/damage comparisons in Rust/XMage/Forge and the
  bounded real Kaladesh/Stifle original translation in Rust/XMage. Preserve
  genuine Belenon native original results without falsely awarding Rust credit.
- Pass focused/default host/replay regressions, fmt, Clippy and preservation checks;
  retain all failed attempts. See current `docs/M03.md` and validation inventory.

## Explicit limits and review gate

The core Siege cast prompt is separate from ordinary `ResolutionPrompt`; P03 host
routing is M03B. Permanent back faces are supported; other faces and real-card
characteristic/companion closure are M03D. Combat destinations are M03C. No card
catalogue entry is promoted, and the external test definitions represent only
exercised source slices, never whole-card implementation claims.

Parent must review the runtime, evidence projections, source pins and these
boundaries before accepting this batch. Passing this batch cannot accept M03.

## Blocks

- [M03](m03-support-planeswalker-and-battle-damage-targets.md)
