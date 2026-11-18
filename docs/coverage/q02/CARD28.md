# CARD28 Thundering Falls ordinary play and triggered surveil

The [Session regressions](../../../crates/mtg-runner/src/session/q02_falls_tests.rs)
exercise Thundering Falls from hand in its controller's main phase. Both
seats use the typed priority, activation, casting, mana and resolution
decisions. The four ordinary-play branches use the registered definitions
and an opposing Torpor Orb already on the battlefield.

| Branch | Checkpoints |
| --- | --- |
| Keep | Falls moves to a fresh battlefield identity tapped. Its independently queued trigger exposes Gilded Drake only to the controller. Keeping it leaves Channeler at 1/1 and makes Drake the next draw. Falls untaps on its controller's next turn and produces blue immediately with an empty stack. |
| Mill | The normal bot plays Falls and chooses to mill. Drake moves to a fresh, public graveyard identity and Channeler becomes 3/3. The next draw is Mountain. Falls untaps normally, pays its tap cost and produces red immediately. |
| Source loss | Wasteland sacrifices itself and destroys the tapped nonbasic Falls in response. Falls moves to its owner's graveyard and the same trigger remains on the stack. The land supplies the third graveyard type and Channeler stays 1/1 until Drake supplies the fourth. |
| Consign | The opponent stages blue from Island and casts Consign with zero repetitions. The one legal target is the Falls trigger. The spell counters it with no surveil decision, the tapped Falls stays in play and Drake remains the next draw. |

The resolver rejects opponent and stale revisions, unseen and duplicate card
IDs, and incomplete partitions. Land play rejects the opponent and a second
land play. Mana activation rejects an already tapped Falls and an unsupported
color. Consign rejects the land as a target. Rejected submissions preserve
the Session's two frames, revision and authoritative game snapshot. GameLog
checks both observations at each action and the test re-executes every
recording deterministically through normal turn and game-end decisions.

The separate Heat pair advances to the next main phase, then uses the same
Falls for a staged red payment. With Drake kept, the opposing 3/3 Channeler
takes two damage and remains in play. With Drake milled, six damage is lethal
and the Channeler moves to a fresh graveyard identity. The target's graveyard
is fixed across the pair. Heat is on the stack during the count. This joins
the existing [resolution-time Heat threshold coverage](../../card17-card30/VALIDATION.md)
to Falls' actual surveil choice and mana payment.

## Rules and earlier evidence

Land play is a special action with the normal once-per-turn limit. The
tapped-entry replacement is already reflected when the entry trigger is
queued. Island and Mountain are intrinsic blue and red mana abilities,
respectively. Their only cost is tapping, and they resolve without using the
stack. The automatic entry trigger has no target or cost, and resolution
allows an optional disposition for one card. An independently queued
ability survives source loss. Spell casting, alternate spell costs, spell
modes, fixed duration, and targeted or delayed Falls triggers are
inapplicable to its printed text. [Pinned rules, CR 113.7a, 305, 603, 605, 614.1d and 701.25](../../../data/rules/MagicCompRules-20261106.txt)

- [R02](../../r02/REPORT.md) compares actual Mire search candidates, the mandatory shuffle, tapped arrival, and both native keep/mill choices. Its unchanged originals exercise companion surveil, search and payment restrictions, and fetch AI.
- [Featured fetch](../../featured-fetch/VALIDATION.md) compares exact candidates and no-setter entry. [Daze](COUNTERS.md) has a separate both-seat decision and replay with a tapped Falls returned at alternate-cost payment.
- [M06 subtype setting](../../m06-integration/LAND_SUBTYPE_NATIVE.md) compares the already-activated Tarn into the active-setter boundary and preserves XMage's tapped-entry discrepancy. It remains open as recorded there.
- [Registered Orb](CARD13-CARD29.md) establishes real deployment of Orb and creature-entry suppression. The current ordinary Falls control establishes that the noncreature entry still queues its own trigger.

At the native pins, XMage had no literal Falls test in `Mage.Tests`. Forge's
literal occurrence is a decklist in `FlatMonteCarloVintageMetaTest`, which
supplies no dedicated Falls decision checkpoint. The R02 originals retain
their prior dispositions. XMage's `TorporOrbTest` covers creature, death and
token observers. `PersistTest.testInteractionWithToporOrb` covers different
death and persist triggers. `IsochronScepterTest.testCopyCardWithReplicate`
covers a copied Consign targeting a colorless spell. M06 documents the
`BloodMoonTest` replacement/trigger divergence and the ignored Madblind
Mountain original. These adjacent cases exercise different boundaries.
The authored checkpoint comparison uses the pinned engines' own cards and
mechanics. All original inputs and results retain their earlier pins.

