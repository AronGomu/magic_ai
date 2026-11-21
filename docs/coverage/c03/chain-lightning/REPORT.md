# Chain Lightning implementation and validation

Chain Lightning adds the 98th of 745 selected Oracle identities. Its
registration supplies the last missing definition in seven frozen variants
at base `86b5fa4d`, bringing the count with complete main-deck and
sideboard definitions from 90 to 97 of 1,595. All 15 variants containing the
card use it in their main deck. The seven newly complete variants still
require production admission.
[Frozen identity and variant audit](identity-a01.json)

## Rules and implementation

The pinned red `{R}` sorcery deals 3 damage to any target. The targeted
player or the permanent's current controller may then pay `{R}{R}`.
Payment opens a separate choice to decline the copy, keep the announced
target, or choose a legal target for the copy. The payer controls and owns
the copy. The shared stack-copy path puts it on the stack directly and
validates changed targets for that controller. Each copy repeats the
payment sequence on resolution if its target is legal.
[Frozen Oracle identity 8785f42f-87b9-4a0a-89ce-ea423649ba9c](../../../../tickets/parallel-implementation/selected/card-8785f42f-87b9-4a0a-89ce-ea423649ba9c.md) ·
[Registered definition](../../../../crates/mtg-cards/src/interaction_family.rs) ·
[Resolution and payment](../../../../crates/mtg-core/src/game/resolution.rs) ·
[Stack-copy placement](../../../../crates/mtg-core/src/game/stack_copy.rs)

Damage prevention and redirection leave the payment with the announced
target or its controller. The resolving spell stays on the stack through
payment and copy choice. State-based actions then remove lethal permanents,
so a copy can inherit a legal target during the original's resolution and
fail its own legality check afterward. The rules used here include CR 115.4,
117.1d, 120.3, 608.2b–d, 608.2g, 704.3–4 and 707.10–10c.
[Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Session and replay

Each comparison window runs in both seat orders.

| Window | Checked behavior |
| --- | --- |
| Decline | The targeted player loses 3 life and declines with two available Mountains. |
| Chain | The recipient pays with two Mountains and retargets to the caster. The caster pays for a second copy and retargets back. The recipient takes damage again and declines after using both red sources. |
| Lethal permanent | The Bears have 3 damage marked while their controller pays. The copy retains the Bears. They die at the state-based check, leaving the copy with an illegal target and no further payment. |
| Illegal original | Swords to Plowshares exiles the target in response. The original goes to the graveyard without damage or a payment prompt. |

Session checks include staged and direct resolution mana abilities, bot
funding and targeting, independent actor routing, public stack identity,
hidden hand information, and atomic rejection of missing red mana, illegal
targets, stale submissions and wrong-seat actions. Additional paired Rust
cases distinguish a stolen permanent's controller from its owner, exercise
shielded and redirected damage followed by pay-and-decline, and check
loyalty and defense damage using prepared planeswalker and battle definitions.
[Prepared comparison inputs](../../../../fixtures/chain-lightning/windows.json) ·
[Session and replay tests](../../../../crates/mtg-runner/src/session/chain_lightning_tests.rs)

The desktop form test uses a blank in-memory egui/AccessKit surface and
application-local input. Both seats expose the payment and copy-decline
controls, stage two red mana, and submit an independently targeted copy.
Two focused Rust runs reproduce eight Session projections and 18 verified
recordings byte-for-byte across 432 checkpoints. Processes run with the host
display and session sockets unset. Native tests use headless JVMs. Cargo and
Maven take the exclusive Git-common `magic-ai-serial-build.lock`.
[Desktop form test](../../../../crates/mtg-desktop/tests/decision_forms.rs) ·
[Test focus policy](../../../TEST_FOCUS_POLICY.md) ·
[Validation receipt](receipt.json)

## Pinned native comparison

All 16 comparisons match Rust on payment actors, life and damage at payment,
copy controllers and targets, mana spent, and final zones and life. Each
adapter exercises the engine's printed card with scripted choices. The
pinned test inventory found zero XMage references to Chain Lightning.
Forge's nine references are deck inputs in AI deck-plan and rollout tests.
[Comparison](comparison.json) ·
[Forge adapter](../../../../tools/chain-lightning/forge/MagicAiChainLightningTest.java) ·
[XMage adapter](../../../../tools/chain-lightning/xmage/MagicAiChainLightningTest.java) ·
[Reference pins](../../../../data/reference-engines.json)

## Regression checks

The engine, card, policy, and replay suites passed 622 tests. The runner
passed 123 library tests and 59 selected integration tests. The in-memory
desktop form and replay suites passed 37 tests. The 35 Python tests,
selected-pool freeze, 94 archived runtime input hashes, and all 846 generated
C03 files verified. The generated A01 section matches the base bytes.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

## Qualification gates

Both pinned implementations create the copy as part of successful payment.
The post-payment decline has paired Rust Session and desktop-form evidence.
Whole-card qualification still requires independent interaction review
and disposition of that native difference. Live desktop acceptance,
production deck admission, and A01 full-roster matches, sideboarding,
worker parity, and resume equivalence remain open.
[Validation receipt](receipt.json) ·
[A01 acceptance criteria](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the implementation revision in the receipt. The native runner defaults
to pinned sources, an offline Maven cache, and toolchains in the primary
checkout's `.tmp` directory. Set `CHAIN_LIGHTNING_REFERENCE_DEPS` to a
different copy of those dependencies.
[Raw logs, projections and recordings](raw.tar.gz)

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/chain-lightning.XXXXXX")
mkdir "$run/rust" "$run/replays"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
CHAIN_LIGHTNING_PROJECTIONS="$run/rust" CHAIN_LIGHTNING_RECORDINGS="$run/replays" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib chain_lightning
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-desktop --features gui-tests \
  --test decision_forms --test replay
tools/chain-lightning/run-native.sh forge "$run/forge"
tools/chain-lightning/run-native.sh xmage "$run/xmage"
python tools/delver/compare.py fixtures/chain-lightning/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python tools/chain-lightning/audit.py "$run/identity-a01.json"
```
