# CARD13 and CARD29 registered development evidence

The [headless Session driver](../../../crates/mtg-runner/examples/q02_torpor_orb.rs)
runs opening-to-finish matches from the
[alternate 60+15 registration](../../../fixtures/matches/featured-izzet-alternate-sideboard.json).
Both registered partitions remain exact. In the suppression branch, seat Two
boards in Drake in the slot previously allocated to Pyrokinesis and retains
Torpor Orb. In the two control branches, seat Two boards in Drake in Orb's
slot, and seat One boards in Abrade in Orb's slot. The original registration
file and the [earlier Orb and Talent evidence](CARD27-CARD29.md) are preserved.

Seat Two submits human decisions through the typed Session API. Seat One
runs the normal bounded bot. An independently stepped seeded game checks the
Session's observations at each decision, including actor-only prompts and
private hands. The cast scripts query the ordinary casting and staged payment
forms. The rejected zero-allocation, stale-revision and wrong-seat cast
submissions preserve both views and the Session revision. The unsuppressed
scripts also reject selecting Drake itself for the exchange.

## Registered checkpoints

Indices are zero-based. Each decision consumes the checkpoint at its index
and produces the following checkpoint.

- **Suppression, seed 21, game 2.** Seat Two pays two blue mana for the
  generic Orb cost at decision 119. Orb resolves as permanent 174 at
  checkpoint 122. Seat Two pays {1}{U} for Drake at decision 174 on turn 7
  in its precombat main. The hand object 164 becomes stack object 194 and
  then battlefield object 195 at checkpoint 177. Under Orb 174, Drake enters
  as a flying 3/3 under its owner's control. Seat One's opposing Dragon's
  Rage Channeler 192 remains in play. The entry produces neither a trigger
  prompt nor a stack item. Seat Two wins the match 2–0.
- **Exchange, seed 13, game 2.** Seat Two casts Drake at decision 438.
  It moves from hand 219 to stack 288 to battlefield 289. The
  optional prompt at checkpoint 441 offers seat One's two Monks. Seat
  Two chooses Monk 242 and trigger 290 resolves at checkpoint 444.
  Drake 289 passes to seat One and Monk 242 passes to seat Two. Each keeps
  its owner, battlefield ID and tapped state. Seat One's bot later uses
  the exchanged Drake to block and deal lethal damage to Otter 199
  at decisions 451 and 455. Seat One wins the match 2–0.
- **Target recheck, seed 248, game 2.** Seat Two casts Drake at decision
  138 in its turn-6 precombat main. Hand 133 becomes stack 186 and
  battlefield 187. Seat Two selects Channeler 178 for trigger 188 at
  decision 142 and casts Lightning Bolt at decision 143. At checkpoint
  146, Channeler is in seat One's graveyard under fresh ID 191. Drake
  is still in play and trigger 188 is still on the stack. With the target
  gone, the trigger resolves at checkpoint 148 and Drake is sacrificed
  under fresh graveyard ID 192. Seat One wins the match 2–0.

Each complete recording passed the standalone `mtg-runner match-verify`
command, which rechecks legal decisions, the seeded random tape and both
observations. The original Orb-only invocation reproduced its historical
recording byte for byte. Reproduce the branches using `q02_torpor_orb RECORDING suppress 21`,
`q02_torpor_orb RECORDING exchange 13` and
`q02_torpor_orb RECORDING recheck 248` with a fresh output path for each.
The [validation receipt](card13-card29-receipt.json) pins the inputs,
executables, recordings and verifier logs. The run held the Git-common
serial BUILD lock and used an isolated Cargo target directory. All play
was through the headless Session and CLI with desktop connection variables
unset and no desktop input.

## Pinned native comparison

All eleven fresh Rust control replays verified and matched both native
projections. The existing control comparator validates the XMage and Forge receipts,
including the pinned revisions, case inputs, adapter sources, JUnit reports,
logs and outputs. The bounded projection covers after-entry and final state,
owners/controllers and nonempty target callbacks, including optional decline.
The same authored cases exercise own- and opposing-Orb suppression, removal
before and after entry, source loss, target loss and countering the trigger.
The registered trajectories have their own Rust decision replays. Full
native registered play, native object IDs and empty-candidate prompt timing
remain outside the controlled projection.

The original XML results and their exact scope remain in the
[Q01 Drake audit](../q01/CARDS.md#card13--gilded-drake) and the
[Q01 Orb audit](../q01/CARDS.md#card29--torpor-orb). The comparison uses the
project's authored adapters and never modifies the original inputs or results.

## Remaining qualification gates

Drake has a normal creature cast for {1}{U}, flying and an entry trigger.
The trigger permits zero or one opposing creature target and has no
activation, mode, alternative payment or fixed turn duration. Successful
exchange preserves the battlefield identities and owners. The resulting
control changes have no printed expiry. Orb has a normal {2} artifact cast
and an event-time static ability with no target, activation, mode,
alternative payment or fixed turn duration.

- CARD13 still needs the opposite human seat and an actual bot Drake cast
  and choice, a flying-specific combat check, stolen Cutter attachment/readiness
  and bounce/re-entry, copied and changed sources, control restrictions,
  protection/hexproof, and applicable replacement and simultaneous events.
- CARD29 still needs opposite-seat cast and bot witnesses, a mixed move with
  Orb departure and creature entry, continuous type/ability changes, the
  death/persist and one-or-more/intervening-if watcher cases, and the native
  order, copied-entrant and token checkpoints identified in the earlier
  evidence.
- Both cards still need applicable upstream original translations or reviewed
  dispositions, current-source native decisions for the registered sequences,
  production catalog and Session/worker parity, independent review, and the
  qualified campaign and isolated real-client acceptance. The M09 disabled
  Drake copy/exchange original retains its historical disposition.

No catalog or whole-card promotion is recorded.
