# Tamiyo, Inquisitive Student // Tamiyo, Seasoned Scholar

Tamiyo adds one controlled playable definition to the frozen roster. At
the `d7a255fb` base, 89 of 745 selected identities now have definitions.
Of 1,595 frozen variants, 292 use Tamiyo and 23 have every main-deck and
sideboard definition. Whole-card qualification, production deck admission,
and campaign acceptance remain open.
[Identity and roster audit](identity-a01.json) · [C03 card ticket](../../../../tickets/parallel-implementation/selected/card-1ed9e351-0000-4b75-8ecb-d15bd88df68a.md)

## Frozen definition and coverage

| Clause | Implemented behavior and observed checkpoints |
| --- | --- |
| Front face and flying | The ordinary creature cast costs `{U}`. The legendary blue 0/3 Moonfolk Wizard has flying. A ground creature cannot block it in the attack window. |
| Attacks and investigate | Declaring Tamiyo as an attacker queues one trigger even at zero power. The resolving controller creates one colorless Clue artifact token through token creation and entry. |
| Clue | The controller pays `{2}` and sacrifices that same token without a tap cost. The draw waits for the ability to resolve. The frozen token record is named Clue. CR 111.4 and 111.10f give the created object the in-game name Clue Token. |
| Third draw in a turn | The event counts the controller's successful draws, including the turn draw. Divination can supply two separate draws. A prohibited draw makes no progress toward three. Brainstorm finishes putting cards back before the trigger goes on the stack. The original permanent is exiled and the card returns with a fresh identity under its owner, including when a different player controlled the trigger. Exiling the source in response leaves it in exile. |
| Back face | Seasoned Scholar enters with two loyalty counters. Its color indicator is green and blue, with no mana cost, and its mana value is 1 from the front face. It is a legendary planeswalker with subtype Tamiyo and reverts to the front name on departure. The back face and the token cannot be deck entries. |
| +2 | The loyalty cost adds two counters on activation. Each declared attack against the activating player or their planeswalker queues its own untargeted −1/−0 effect. Combat uses the reduced power. The delayed effect survives removal of its source and expires at the start of its controller's next turn. Resolved modifiers expire at cleanup. |
| −3 | The activation costs three loyalty and can target only an instant or sorcery in that player's graveyard. The target is checked again at resolution. A legal green card offers a mandatory choice of one of the five mana colors after the return. The green window funds Lightning Bolt with the chosen red mana. Losing the target in response prevents the return and the mana choice. |
| −7 | The ability counts the library on resolution and rounds the draw up. With 11 cards in the library it draws six and creates a public emblem. At the next cleanup its controller keeps 12 cards. |

The frozen record includes the Oracle faces, source hashes, and six
reviewed paragraph IDs. The separate Clue ticket binds its activation
paragraph. The relevant rules include CR 111.4, 111.10f, 114, 121.2,
202.3b, 306.5b, 400.7j, 508.1m, 514.1–2, 603.3, 603.7, 606.3–5,
608.2b, 608.2h, 701.16, 702.9, and 712.11a. Neither the card nor the
token has a deck-limit exception.
[Frozen identity and clauses](identity-a01.json) · [Clue object ticket](../../../../tickets/parallel-implementation/selected/object-496e1083-c792-40a4-adf4-fec1d559cd5e.md) · [Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Paired-seat and native evidence

The shared fixture runs five windows in both seats. It compares attack,
Clue payment and draw, transformation, combat damage, green and nongreen
recursion, and the emblem's effect on cleanup. Rust also replays ordinary
front-face casting, prohibited draws, the stolen front returning to its
owner, removal before transformation, removal before the +2 resolves,
graveyard exile in response to −3, and bot activation and color choice.
The Session tests cover rejected costs, wrong and stale choices, both
seat observations, hidden hands, and deterministic recording verification.
[Shared fixture](../../../../fixtures/tamiyo/windows.json) · [Rust Session tests](../../../../crates/mtg-runner/src/session/tamiyo_tests.rs) · [Native comparison](comparison.json)

Pinned Forge and XMage each matched Rust in all ten authored seat
projections, for 20 agreements. XMage
also ran the six original Tamiyo tests unchanged, the original transforming
double-faced card test from EtherealValkyrieTest, and the original
`cantPlayTDFCBackSide` test. The Forge inventory found one deck-list entry
in a deck-classification print test and no Tamiyo rules case. The Forge
adapter uses its phase setup hooks, native attack triggers and combat damage
routines. Its projection covers the listed checkpoints. XMage uses its
scripted player priority and attack APIs.
[Reference pins](../../../../data/reference-engines.json) · [Native runner](../../../../tools/tamiyo/run-native.sh) · [Raw evidence](raw.tar.gz)

The trial runs retain the initial XMage source-path error, an XMage adapter
that supplied spurious targets to untargeted loyalty abilities, and a
Forge adapter that selected the token's permanent-spell entry before its
activated ability. The final adapters use the actual printed abilities,
with their source files checked against the engine pins.

## Regression checks

Two Rust runs produced byte-identical results for 24 complete recordings
and ten projections. The second run passed 615 core, cards, policy, and
replay tests, 86 runner library tests, eight runner integration tests,
and 20 in-memory desktop checks. The C03 generator reproduced all 846
generated files, the S02 freeze verified, and all 29 Python tests passed.
The two historical A01 gap audits match their originals byte for byte.
Formatting and workspace Clippy with warnings denied passed.
[Validation receipt](receipt.json)

## Open obligations

- The native projections cover representative checkpoints. Compound entry
  and draw replacement ordering, ability copying, extra or skipped turns,
  attacks at battles, changing control in combat, multiple simultaneous
  Tamiyo objects, and replacement effects that create extra Clues still
  need card-specific comparison.
- Foretell through Ethereal Valkyrie and Oskar's cast-from-graveyard
  exception have upstream XMage results. The Rust windows cover
  front-face casting and back-face exclusion but lack those two upstream
  interactions. General copy and face-down variants, including copies
  of the planeswalker face, remain open.
- The engine represents the emblem as a command-zone effect with public
  identity and player. The current scope covers the hand-size rule.
  General command-zone interactions and competing hand-size effects
  have no evidence here.
- Desktop input was exercised in the in-memory egui harness. A live
  graphical acceptance session, full-roster qualification and production
  match or campaign acceptance are still pending.

## Reproduce

Use the pinned engine clones, offline Maven cache and Maven toolchain
under the main checkout's `.tmp`. Set `TAMIYO_REFERENCE_DEPS` if those
dependencies are elsewhere. The native runner clears host session and
display variables and uses isolated JVM homes. Cargo and Maven runs
share the Git-common serial build lock.
[Test focus policy](../../../TEST_FOCUS_POLICY.md) · [Validation receipt](receipt.json)

```bash
run=$(mktemp -d /tmp/tamiyo.XXXXXX)
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
TAMIYO_PROJECTIONS="$run/rust" TAMIYO_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib tamiyo
tools/tamiyo/run-native.sh forge "$run/forge"
tools/tamiyo/run-native.sh xmage "$run/xmage"
python3 tools/tamiyo/compare.py fixtures/tamiyo/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```
