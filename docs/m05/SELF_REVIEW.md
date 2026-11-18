# Local review

Self-review only, as requested: no subagents, remote PR, worktree creation or
merge. Parent review remains pending.

- Inspected every `deal_damage` call, including divided damage and mana abilities.
  Source context is acquired before mana-source sacrifice and before normal
  stack object cleanup. Targeted triggers use the original source-bearing spell,
  before dispatch normalizes their targeting representation.
- Checked current-color and printed-ability queries against M06; ordinary tests
  exercise current stack colors and removing the prevention source ability.
- Checked that returned actual damage drives lifelink/deathtouch/combat triggers.
  Combat still resolves every portion before SBA pruning. No regeneration claim.
- Checked persisted/public prevention, cleanup expiry, schema rejection and new
  source module hash binding. No human input/decision alternative is invented
  for commuting all-or-nothing prevention.
- Verified no modification to Flow State look/put, draw notification, fetch
  search/shuffle/tapped entry, sacrifice, life-payment or graveyard journaling.
- Noted remaining data shape: `DamagePrevention.from_colors` is persisted for
  scoped prevention, but this batch's resolving source-protection producer sets
  it to None. Color-scoped gameplay is produced by printed static prevention.
- Existing LKI limitation is explicit: departed ability sources use printed
  colors. This batch is not generic damage redirection/replacement implementation.
- Report/ticket deliberately retain all incomplete acceptance items. Bounded
  companion comparisons must not be relabeled exact originals or qualification.
