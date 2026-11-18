# Q02 Consign to Memory and Pyrokinesis

The shared Session records use ordinary casts, priority passes, mana abilities,
copy choices and bot actions from explicitly prepared game states. Rejected
announcements, wrong-seat queries and stale submissions preserve the Session
frame and the full engine snapshot. The exported recordings finish through
ordinary play. Re-execution checks the complete recording, including both
permitted observations and intermediate resolution prompts. The test additions
reuse the [Q02 Session harness](../../../crates/mtg-runner/src/session/q02_counter_tests.rs),
[M07 staged funding](../../m07/targeted-bot-receipt.json) and
[M09 stack copying](../../m09/STACK_COPY.md). Their setups and the Cinder Echo
adjunct are project-authored and use no external game assets.

The native fixtures use the independently pinned card implementations.
Oracle, definitions and upstream source links are in
[Q01 CARD05](../q01/CARDS.md#card05--consign-to-memory) and
[Q01 CARD25](../q01/CARDS.md#card25--pyrokinesis). This receipt advances the two
development evidence rows. Whole-card qualification and M3 remain pending.

## Consign to Memory

- Seat One and Seat Two each preview {U} plus two replicate payments using
  staged Island and Mountain activations. The cast prompt offers a live
  colorless Bauble spell and Channeler's triggered ability. It excludes the
  sacrificed Bauble's ordinary activation. Submitting the activation target
  or an underfunded cast rolls back the entire payment transaction.
- The first copy uses the bot's Channeler choice. The second keeps the
  announcement's Bauble target, with its own stack identity and its own
  revision. Old or illegal choices cannot commit the next copy. The copies
  counter different stack entries, the physical original reaches the
  graveyard after its target disappears, and the ordinary activation is left
  available to resolve. The next real instant still triggers Cutter as the
  second spell of the turn.
- In a separate response, opposing Consign counters the replicate trigger
  while the blue original remains. In the Force of Will branch, the original
  leaves before its replicate resolves. The surviving ability still offers
  both copies from the captured announcement. The copies resolve
  independently against the Bauble spell and Channeler trigger.
- The card has a targeted instant and a paid triggered copy instruction.
  Printed modes, alternatives, activated abilities and fixed duration do
  not apply.

Open CARD05 gates include native comparison of the new staged Session
sequence and its rejected choices, ordinary witness coverage of the
remaining fetch/Karakas/Class/equip exclusions alongside Wasteland and
Bauble evidence, live color/redirection and applicable protection cases,
and joined Channeler/prowess/flurry/Class points. Existing M09 bounded
card, spell and ability copy coverage remains in scope. Granted or multiple
replicate abilities, nonmana replicate and any applicable unimplemented
permanent-spell or face interactions still require evidence or reviewed
disposition.

XMage's fresh Scepter suite ran all nine originals. Its printed replicate,
Chalice, simultaneous-copy and twice-granted-replicate cases remain
native-only at this checkpoint. The other Scepter originals cover imprint,
declining a cast or unrelated copied spells and remain candidate mechanic
evidence. Forge's counter-copy strategy original tests choosing an
uncovered opposing spell. Its Stiflenought strategy tests exercise a
different deck's mulligan, casting and holding heuristics. The Vial charge
counter method is inapplicable to CARD05. The Consign cases in that class
are four separate methods that test zero, one and two repetitions and
avoid paying for a friendly spell. These upstream strategy runs retain
their native scope.

## Pyrokinesis

- With both cost paths visible, the tests use staged {4}{R}{R} or exile a
  red Cutter card from hand. A blue Ponder and Pyrokinesis itself cannot pay
  the alternative cost. The pitch path taps no sources, and the mana path
  retains Cutter. Both paths cast at instant speed on the opponent's turn.
- Pyrokinesis accepts an empty division with or without creature candidates.
  A bot spends the pitch card on a legal two-creature lethal split. The
  Session rejects duplicate targets, zero shares, an incomplete total, a
  land and underfunded mana. When Bolt removes one target in response, the
  survivor receives the announced three damage.
- The M09 consumer test uses project-authored Cinder Echo to copy the real
  pitched Pyrokinesis. The copy starts with the original slots and cost
  choice, rejects the departed target as a newly chosen target and rejects
  duplicates and a missing slot. Keeping the departed one-damage slot and
  changing the three-damage slot deals three to the new creature while the
  original retains its own allocation. A targetless original creates a
  targetless copy without opening a retarget prompt.
- The alternative cost is a red **card in hand**. Talent's red/blue Otter
  token and Cutter's white Monk token cannot be pitched. Color alone cannot
  put either token in the hand-card candidate set. This corrects the
  shorthand in the historical Q01 required-check text without modifying
  that frozen artifact. Printed modes, activations, cast triggers and
  fixed duration do not apply.

Open CARD25 gates include native comparison of the new funding and copied
division sequences, additional legal-choice and source-quality comparisons
for protection, hexproof, shroud, Ward and retargeting, and prevention,
redirection and pitched-card exile replacement continuations where
applicable. Simultaneous deaths retain their M05 and replay witnesses.
Lifelink, damage-source properties and damage-trigger attribution still
need reviewed consumer evidence. Q01 found no literal-name native original
for Pyrokinesis. XMage's seven ignored
`DamageMultiLifelinkTriggerTest` methods remain separate mechanic candidates
covering mixed player and creature recipients, division and source
attribution. They remain disabled at the pin and carry no pass credit.

## Shared qualification gates

The stock mirror and the previously recorded alternate sideboard input both
finished and passed independent match replay. Seat Two cast Consign with
staged {U} and zero replicate payments at decision 341 of stock game 2.
Seat Two pitched a red card to assign all four Pyrokinesis damage to one
creature at decision 254 of alternate game 2. Both are development witnesses
from the unchanged registered pools.

The normal Session and headless AccessKit form evidence leaves P03 real-client
manual acceptance, broader worker and native decision parity, independent
card-local review and production catalog admission open. Both registered
60+15 pools and the stock plan remain unchanged. Q02 still requires the
qualified campaign and replayed sideboard decisions. Existing artifacts
and qualification statuses remain in place.

The [validation receipt](card05-card25-receipt.json) binds the tested source,
reference revisions, runner, recording and command hashes. Test processes
ran without inherited display sockets or host input. AccessKit events were
applied within the in-process egui harness. See the
[test focus policy](../../TEST_FOCUS_POLICY.md).

The serial BUILD lock is `magic-ai-serial-build.lock` in the common Git
directory. The initial shared-target attempt is retained. Its two existing
counterspell tests passed when the full runner suite rebuilt in an isolated
target. The primary pass ran 64 Rust tests, including 11 in-process desktop
form tests. Strict Clippy and formatting passed. Eleven new Session
recordings verified in-process, and the runner CLI independently verified
the nine that use the stock scenario definitions.

Current Rust projections match both pinned native engines for all eight
replicate and eleven divided scenarios. The fresh headless XMage and Forge
runs reproduced the retained projections for those inputs. The raw XMage
`consignOriginalGone` exile-container differences remain at
`/after_copies/players/0/exile` and `/players/0/exile`. The authoritative
zone projection matches. The comparison command accepts the built runner,
the root holding historical native artifacts and a fresh output directory.
[Comparison tool](../../../tools/compare_q02_replicate_divided.py)

## Merged verification

The first integration run on `3d2c187f` reused the shared Cargo target and
failed the two counter-policy regressions with behavior from before their
fixes. A fresh, isolated Cargo target on the same commit passed all eleven
Q02 counter, replicate and divided-damage Session tests, all three Orb and
Talent tests, and runner test-target Clippy with warnings denied. Both runs
were headless under the serial BUILD lock. The local logs are
`artifacts/q02-joined-session-rEAyEP/test.log` and
`artifacts/q02-joined-isolated-3LEksj/test.log`.
