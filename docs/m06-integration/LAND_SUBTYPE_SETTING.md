# M06 land subtype setting

This slice starts from `268fedca`, which includes the featured fetch integration and Island/Mountain qualification evidence. It follows the land-specific gap in the [basic lands report](../basic-lands/REPORT.md) and the [M06 ticket](../../tickets/parallel-implementation/m06-complete-characteristic-and-control-layer-dependencies.md). The checked-in [rules pin](../../data/rules/manifest.json) covers CR 205.3i, 305.6–.8, 400.7, 613.1d, 613.7–.8 and 614.12.

`Change::SetBasicLandTypes` sets one or more basic land subtypes in layer 4. It removes the existing land subtypes and the rules-text and copiable abilities, preserving other subtype families, card types and supertypes. The resulting land types supply intrinsic tap abilities before layer 6. The ordinary additive subtype operation retains text and other subtypes. All-ability loss can remove the new mana abilities independently of the subtype setting. When the effect ends, evaluation from the original characteristics restores the applicable text and mana.

`Selection::NonbasicLands` selects battlefield lands by their current Land card type and Basic supertype. Supported layer 4 dependencies include an effect changing this set or removing a static source's ability before it starts. Independent setters on the same land use timestamps. Targeted instances retain their duration and object identity through the existing continuous-effect runtime. The priority menu and staged payment use the same current mana validator as direct activation. Daze and fetch use the current land subtype predicate, and Price and Wasteland use the current nonbasic predicate.

## Project-authored validation

- **Basalt Shroud** resolves above a paid Scalding Tarn activation. Another Tarn and Wasteland lose their printed activations and gain red mana. An authored land with a two-mana tap-and-sacrifice ability produces one red without the sacrifice or damage. The stacked fetch retains its private library candidates and ordinary shuffle, rejects a wrong subtype and gives the chosen Tide Vault a fresh identity. While the Shroud is present, the Vault enters untapped and its entry trigger is suppressed. Destroying the Shroud restores blue mana, the Daze Island candidate and the printed fetch/Wasteland activations.
- **Clay Cut** and **Bog Cut** exercise two setters, two basic land types, a later additive Forest and layer 6 loss followed by an independent keyword grant. The converted basic stays Basic and the converted nonbasic stays eligible for Wasteland and Price. A staged Price cast spends newly available red mana and resolves for the expected counts. Cleanup restores the prior setter and mana. Daze pays its alternate cost with the restored Island and its fresh hand identity has its printed subtypes.
- **Old Causeway** supplies an older layer 4 static effect. The newer Shroud removes its source ability before it starts. A later spell giving a creature the Land type changes the Shroud's affected set, so it applies to the new land and replaces Desert while preserving the Golem subtype and creature/artifact types. The older independent Flying grant survives setting. Removing the Shroud restores the Causeway effect and the creature's printed Haste.

The [three cases](../../crates/mtg-replay/tests/m06_land_subtypes.rs) use ordinary casts, activations, prompts and resolution choices. Illegal choices leave snapshots unchanged. Rules replay compares both seats at every checkpoint, verifies JSON-round-tripped definitions and schema-59 recordings, and rejects a tampered observation. The first fixture build found a trigger payload type error. The next run exposed a missing deterministic fetch shuffle outcome. Both were fixed in the authored fixture.

## Build and test environment

Rust and Cargo 1.99.1 used the worktree-local `target` and the common Git lock at `/home/aron/Projects/Magic_AI/.git/magic-ai-serial-build.lock`. The validation process unset `DISPLAY`, `WAYLAND_DISPLAY`, `WAYLAND_SOCKET`, `XAUTHORITY`, `DBUS_SESSION_BUS_ADDRESS` and `XDG_RUNTIME_DIR`. The tests used engine actions in process. No host display, input device or workspace was used. The development and test profiles used debug level 0 with incremental compilation disabled.

The following commands ran under the exclusive lock. The formatting check covered the six edited Rust files with `skip_children=true`.

```sh
cargo test --locked --offline --no-fail-fast -p mtg-core -p mtg-cards -p mtg-policy -p mtg-replay -p mtg-runner
cargo clippy --locked --offline -p mtg-core -p mtg-cards -p mtg-policy -p mtg-replay -p mtg-runner --all-targets -- -D warnings
cargo build --locked --offline --workspace
```

The formatting check and default workspace build passed. The broad test run had 677 passes and no failures in completed targets. Completed coverage includes all core, cards, policy and replay targets, the three subtype-setting cases, the five basic-land cases including both Session seats, and featured fetch. The optional sweep stopped during the unrelated M02 Session test (exit 143). Strict all-targets Clippy stopped on the pre-existing `clone_on_copy` lint in `mtg-runner/tests/self_play.rs:623` (exit 101).

The final locked checks passed. They covered strict Clippy for the libraries and the new fixture, plus 10 runner regressions for R02, Price, mana and M07.

```sh
cargo clippy --locked --offline -p mtg-core -p mtg-cards -p mtg-policy -p mtg-replay -p mtg-runner --lib -- -D warnings
cargo clippy --locked --offline -p mtg-replay --test m06_land_subtypes -- -D warnings
cargo test --locked --offline -p mtg-runner --test r02 --test price --test mana --test m07_workflows
```

| Local evidence | SHA-256 |
| --- | --- |
| Subtype-setting test binary | `09cce3e345d892dfeb50c2b641cc8e7a1843a879ad0afefebc9e2ac6b813d61d` |
| Runner build | `c9a3db9f6f133ca66cb8c88b2021352b7d0d61744c00d0e410b5a7d1322b6420` |
| Broad run log | `410d63fc83cc2f2cbcce3aac072ec644c8bac75d07973e98ee715b2b0789b6eb` |
| Related runner run log | `d7c2d93a968bda028161f805efd799047bb58d1b7f3c0c31433a359c0d66ecf7` |
| Release probe log | `cac814bf045372ce37629d190d497b051686ca58afb9f0d66e604e646e32c31d` |

All build and test commands for this worktree exited before the final ownership probe on 2026-11-18 at 16:39:15 UTC. A second nonblocking acquisition failed while the worktree held the lock, confirming exclusivity. After release, `flock -n` returned 1 because PID 829806 in the peer worktree `t3-c95a3f57-93da92f1a20737e8` owned the lock. `lslocks` and the holder's process working directory confirmed that this worktree had neither a holder nor a waiter. The lock file stays shared.

## Remaining gates

- An independent native comparison still needs matching subtype-setting scripts and pinned XMage/Forge runs for overwrite/addition, dependency and timestamp order, ability restoration, and fetch-entry replacement. The retained Blood Moon methods in the basic lands report are companion evidence.
- The new subtype-setting scenarios are exercised through ordinary `Game` and rules replay, including the public priority, target, mana and resolution query routes used by Session. A subtype-setting development Session match and its live form round trips remain unmeasured. The existing basic-land Session evidence covers the unchanged shared API.
- Wider M06 work retains the [remaining matrix](REPORT.md#remaining-matrix--not-full-closure), including simultaneous timestamp choice/APNAP, general layer 1/7a and text effects, broader predicates/dependencies and mixed lifecycle cases, arbitrary granted or prohibited abilities, and a prompt contract for simultaneous distinct nonstandard mana abilities. Production Oracle registration and whole-card, deck and release qualification remain separate gates. Historical fixtures, catalogue rows and receipts are preserved.

## Pinned comparison follow-up

See [the native subtype-setting validation](LAND_SUBTYPE_NATIVE.md) for the comparison and the current disposition of the native gate above.
