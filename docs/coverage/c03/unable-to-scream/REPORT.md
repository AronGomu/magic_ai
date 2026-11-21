# Unable to Scream validation

Unable to Scream is registered as a blue Enchantment — Aura with cost
`{U}` and mana value 1. At the `0055c589` base, this adds the 86th of
745 selected definitions and closes the sole registry gap for one frozen
Izzet Delver variant with a sideboard copy. Twenty-one of 1,595 variants have
every main-deck and sideboard definition at this checkpoint. Whole-card
qualification, production deck admission, and campaign acceptance
remain open.
[Selected card ticket](../../../../tickets/parallel-implementation/selected/card-3d240726-5214-4493-8537-29bf65db1e4b.md) · [A01 identity audit](identity-a01.json)

## Printed clauses

- **Enchant creature.** The shared Aura cast uses ordinary sorcery timing,
  announces one creature on either side, and pays the printed blue cost.
  Resolution checks the announced battlefield identity again. The Aura
  enters on a fresh battlefield identity already attached, or goes to the
  graveyard if its sole target is illegal. Current attachment legality and
  removal use the shared state-based actions. Relevant rules include
  CR 303.4a–e, 400.7, 601.2c–h, 608.2b, 702.5a–b and 704.5m.
- **Toy artifact creature, ability loss, base 0/2.** One static effect
  reads the Aura's live battlefield attachment. It adds Artifact, Creature,
  and Toy in layer 4, clears abilities in layer 6, and sets base 0/2 in
  layer 7b. Color, supertypes, and other types remain. Later grants in
  layer 6 can apply and stat bonuses and +1/+1 counters still modify the
  new base in layer 7c. The effect uses the Aura timestamp, which the
  shared attachment path refreshes on a move to a different recipient.
  Relevant rules include CR 205.1b, 613.1d, 613.1f, 613.4b–c, 613.6
  and 613.7a/e.
- **Face-up prohibition.** Magic_AI needs a durable face-down status for
  spells and permanents, layer 1b characteristics, viewer-specific
  identity masking, and a shared turn-face-up event. Both a
  special action under CR 116.2b and an instruction such as Break Open
  must check the same prohibition against the current source and
  attachment before changing the face, timestamp, or observations.
  Existing Adventure, copy, and transformed-face state tracks physical
  card faces under different rules. CR 101.2, 613.2b, 613.7f, 702.37,
  and 708.2–11 apply to the missing path. XMage has an original case
  for this clause.
  [Current face model](../../../../crates/mtg-core/src/game/characteristics.rs)

The frozen object has one normal face and one keyword. The three exact
paragraph IDs are bound in the identity audit. There is no special deck
limit, printed auxiliary cost, random choice, or generated object.
Toy is a creature subtype. Aura entry without a spell target and
Aura-spell copies remain shared entry and copy coverage gaps.
[Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Authored windows

| Window | Observed behavior |
| --- | --- |
| Layers and removal | Giant Growth and an earlier Jump make Child of Night 5/4 with flying and lifelink. The Aura makes it 3/5 with neither ability. A later Jump grants flying. After Disenchant destroys the Aura, the creature loses Artifact and Toy and returns to 5/4 with lifelink. |
| Artifact destruction | Pashalik Mons remains a red legendary Goblin Warrior and gains Artifact and Toy. Smelt can now target it. It dies without a death trigger and the unattached Aura goes to its owner's graveyard. |
| Target dies in response | Lightning Bolt kills the creature while the Aura is still on the stack. The Aura goes to its owner's graveyard on resolution. |
| Own creature | The caster enchants their Grizzly Bears. A later Ovinize sets base 0/1 while Artifact and Toy still apply. |

The Rust Session tests use both caster seats, staged payment, a human
cast and a bot cast. Wrong actors, stale revisions, illegal targets,
insufficient payment, off-turn casting and casting with an occupied
stack are rejected atomically. Recordings include both observations at
each committed decision and check hidden hand identities and replay
equivalence. A shared layer regression moves an Aura to another creature,
checks the new timestamp against a preexisting ability grant and base
setter, and verifies that the recipient's +1/+1 counter remains.
[Shared fixture](../../../../fixtures/unable-to-scream/windows.json) · [Session tests](../../../../crates/mtg-runner/src/session/unable_to_scream_tests.rs) · [Layer tests](../../../../crates/mtg-core/src/game/continuous_tests.rs)

## Pinned comparisons

Forge and XMage each passed all four authored windows in both seats.
All 16 comparisons match the Rust projections. The checkpoints include
the target list and announced cost, attachment, current types and
abilities, power and toughness, stack, and graveyards.
[Comparison](comparison.json)

The test inventory found two original XMage cases and no Forge test
that directly names the card. XMage passed both unmodified cases.

| Original XMage case | Magic_AI disposition |
| --- | --- |
| `becomesEffectTest` | The authored face-up windows cover layer changes and restoration. The exact Llanowar Elves and Appetite for the Unnatural sequence is unported. |
| `preventFromTurningFaceUpTest` | The pinned engine verifies that Break Open has no effect while the Aura is attached and works after removal. The Magic_AI case needs the CR 708 state and event described above. |

## Verification

All 615 core, card, policy, and replay tests and all 78 runner library
tests passed. The two focused runs produced eight byte-identical
recordings and eight byte-identical projections. Formatting, workspace
Clippy with warnings denied, and 23 coverage and publication tests
passed. The frozen S02 outputs verified, and C03 reproduced all 846
generated files. The A01 generated dependencies block matches the base
byte for byte.

The first attempts exposed stale live registry counts, an ambiguous
Rust test type, and Java syntax newer than XMage's pinned Java 8 test
target. The fixes and reruns are recorded in the receipt. The optional
workspace run stopped at the long B01 integration test in favor of
the completed rules and runner suites. The raw archive preserves these
attempts, the projections and recordings, and the reference reports.
[Receipt](receipt.json) · [Raw evidence](raw.tar.gz)

## Reproduce

Use the pinned reference clones, offline Maven cache, and Maven toolchain
in the project root's `.tmp`. Set `UNABLE_TO_SCREAM_REFERENCE_DEPS` to
use another dependency directory. The harness uses in-process Session
actions and native scripted casts with displays and session sockets
unset and isolated JVM homes.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
run=$(mktemp -d /tmp/unable-to-scream-validation.XXXXXX)
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
export CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
UNABLE_TO_SCREAM_PROJECTIONS="$run/rust" UNABLE_TO_SCREAM_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib unable_to_scream
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-core \
  attached_effect_moves_to_the_new_recipient_at_its_new_timestamp
tools/unable-to-scream/run-native.sh forge "$run/forge"
tools/unable-to-scream/run-native.sh xmage "$run/xmage"
python3 tools/unable-to-scream/compare.py fixtures/unable-to-scream/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```
