# Lightning Bolt and Unholy Heat qualification slice

CARD17 and CARD30 retain bounded evidence. Both use their existing registered
instant definitions and pay one red mana. Alternate costs, modes, activations,
and duration are nonapplicable to their printed spell abilities.

## Source and inputs

- Local main `25ea5409d45327e890d9591eeee4a7424c79dad8`, `crates` tree
  `49095f4f7f8c075f5a72ede60a2520c4033bd712`. Changes in this lane are
  project-original tests, fixture data and evidence. Production rules, card
  registration, shared qualification gates and historic receipts are unchanged.
- Rust 1.99.1, locked and offline, rules recording schema 59. Engine source
  `8512b2b16320515758433a509b80ebedfcd48a47833b82fd21bed4afddca8749`,
  registered definition content
  `524f2fd79c3dfb23fd2a4d1379b58694015f4b1e3f29e17b390607e63cdeda99`.
  `Cargo.lock` SHA-256
  `bf03abd458cbb0aa783a0857e77c0fa8edf2fe994c63efbe60485f850a56a82f`.
- Pinned Oracle snapshot SHA-256
  `1fa0d3e98e6b43c6de68c05cbc440a95a64b0ea7b36373b167c8793a97f85c00`.
  Rules snapshot SHA-256
  `524f5195a1e5f54bb13c735edf399ac717a4458e2713f398d1a3e6877186b829`.
  Lightning Bolt is `4457ed35-7c10-48c8-9776-456485fdf070`. Unholy Heat is
  `b23cba46-6ed2-442d-bc39-7c4933f6b083`. Frozen definition bindings and
  original obligations remain in the [CARD17](../../tickets/parallel-implementation/card17-qualify-lightning-bolt-for-the-featured-izzet-matchup.md)
  and [CARD30](../../tickets/parallel-implementation/card30-qualify-unholy-heat-for-the-featured-izzet-matchup.md)
  tickets.
- The development Session used the registered 60+15 pools and stock plans
  in the [featured input](../../fixtures/matches/featured-izzet-mirror.json)
  with seed 7. Input SHA-256
  `ebd89fe57b7a2181aa68626935cdaed3545c78928281492382c2c85a86820690`.
- [Shared resolution fixtures](../../fixtures/card17-card30/resolution.json)
  SHA-256 `12b54b12d939b2b02a32eeb418e379bc6b0c6b4b92ca8b570d94345f3819f30b`.
  Jace and Belenon reuse the M03A Rust definitions, with no loyalty activation
  or back-face resolution in this slice. Ambush Viper, Elite Vanguard, Silver
  Knight and the response definitions are bounded off-mirror companions. In
  these fixtures Unsummon always bounces an opposing creature, so the existing
  conditional-draw bounce primitive performs only the bounce. Brave the
  Elements affects the defender's white creatures in XMage. The Rust fixture
  uses the existing controller-wide grant and also covers the defender's lands,
  which neither tested spell can target.

## Compared boundaries

| Boundary | Witness |
| --- | --- |
| Announcement | Bolt offers both players, a legal creature, a planeswalker and a battle. Heat offers the creature and planeswalker. Neither offers the land, the noncreature artifact or the creature with protection from red. |
| Bolted destinations | Opponent life 20→17, lethal Viper and Jace, Belenon defense 5→2. Giant Growth raises Viper's current toughness to four and the Bolt leaves three damage marked. |
| Target identity | Unsummon leaves the original target in hand at the damage spell's resolution. Flash recast returns the same physical card with a new battlefield identity before the damage spell resolves. Both spells leave the returned creature undamaged. |
| Current protection | Brave the Elements grants red or blue protection above the damage spell. Red preserves Elite Vanguard and blue allows lethal damage. |
| Finite prevention | Mending Hands prevents Bolt's three damage and four of a delirious Heat's six. Craw Wurm survives with zero and two damage respectively. |
| Heat threshold | The three-type graveyard includes a duplicate sorcery and no instant. The resolving Heat stays on the stack during its count, so Jace retains one loyalty. Four types kill Jace. Bauble's sacrifice supplies the fourth type above Heat. Surgical Extraction removes the sole artifact above Heat and Jace survives. |

