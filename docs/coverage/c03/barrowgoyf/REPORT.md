# Barrowgoyf validation

Barrowgoyf is registered as a black `{2}{B}` Lhurgoyf with deathtouch,
lifelink, and power and toughness derived from the distinct card types
across both graveyards. The engine tests its characteristic-defining
ability in hand, on the stack, and on the battlefield. Two copies of the
same card type contribute once.
[Frozen C03 owner](../../../../tickets/parallel-implementation/selected/card-74c0164c-130f-4572-9066-626c77f6e2ff.md) ·
[Definition](../../../../crates/mtg-cards/src/combat_family.rs) ·
[Identity and rules pins](identity-a01.json)

Combat damage binds the actual damage dealt to a player to the triggered
ability. The ability uses the controller at the time of damage, and its
stored count survives a graveyard change and a response that returns
Barrowgoyf to hand. Partial prevention reduces the count. Full prevention
creates no trigger. A blocked 1/2 Barrowgoyf and a 2/2 Grizzly Bears die
simultaneously after dealing damage, with one life gained by Barrowgoyf's
controller.

The controller chooses whether to mill during resolution. With adequate
library size, milling uses one replacement-aware batch and offers only
the creature cards from that batch. Face-up exile from Dauthi Voidwalker
is a public destination under rules 400.7j and 701.17c. The second choice
lets the controller take one eligible card or decline. Resolution ends
immediately when there are zero eligible cards.
The other seat sees the public mill and which card leaves its public
destination, while the fresh hand identity is visible to its owner.
[Game rules](../../../../data/rules/MagicCompRules-20261106.txt) ·
[Session cases](../../../../crates/mtg-runner/src/session/barrowgoyf_tests.rs) ·
[Damage prevention case](../../../../crates/mtg-core/src/game/combat/tests.rs)

A paid Mockingbird copy retains the Lhurgoyf subtype and gains Bird and
flying. It and the original deal damage together and use the ordinary
trigger-order choice. The first trigger leaves one card in the library
and the second skips its two-card mill. The creature has one face and a
fixed printed cost. Its trigger is untargeted, with ordinary zone moves
creating the fresh identities.
[Session cases](../../../../crates/mtg-runner/src/session/barrowgoyf_tests.rs)

## Native comparisons

Twenty-four of 28 paired-seat comparisons matched the Rust projection.
The compared checkpoints are before combat, after damage and trigger
placement, and after ability resolution. They capture power and toughness,
life, stack size, library sizes, graveyards, exile and the active player's
hand. The adapters use the printed cards, native damage and stack, and
prescribed responses to each engine's choices.
[Fixture](../../../../fixtures/barrowgoyf/windows.json) ·
[Reference pins](../../../../data/reference-engines.json) ·
[Comparison](comparison.json)

| Window | Result |
| --- | --- |
| Take creature | Mill two, retrieve Delver of Secrets, and retain the preexisting exiled Delver. Barrowgoyf ends as a 3/4. |
| Decline mill | The trigger goes on the stack. Declining preserves the library and the 2/3. |
| Decline recovery | Mill three cards with exactly three in the library. Both eligible creatures stay in the graveyard. |
| No creature | The two milled noncreatures stay in the graveyard. Forge's zone-choice callback receives an empty candidate set. |
| Replacement | Dauthi Voidwalker sends the milled cards to exile. Only the newly milled Delver is eligible, and it reaches the hand. |
| Short library | Both pinned engines accept the optional two-card mill with one card left, milling Swamp and growing Barrowgoyf to 3/4. Rule 701.17b makes the choice unavailable in Rust, which leaves Swamp in the library and Barrowgoyf at 2/3. Both seat orders reproduce the difference. |
| Blocked | Deathtouch and lifelink apply to damage to Grizzly Bears. Neither player takes combat damage and the stack stays empty. |

XMage's `BarrowgoyfTest` passed unchanged in its four methods. Their
positive choice, mill decline, recovery decline, and no-creature cases
have ordinary Session equivalents. The originals use Bitterblossom for
Kindred and enchantment, Baneslayer Angel as the creature to return, and
Invasion of Zendikar as a noncreature battle. Those three printed cards
remain outside the compiled catalogue. The comparisons use supported
cards in those roles. The original Kindred/Battle use remains evidence
from the native execution and shared type-count coverage.

Forge's `GameCopierOrphanEffectTest` passed unchanged in all four methods.
Three use an in-play, removed or stale-copied Barrowgoyf to check its AI
simulator's copy and characteristic effect behavior. The Rust Mockingbird
case exercises a rules-level copy. Forge's remaining literal occurrence
is in a Vintage test deck list, where the card is deck context.
[Original census, sources and test logs](raw.tar.gz)

## Replay and roster

The tests use ordinary human actions and a bot's mill and recovery choices.
They check actor-only prompts, hidden library and owned hand identities,
wrong-seat and stale submissions, underpayment, invalid trigger order and
an older same-named exile identity. Session verifies both permitted views
at all 474 recorded checkpoints. A repeat run produced 18 byte-identical
recordings and 14 byte-identical comparison projections. The headless
desktop reader matched 464 seat perspectives and 18 inspector frames.
Both readers rejected tampered payment, an older exile identity, and a
modified second-seat observation.
[Validation receipt](receipt.json) ·
[Recordings and replay logs](raw.tar.gz)

