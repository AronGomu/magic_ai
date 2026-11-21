# Damping Sphere

Damping Sphere is the 102nd of 745 selected Oracle identities in the
controlled registry. It supplies the sole missing definition in two frozen
Izzet Delver variants, each with one sideboard copy. The count of frozen
variants with complete main and sideboard definitions rises from 110 to 112
of 1,595 at the `189766bb` base. Both variants remain pending production
admission. [Identity and variant audit](identity-a01.json)

## Implementation

The registry binds the frozen colorless `{2}` artifact and both clauses under
Oracle ID `fd50d76c-7654-47b9-a5b6-d075874e4357`.
[Frozen Oracle card](../../../../tickets/parallel-implementation/selected/card-fd50d76c-7654-47b9-a5b6-d075874e4357.md) ·
[Controlled registry](../../../../crates/mtg-cards/src/interaction_family.rs)

The mana ability path offers and produces exactly one colorless mana when
a land's tap ability would produce at least two mana. It uses the source's
current type and applies in ordinary priority and staged payment. The tap,
any sacrifice cost and any damage from the ability still occur. After one
Sphere replaces the production, the new amount is below the threshold for
every other Sphere. [Mana activation](../../../../crates/mtg-core/src/game/mana.rs)

The spell cost path adds one generic mana per earlier successful cast by the
current caster for each active Sphere. This uses the shared per-player turn
counts, so spells cast before the Sphere entered and spells later countered
both count. The cost locks before funding and preserves the printed mana
value. A copy placed directly on the stack bypasses the cast event. A card
copy cast by permission uses the cast event and pays the applicable increase,
including when the permission waives its mana cost. Both effects require an
active battlefield ability. [Spell costs](../../../../crates/mtg-core/src/game/spell_costs.rs) ·
[Successful cast event](../../../../crates/mtg-core/src/game/triggers.rs) ·
[Pinned rules, CR 106.12b and 601.2f–i](../../../../data/rules/MagicCompRules-20261106.txt)

## Headless checks

| Window | Verified in the shared engine |
| --- | --- |
| Zero, one and two Spheres | In both seats, three consecutive Bolts cost 1/1/1, 1/2/3 and 1/3/5 total mana respectively. Ancient Tomb retains its two damage and produces two, one and one colorless. Sol Ring adds two colorless and Mountain adds one red in every window. Both players' spell counts reset on the next turn. |
| Entry and departure | The artifact's own cast uses its printed cost. Its effects begin on entry, see an earlier countered Bolt and an alternate-cost Daze, and end after Disenchant resolves. A land play and mana activations leave cast counts unchanged. |
| Spell copy and cast card copy | Twincast's stack copy adds no cast. A copied Bolt cast without its mana cost still requires the two generic mana due for prior casts. The other seat's Ancient Tomb provides only one of them. |
| Atomic rejection and both observations | Incorrect mana types, short allocations and staged payments leave the entire snapshot, session revision, tap status, life and successful cast history intact. Only the acting seat can query its prompt, and a hand card stays private to its owner. |
| Current characteristics | A colored three-mana producer is reduced if its current types include land. A nonland producer retains its printed output. A tapped Sphere's rules still apply. Removing its abilities also removes both effects. Capacity is checked against the replaced production. |

[Paired scenarios](../../../../fixtures/damping-sphere/windows.json) ·
[Session decisions and replay](../../../../crates/mtg-runner/src/session/damping_sphere_tests.rs) ·
[Layer and mana checks](../../../../crates/mtg-core/src/game/mana/tests.rs)

## Pinned reference comparison

All 12 paired Forge and XMage projections match Rust. They capture the
three mana activations, Tomb damage, the paid total of each of three spells,
and the final battlefield, graveyard, life and stack checkpoints. In the
two-Sphere window, XMage's script chooses between two identical effects.
Rust applies the identical one-colorless outcome directly.
[Comparison](comparison.json) · [Reference pins](../../../../data/reference-engines.json) ·
[Forge adapter](../../../../tools/damping-sphere/forge/MagicAiDampingSphereTest.java) ·
[XMage adapter](../../../../tools/damping-sphere/xmage/MagicAiDampingSphereTest.java)

Five unchanged XMage tests also pass. `EldraziTempleTest` covers the
restricted production with and without Sphere and includes a separate
unconditional-mana control. `ManaOptionsTest` covers the Temple's mana
options and the Nykthos replacement. The Forge pinned test-tree name
search returned zero direct hits. The raw archive includes the earlier
adapter attempts and the final Surefire reports. The earlier Forge adapter
used the colorless card constant for a mana-pool lookup, and the XMage
attempts exposed Java 8 compatibility and scripted choice issues.
[Validation receipt](receipt.json) · [Raw logs and recordings](raw.tar.gz)

## Regression checks

Two independent Rust runs reproduced all six projections and ten recordings
byte-for-byte across 228 checkpoints. The focused suites passed 626 core,
registry, policy and replay tests, 175 runner tests and 57 desktop library,
form and replay tests. Eight desktop child fixtures were ignored for direct
execution. Formatting, Clippy with warnings denied and 50 Python checks
passed. The P02B catalogue hashes, 228 frozen source inputs, 94 archived
runtime inputs and all 846 generated C03 files verified. The A01 generated
block matches the base. [Validation receipt](receipt.json)

## Qualification gates

- Independent C03 review and disposition of the exact upstream cases remain
  open. The Rust windows use the shared fixed-output mana abilities. Eldrazi
  Temple's restricted mana and Nykthos's costed, variable production need
  shared mana support for exact translations. Distinct interacting mana
  replacements also require an ordering contract.
- Card-specific bot funding and live desktop acceptance remain open. The
  observed Session decisions and in-memory forms run headlessly.
- Production admission needs reviewed deck and sideboard plans. A01 still
  requires full-roster matches in paired seats, sideboarding, worker-count
  and resume trace equivalence, and the R01, R02 and B02 prerequisites.

[C03 acceptance](../../../../tickets/parallel-implementation/selected/card-fd50d76c-7654-47b9-a5b6-d075874e4357.md) ·
[A01 campaign acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

The native harness archives the exact reference pins and runs their printed
cards with offline Maven dependencies. It defaults to the primary checkout's
`.tmp` directory. Set `DAMPING_SPHERE_REFERENCE_DEPS` for a different copy.
Cargo and native builds use the Git-common lock. The test process has no host
display or desktop session endpoints. [Focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/damping-sphere.XXXXXX")
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
DAMPING_SPHERE_PROJECTIONS="$run/rust" DAMPING_SPHERE_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib damping_sphere
tools/damping-sphere/run-native.sh forge "$run/forge"
tools/damping-sphere/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/damping-sphere/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/damping-sphere/audit.py "$run/identity-a01.json"
```