The ordered trace compares cast candidates, stack depth, tapped red source,
life, both graveyards, target zone, original-object identity, marked damage,
current toughness, loyalty and defense. XMage records the cast target from the
native stack. Seat One is native, with the authored Rust scenarios repeated
under both seat orientations. The normalized private hand locator is used only
for differential inspection of the known bounced card.

The Rust suite checks pooled and staged target-list parity and equal post-cast
views. Invalid targets, a duplicated mana source, the wrong actor and an
invalid payment preserve the snapshot, random consumption and eventual replay
bytes. Generalist casts on the opposing turn from both seats with the same
permitted observation, decision and work budget under hidden-card
perturbations. An off-mirror walker-only probe records the existing
Generalist pass with Heat in hand and a legal Jace target in the cast menu.
The development Session uses typed target and payment queries,
rejects stale revisions and opponent queries, and compares both permitted
perspectives and the complete recorded decisions with the seeded bot match.
The offscreen form exercises Bolt selecting a battle and Heat selecting a
planeswalker, preserves each target across staging, and submits the exact
funded action.

## Retained evidence and open work

[M03A](../m03-validation.json) supplies the earlier paid XMage/Forge domain
comparison. [M04 source qualities](../m04/source-qualities-receipt.json),
[M05 source-aware prevention](../m05/receipt.json),
[M05 finite damage](../m05/finite-damage-receipt.json), and
[M06 finalization](../m06-finalization/receipt.json) retain their original
source pins and broader primitive scope. The current Rust suites also cover
Channeler surveil keep/mill, Stifle, the opponent's graveyard and an exiled
target. The fixed Heat self-play regression from `fa0cb0f8` keeps its staged
cast witness.

CARD17 still needs the registered Cutter/prowess toughness continuations,
full lethal Siege defeat/back-face comparison on current source and
simultaneous loss/draw-boundary disposition. CARD30 still needs native
Channeler, fetchland and Talent threshold continuations and remaining
characteristic/replacement combinations. The Q01 Heat candidate
`MtgjsonDeckImportTest.testImport_Commander` is import-only and provides no
cast or damage witness. Bolt's Q01 native original receipts retain their exact
scope. The wider literal-name candidate inventory still needs applicability
review. Fresh Forge continuations, native second-seat coverage, qualified
client/worker play and independent whole-card review remain open.

## Native execution

[XMage adapter](../../tools/card17-card30/MagicAiRedDamageTest.java) SHA-256
`bcb53f48bfdc34089c2cc9bd36104cc55d2a26990f6a85c3663d032f96e31095`.
XMage `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8` was built from a fresh
archive with a separate offline Maven cache and test home. Archive SHA-256
`f0b5b20347efafac1d92ead3274e32fd0d72c0d12f4b4675f5a103887379e53d`.
The 42,479 archived regular files all matched their input content after run
three. Apache Maven 3.9.11 and OpenJDK 27 reported **19 tests passed** with
zero failures, errors or skips. All 19 candidate sets and 87 ordered state
checkpoints matched Rust in both orientations. [Retained native traces](../../fixtures/card17-card30/xmage-traces.json)
SHA-256 `8be4e55a0eb19f9dd332ef88e888ae2ea75d9ac2a4f5fa74204b1f460e696c51`.
Surefire XML SHA-256 `c59533e741d2934496ba95f583de10274d5921646f0d6663653181f09ed3461d`.
Maven log SHA-256 `446f43bae9005a7ed0f2824851be4b19da096abd3722b1d11ff6825944181de7`.

