# Pithing Needle implementation and validation

Pithing Needle adds the 99th of 745 selected Oracle identities. At base
`ca0db981`, it fills the last registry gap in five variants, each with a
single sideboard copy. The number of frozen variants with definitions for
every main-deck and sideboard card rises from 97 to 102 of 1,595. The card
appears in 211 main decks and 106 sideboards across the full frozen pool.
The five newly complete variants still require production admission.
[Frozen identity and variant audit](identity-a01.json)

## Rules and implementation

The frozen Oracle card is a colorless `{1}` artifact with identity
`a188fe7e-68de-4c7c-806c-bfe8fc7b44bf`. It takes the shared card-name
choice as it enters. The resolving spell remains public on the stack
until its controller submits a legal name. Entry creates a new permanent
that carries the chosen name and immediately prohibits matching nonmana
activations. The shared activation checks use the source's current name,
including a changed name or face, and apply to both players. Null Rod's
current-type restriction still applies to artifact mana abilities. The
name restriction leaves mana abilities, cast costs, triggered abilities
and static abilities available under their usual rules.
[Frozen Oracle text](../../../../tickets/parallel-implementation/selected/card-a188fe7e-68de-4c7c-806c-bfe8fc7b44bf.md) ·
[Registered definition](../../../../crates/mtg-cards/src/interaction_family.rs) ·
[Shared activation checks](../../../../crates/mtg-core/src/game/prohibitions.rs)

Naming uses the pinned Oracle catalogue, including face names and cards
outside the implemented set. Token-only names and combined split-card
names are invalid. A battlefield rule stays active while the Needle is
tapped. Losing the ability or leaving the battlefield ends the restriction.
Re-entering requires a fresh choice. Torpor Orb's trigger suppression
leaves the as-enters choice available. The entry check also projects the
permanent's abilities before it offers the replacement choice. Relevant
rules include CR 201.4, 400.7, 602.5, 605.1, 611.3b and 614.12.
[Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt) ·
[Wizards card rulings](https://magic.wizards.com/en/news/feature/innistrad-midnight-hunt-release-notes)

## Paired-seat verification

| Window | Checkpoints |
| --- | --- |
| Mixed Karakas | Karakas's two abilities are legal before entry. With Needle naming Karakas under Torpor Orb, both players can still tap Karakas for white and neither can bounce a legendary creature. One Karakas helps pay for Disenchant, then the other can bounce Tamiyo. |
| Hand Channel | Needle prevents both players from activating Boseiju from their hands. Direct actions and staged funding previews and submissions reject before paying or discarding. After Disenchant, the controller stages the green payment, discards Boseiju and destroys Lotus Petal. |
| Named static ability | Blood Moon costs three mana and still makes Wasteland a Mountain with red mana. The Rust fixture implements Blood Moon's continuous clause through the shared land-type layer. |
| Current face | Needle names Tamiyo's back face. Meditate triggers Tamiyo's exile and transformed return. The new planeswalker cannot activate loyalty abilities until Needle leaves. Its restored +2 reaches four loyalty. |

Session verifies the bot's naming decision and human name submission in
both seats, rejects invalid, stale and wrong-seat submissions, and checks
both observations for hidden hand leaks. A Rust-only recast names Black
Lotus, returns Needle to hand, then enters with Fire as the new choice.
Core coverage exercises the same activation gate for hand, graveyard and
exile objects, plus layer-based name changes and the loss of printed
abilities. The desktop tests run in an empty in-memory egui harness using
application-local AccessKit events. Both seats can stage and submit Needle's
payment, name Karakas and still see its mana control.
[Prepared comparison inputs](../../../../fixtures/pithing-needle/windows.json) ·
[Session and replay tests](../../../../crates/mtg-runner/src/session/pithing_needle_tests.rs) ·
[Desktop form test](../../../../crates/mtg-desktop/tests/decision_forms.rs) ·
[Focus policy](../../../TEST_FOCUS_POLICY.md)

## Pinned reference engines

All 16 authored comparisons match Rust. Forge and XMage both run their
printed card in each seat and verify the cast, chosen name, activation menus
and resulting zones. The adapters check the physical card and each engine's
zone representation independently.

Forge passed its ability-picker test and AI reports 4261, 5896 and 4300,
covering casting, a second Needle's choice and the AI's evaluation of stealing
it. XMage passed both Blood Moon orderings, the Room-name test and two
multiplayer range-of-influence tests. The receipt records which interactions
the two-seat Rust runtime covers.
[Comparison](comparison.json) ·
[Forge adapter](../../../../tools/pithing-needle/forge/MagicAiPithingNeedleTest.java) ·
[XMage adapter](../../../../tools/pithing-needle/xmage/MagicAiPithingNeedleTest.java) ·
[Reference pins](../../../../data/reference-engines.json)

## Regression checks

Two focused Rust runs reproduced eight projections and ten recordings
byte-for-byte across 126 checkpoints. The engine, card, policy and replay
suites passed 624 tests. The runner passed 125 library tests and 44 targeted
integration tests. All 38 headless desktop tests and 79 Python tests passed.
Formatting and Clippy with warnings denied passed. The frozen pool and 94
archived runtime input hashes verified. All 846 generated C03 files verified,
and the generated A01 block matches the base bytes.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

## Qualification gates

Independent whole-card review, live desktop acceptance, production deck
admission and A01 full-roster matches, sideboarding, worker parity and resume
equivalence remain open. The current engine directly models battlefield and
hand activations. The shared zone check is exercised for graveyard and exile
objects, with full unearth, cycling and Room interactions left to their
mechanics and card owners. Named permanents entering as a copy and entry
replacements that change a named permanent's controller or face remain
outside the existing shared entry contract.
[Validation receipt](receipt.json) ·
[A01 acceptance criteria](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Run from the implementation revision in the receipt. The native runner uses
the primary checkout's pinned reference sources, offline Maven cache and
toolchains under `.tmp`. Set `PITHING_NEEDLE_REFERENCE_DEPS` to use another
copy of those dependencies. Cargo and Maven serialize through the Git-common
lock. The native JVMs are headless and the desktop tests keep rendering and
input inside the test process.
[Raw logs, projections and recordings](raw.tar.gz)

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/pithing-needle.XXXXXX")
mkdir "$run/rust" "$run/replays"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
PITHING_NEEDLE_PROJECTIONS="$run/rust" PITHING_NEEDLE_RECORDINGS="$run/replays" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib pithing_needle
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-desktop --features gui-tests \
  --test decision_forms --test replay
tools/pithing-needle/run-native.sh forge "$run/forge"
tools/pithing-needle/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/pithing-needle/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/pithing-needle/audit.py "$run/identity-a01.json"
python3 tools/generate_c03_backlog.py --verify
```