## Runtime and replay validation

Fifty-six focused Rust tests passed, including the Session, R02, featured
fetch, featured lands, Orb/Talent, red damage, surveil lands and M06 subtype
suites. The standalone `mtg-runner rules-verify` command accepted all
12 new recordings. Formatting passed. [Validation receipt](card28-receipt.json)

The existing [registered Session driver](../../../crates/mtg-runner/examples/q02_torpor_orb.rs)
also completes both games from the exact 60+15 pools in the seed-13
exchange branch. Seat One runs the bot and seat Two submits typed human
decisions. Both played Falls tapped with a fresh battlefield identity and
a separate trigger. Using zero-based indices, seat One mills Scalding Tarn
at decision 189 in game 1 and keeps Boomerang Basics at decision 152 in
game 2. Seat Two mills Scalding Tarn at decision 278 in game 2. Seat One
wins 2–0. The standalone match verifier accepts the complete recording.
The configuration, decisions, checkpoints and result match the earlier
seed-13 recording. The two builds carry different match-source hashes.

## Pinned native comparison

XMage `688ee53a` and Forge `75a77f43` each passed four authored tests
with zero failures or skips. The [comparison](card28-comparison.json)
matches both Rust seat orientations against each engine at the entry,
response, source-loss and resolved boundaries that apply to each branch.
The projection includes the actual surveil card and selected disposition,
the Consign target, the graveyard transitions, Channeler's current power
and the produced mana. Mutating the Forge Consign result to report an
untapped Falls fails the comparison. Both native suites drive the untap and
mana operations. XMage uses full test turns, and Forge stages the relevant
phase boundaries.

The first XMage attempt exposed Java 8 adapter compilation issues. The
second exposed an incorrect test-harness stack matcher for Consign. The
successful run uses the underlying ability text for the matcher and
validates the actual target ID in the target callback. The failed logs
remain with the [validation receipt](card28-receipt.json).

## Reproduction and isolation

Generate the headless Session recordings with the shared Git BUILD lock.
The native runner takes that same lock, exports each pinned source tree
into a disposable directory and injects only the corresponding project
adapter. It uses offline Maven, a copied dependency cache, isolated Java
homes and headless AWT. Forge drives the real untap operation at a staged
turn boundary. XMage proceeds through the intervening turns.

```sh
scratch=$(mktemp -d)
mkdir "$scratch/rust"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
flock -x "$lock" env -u DISPLAY -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XAUTHORITY \
    -u DBUS_SESSION_BUS_ADDRESS -u XDG_RUNTIME_DIR \
    CARGO_TARGET_DIR="$scratch/target" Q02_FALLS_EVIDENCE_DIR="$scratch/rust" \
    cargo test --locked --offline -p mtg-runner --lib q02_counter_tests::falls
tools/card28/run-native.sh "$scratch/rust" "$scratch/native" xmage forge
python3 tools/card28/compare.py "$scratch/rust" "$scratch/native" "$scratch/native"
```

All acquired build locks were released. The test processes used no host
display, workspace, focus or input. [Validation receipt](card28-receipt.json)

## Remaining gates

- M05/M06/M08 still have applicable entry-replacement ordering, copy or
  animated-land entry under Orb, simultaneous entry/control and trigger
  multiplication, plus subtype/ability-setting interactions beyond the
  pinned M06 cases. The known XMage setter discrepancy retains its exact
  disposition. Generalized surveil-event observers, replacement and
  additional-card effects remain open where they apply.
- M07's direct mana and staged red Heat payment are covered. The combined
  live form and worker/resume checks still need the land-play, both mana
  choices and private surveil windows.
- A registered development game with Falls played while Orb is in play,
  native opposite-seat and full native decision/privacy parity, and a native
  Falls-to-Heat payment continuation remain open. The controlled reference
  comparison covers the ordinary boundary under an already resolved Orb.
- CARD28 still needs review of remaining applicable original-case dispositions,
  card-specific isolated real-client acceptance and independent qualification
  review. The Q02 production catalog, production admission of both exact
  60+15 decks, qualified seat-paired and sideboard campaign with worker/resume
  and replay parity, and independent M3 acceptance remain pending.