The initial native attempt had four harness failures involving flash timing,
the Bauble activation label and the Extraction choice. Its archive check
compared extraction metadata and also exited nonzero. The second had three
harness failures involving flash timing and the Extraction choice. Run three
queued the flash cast at defender priority after bounce resolution, supplied
the named Extraction selection and verified archive bytes. Earlier attempt
logs remain in the local artifact directory.

Run the [native command](../../tools/card17-card30/run-xmage.sh) from this
checkout with a fresh output path, then compare its generated
`xmage-traces.json` with the retained fixture.

```sh
tools/card17-card30/run-xmage.sh /absolute/fresh-output
cmp /absolute/fresh-output/xmage-traces.json fixtures/card17-card30/xmage-traces.json
```

## Runtime execution

The featured development match produced the following funded human
announcements. Each run used the other seat's actual Generalist decisions.
Human/bot provenance and game names remain in the exported recordings.
Comparison to bot-only replay normalizes those two metadata fields.

| Human seat | Lightning Bolt | Unholy Heat |
| --- | ---: | ---: |
| One | 3 | 2 |
| Two | 2 | 2 |

The shared Git common-directory `magic-ai-serial-build.lock` serialized
Maven, Cargo and all native/runtime test processes. The test environment
removed the host display, Wayland, Xauthority, D-Bus and runtime sockets.
The GUI-form check used an egui offscreen harness and application-local
AccessKit events. No native window, host workspace switch, focus change or
global input was used. Manual client acceptance remains open.

```sh
build_lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
flock -x "$build_lock" cargo test --locked --offline -j 1 -p mtg-runner --test red_damage -- --nocapture
flock -x "$build_lock" cargo test --locked --offline -j 1 -p mtg-desktop --features gui-tests --test red_damage_forms -- --nocapture
flock -x "$build_lock" cargo test --locked --offline -j 1 -p mtg-cards --test m03_damage --test unholy_heat
flock -x "$build_lock" cargo test --locked --offline -j 1 -p mtg-replay --test m03_damage
flock -x "$build_lock" cargo test --locked --offline -j 1 -p mtg-runner --test self_play
```

| Suite | Passed | Failed / ignored |
| --- | ---: | ---: |
| Runner `red_damage` | 3 | 0 / 0 |
| Offscreen desktop `red_damage_forms` | 1 | 0 / 0 |
| Cards `m03_damage` | 1 | 0 / 0 |
| Cards `unholy_heat` | 6 | 0 / 0 |
| Replay `m03_damage` | 1 | 0 / 0 |
| Runner `self_play` | 27 | 0 / 0 |

The runner test executable SHA-256 was
`bc16d92eac6a7ee40e6bbc59b34f48f5b88eb3d069ec1da758d61a6838ea3fe7`.
The desktop form test executable SHA-256 was
`b6a25c422fb8a1250411bd14f666ca8cfc3689769bd139dd8316964fd969d838`.

The early Rust attempts exposed fixture harness requirements. The scenario
needs schema 5 and an asserted checkpoint. Complete bot-only record comparison
needs to normalize the Session game names in addition to source provenance.
The first offscreen test used damage-only creature fixtures, which fail
ordinary turn setup. The second reused a form across payment drafts.
The passing form test uses normal creature definitions and mirrors the
client's fresh form for each changed payment prompt. Both harness failures
are retained in the local logs.

## Generalist planeswalker targeting follow-up

Merge `9f69f53f` closes the covered Heat policy gap. The Generalist uses
current actor-visible characteristics to consider opposing planeswalkers
and selects from the engine's legal target prompt. The both-seat replay
test exercised staged red mana and a legal Heat cast against an opposing
planeswalker. A policy regression confirmed that a friendly-only target
is declined. The merged branch passed both removal-policy tests, the
staged Heat replay test, and the existing staged Abrade test headlessly.

Local log: `artifacts/heat-planeswalker-integration-rbDLQu/test.log`.
SHA-256 `34c30664b854139bbdb3e0f8980dea99e4555e38d2ac795f0360b0c95c1b004d`.
The native and whole-card acceptance gaps above still apply.