The workspace library suite passed 630 tests with eight ignored. The card
and replay suites passed 258 tests, including the historical catalogue
serialization guard. The headless desktop suites passed 12 tests and the
in-memory form suite passed 44. The Barrowgoyf form test submits both
answers to each resolution prompt in both seats. The S02 freeze and 846
generated C03 files verified byte for byte. The historical verifier
confirmed 94 pinned sources, and the coverage suites passed 23 tests.
Formatting and workspace Clippy with all features and warnings denied passed.
[Build and test logs](raw.tar.gz)

At `ce7ebc5c`, Barrowgoyf raises compiled coverage from 123 to 124 of
745 frozen identities. There are 585 copies across 224 variants, with 29
in main decks and 556 in sideboards. The roster remains at 129 of 1,595
definition-complete variants. The Dimir Tempo variant beginning
`6413a026f5a9` has three Barrowgoyf and one Shoot the Sheriff in its
sideboard. It is the one variant whose two remaining definition gaps
are this pair. When both definitions are present, the projected total is
130 definition-complete variants. Frozen play admission for that variant
remains false.
[Compiled-catalogue audit](identity-a01.json) ·
[Dimir Tempo qualification](../../../../tickets/parallel-implementation/selected/deck-06.md) ·
[Shoot the Sheriff owner](../../../../tickets/parallel-implementation/selected/card-2038138e-2e52-41e4-90fc-443fa054c5c0.md)

## Remaining acceptance

Independent whole-card review, R01 disposition of the short-library
differences, and manual live desktop acceptance remain open. A01 requires
combined integration verification, production admission, full matches,
sideboard plans, paired seats, worker-count parity and resumed trace
equivalence. The evidence is pinned to the local Barrowgoyf implementation
head. A merge preview against Shoot the Sheriff's `d183b0d8` implementation
found a live source-index conflict. The two branches together are expected
to have 171 compiled turn definitions and 168 source-index entries.
[A01 owner](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md) ·
[R01 owner](../../../../tickets/parallel-implementation/r01-resolve-retained-cross-engine-rule-disagreements.md)

## Reproduce

Use the evidence commit containing this report and archive. The receipt
identifies the implementation commit tested. The native runner archives
the two reference revisions from the local reference clones and uses
offline Maven copies in disposable directories. The Rust Session and
desktop checks clear host display, desktop bus, and compositor variables
and use private XDG directories. Desktop forms use an in-memory egui
surface with application-local AccessKit input. All builds use the common
Git build lock.
[Validation receipt](receipt.json) ·
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
run=$(mktemp -d /var/tmp/barrowgoyf.XXXXXX)
mkdir "$run"/{logs,recordings-final,recordings-repeat,rust-final,rust-repeat,cli}
mkdir "$run"/{config,cache,data,tmp}
mkdir -m 700 "$run/runtime"
tar -xf docs/coverage/c03/barrowgoyf/raw.tar.gz -C "$run" \
  checks.sh check-publications.sh rust-checks.sh cli/verify-replay.py \
  historical-a01.sha256 stage-historical-coverage.py historical-coverage-inputs.sha256
shared=$(git rev-parse --path-format=absolute --git-common-dir)
while read -r hash path; do
  if [[ ! -f "$path" ]]; then
    install -D -m 644 "$(dirname "$shared")/$path" "$path"
  fi
done < "$run/historical-a01.sha256"
sha256sum -c "$run/historical-a01.sha256"
python3 "$run/stage-historical-coverage.py" > "$run/historical-coverage-restaged.sha256"
cmp "$run/historical-coverage-inputs.sha256" "$run/historical-coverage-restaged.sha256"
bash "$run/checks.sh" "$run"
bash "$run/check-publications.sh" "$run"
tools/barrowgoyf/run-native.sh forge "$run/forge"
tools/barrowgoyf/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/barrowgoyf/windows.json \
  "$run/rust-final" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/barrowgoyf/audit.py "$run/catalogue.json" "$run/identity-a01.json"
env -u DISPLAY -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XAUTHORITY \
  -u DBUS_SESSION_BUS_ADDRESS -u SWAYSOCK -u HYPRLAND_INSTANCE_SIGNATURE \
  XDG_RUNTIME_DIR="$run/runtime" XDG_CONFIG_HOME="$run/config" \
  XDG_CACHE_HOME="$run/cache" XDG_DATA_HOME="$run/data" TMPDIR="$run/tmp" \
  python3 "$run/cli/verify-replay.py" "$run"
```

The comparison command exits with the four retained short-library
differences. The raw archive includes the preliminary Rust macro and
desktop query failures, and the Forge harness failure before the
prepared attacker was marked ready. The first C03 publication check
identified two missing ignored A01 audit files. The verification rerun
used byte-identical copies from the primary checkout, as did the historical
coverage verifier for its ignored archive inputs. The final regression
commands use the current Cargo test target names.
