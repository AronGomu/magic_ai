# Stern Scolding

The registered instant costs one blue mana. The engine checks the current
power and toughness of the targeted creature spell at announcement and
resolution. Either stat at most two makes it eligible. The check uses
the spell's live face and characteristic-defining stats, and the usual
countering rules apply. The Generalist uses the same criterion against
public stack characteristics when considering funding.

The Session cases cast from both seats. They cover 2/4 and 4/2 targets,
atomic rejection of a 3/3 spell and a battlefield creature, and a
creature spell that grows from 2/2 to 3/3 when its controller sacrifices
Mishra's Bauble in response. Eight strict recordings verify both observers'
views and the resulting zones.

```sh
mkdir -p artifacts/stern-scolding-replays
STERN_SCOLDING_EVIDENCE_DIR="$PWD/artifacts/stern-scolding-replays" \
  flock "$(git rev-parse --git-common-dir)/magic-ai-serial-build.lock" \
  cargo test --locked --offline -p mtg-runner --lib stern_scolding
```

The source audit finds 171 of 745 selected identities defined and 357 of
1,595 variants with complete definitions. Three variants that previously
needed both Stern Scolding and Ashiok, Dream Render now need only Ashiok.
The frozen admission inventory still records zero accepted variants.

The Rust, audit, and Clippy logs and replay artifacts are in
`artifacts/stern-scolding-PHS2Ka`. Pinned Forge and XMage comparisons,
desktop acceptance, independent review, admission, and campaign
qualification remain open.

The 4/2 branch now submits the staged cast through the ordinary
Generalist in both seats. The Session asserts the exact one-blue-mana
transaction and verifies that its decision is preserved in replay.
The 2/4 branch still exercises human submission. Both tests and all
eight strict recordings passed after the funding planner update.
Evidence is under `artifacts/stern-scolding-generalist-VpgOkZ`.

## Original and desktop evidence

Pinned XMage passed the unchanged
`PrototypeTest.testStackToughnessPrototyped`. The test counters Blitz
Automaton cast for its prototype cost as a 3/2, although the normal
spell is a 6/4. The exact Rust translation still requires Prototype
casting and the prototype characteristics on the stack. The native
result and source checksums are under
`artifacts/stern-scolding-original-LfAM3f`.

The desktop form test selects a fixture-local 4/2 creature spell in both
seats, excludes a battlefield Delver from the target menu, and carries
the selected stack identity into the payment query. The engine applies
the resulting cast using blue mana in the pool. All 71 decision-form
tests passed. The in-memory egui harness used app-local AccessKit events
with display and compositor environment variables unset. Logs are under
`artifacts/stern-scolding-form-J5w8Ep`.

These runs cover one native original and the offscreen form.
Paired native comparisons, live installed-client acceptance,
independent review, and production qualification remain open.
