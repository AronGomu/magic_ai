# Ghost Vacuum validation

Ghost Vacuum supplies the final registry definition for one frozen Izzet
Delver variant with a single sideboard copy. The registry covers 109 of 745
selected identities, up from 108 at `ed53d209`. Complete main-deck and
sideboard definitions rise from 119 to 120 of 1,595 frozen variants.
Ghost Vacuum appears in 24 frozen sideboards, nine with one copy and 15
with two copies. [Frozen card ticket](../../../../tickets/parallel-implementation/selected/card-4ef583ab-e0a0-4e4b-bd65-af766038b1fd.md) ·
[Identity and roster audit](identity-a01.json)

## Printed abilities

The single colorless artifact face has mana cost `{1}`, mana value 1,
and ordinary artifact casting timing. It has two activated abilities,
with no separate keyword, mode, additional casting cost, token definition,
or deck-limit exception. [Frozen Oracle and rule hashes](identity-a01.json)

- **Exile a card.** The tap-only activation targets one card in either
  graveyard at priority. It revalidates the selected graveyard identity
  at resolution. The resulting exile identity records the battlefield
  source and the pair of abilities that exiled it. A stacked ability
  can resolve after its source departs. Recasting the physical artifact
  gives it a fresh link. Copying a stacked ability preserves its link.
- **Return linked creatures.** Only the controller can pay
  `{6}`, tap and sacrifice the source, during their main phase with an
  empty stack and priority. The ability has no targets and can be
  activated with an empty linked group. At resolution, it moves all
  still-linked creature cards simultaneously from exile under the
  ability controller's control. Ownership stays with the original owner.
  The sacrifice uses ordinary cost replacements, and Stifle can
  counter the ability after payment.
- **Entry and layers.** The cards use ordinary entry and replacement
  processing. Each entrant has one flying counter and is a 1/1 with the
  additional Spirit subtype as it enters. It keeps its other types,
  abilities, and characteristics. Flying is a layer 6 grant from the
  counter, Spirit is applied in layer 4, and base power and toughness
  are set in layer 7b. Layer 7c applies Devour counters afterward.
  The continuous changes and counters belong to the new permanent
  identities and are excluded from copiable values.

The pinned rules include CR 113.7a, 115.1c, 117.1b, 118.3, 122.1b,
122.2, 205.1b, 205.3d, 307.5, 400.7, 400.8, 602.2b, 602.5a, 602.5d,
603.6a–b, 607.2a, 607.5, 608.2b, 611.2c, 611.2e, 613.1d, 613.1f,
613.4b–c, 613.7b–c, 614.12, 701.21a, 702.9b, and 707.2.
[Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Both-seat decisions and references

| Paired window | Checked outcome |
| --- | --- |
| Mixed batch from exile | Exiles from both graveyards and in an opponent's main phase. Returns Delver of Secrets and Ornithopter in a single batch through Grafdigger's Cage. Ponder stays in exile. |
| Target exiled in response | Tormod's Crypt removes the chosen identity. The paid return ability resolves with no linked creatures. |
| Source destroyed in response | Disenchant removes Ghost Vacuum. Its independent ability still exiles Ornithopter. |
| Source recast | Boomerang Basics returns Ghost Vacuum to hand. Its new battlefield identity can exile Delver and return it while the old Ornithopter stays in exile. |
| Countered return | Stifle counters the return after six mana is spent and the source is sacrificed. |

The shared comparison covers the announced graveyard target and owner, stack
size, tap status, return cost and sacrifice, and final public zones. For each
returned permanent it checks name, owner, controller, stats, subtypes, artifact
type, tap status, flying, and the flying counter. Forge uses its fixture phase
setter and native untap operation for the specified main phases. XMage and Rust
use their ordinary turn transitions. [Paired fixture](../../../../fixtures/ghost-vacuum/windows.json) ·
[Reference revisions](../../../../data/reference-engines.json) ·
[Comparisons](comparison.json)

Forge and XMage each passed all ten authored runs. All 20 native projections
matched Rust across both seats. Both exact-name XMage originals passed.
One checks Kytheon's flying counter.
The other checks base stats and Spirit subtype. The Rust and paired windows
exercise the same transforming-card boundary with Delver of Secrets, which is
in the current registry. Searching the pinned Forge test tree found no direct
Ghost Vacuum case. The evidence archive records the initial adapter failures
and the successful reruns. [Raw evidence](raw.tar.gz)

Additional Rust windows verify ordinary bot cast, exile and staged return
choices, actor-only prompts, equal projections of public objects from both
seats, and rejection of hidden, stale, wrong-seat, and underfunded choices.
They cover changing the source's controller, a Devour choice that excludes
the other entrant, and a new Bowmasters entry trigger. Core tests cover
same-card zone changes, in-place copying, ability copies, artifact activation
prohibitions, redirected sacrifice, entry replacements, later ability
removal and the counter timestamp. Headless form tests distinguish
identically named graveyard cards by owner and identity and announce the
untargeted sacrifice cost. [Session tests](../../../../crates/mtg-runner/src/session/ghost_vacuum_tests.rs) ·
[Core tests](../../../../crates/mtg-core/src/game/artifacts/linked_exile_tests.rs) ·
[Decision forms](../../../../crates/mtg-desktop/tests/decision_forms.rs)

## Replay and remaining gates

Two Rust runs produced ten byte-identical projections and 16 byte-identical
recordings. Replay verified both observers at 898 checkpoints and the runner
CLI verified every recording. The S02 freeze, all 846 generated C03 files,
the A01 dependency block, two earlier registry gap audits, and 94 archived
runtime sources matched their original bytes. [Validation receipt](receipt.json)

Independent C03 whole-card and shared-mechanic review, broader upstream
applicability review, and P03 live desktop acceptance remain open. Production
admission of the newly definition-complete variant still requires card,
deck, and sideboard review. Paired full matches, sideboarding, worker-count
parity, and resumed campaign equivalence remain A01 gates.
[A01 acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Session replay runs in process. The forms use fresh in-memory egui harnesses
and application-local AccessKit events. Native adapters build pinned archives
using separate Java homes, offline Maven repositories, and headless AWT.
The Git-common lock serializes Cargo and native builds. Historical
verification needs the original evidence directories from the primary checkout.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/ghost-vacuum.XXXXXX")
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_TARGET_DIR="$run/target" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
GHOST_VACUUM_PROJECTIONS="$run/rust" GHOST_VACUUM_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 3 -p mtg-runner --lib ghost_vacuum
flock -x "$lock" cargo test --locked --offline -j 3 -p mtg-desktop --features gui-tests --test decision_forms
tools/ghost-vacuum/run-native.sh forge "$run/forge"
tools/ghost-vacuum/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/ghost-vacuum/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/ghost-vacuum/audit.py "$run/identity-a01.json"
python3 tools/freeze_selected_pool.py --verify data/selected-pool/frozen
python3 tools/generate_c03_backlog.py --verify
python3 tools/verify_coverage_reconcile.py --mode historical
```
