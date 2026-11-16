# R02 — controlled Bloodstained Mire / Thundering Falls

Status: implementation prepared; **acceptance incomplete**, blocked on M01's
exclusive native BUILD slot. No Cargo, rustc, Maven or Qt command was run. No
engine, catalogue, policy, desktop, shared seal or CARD ticket was changed.

## Selected Q01 gap

Q01 CARD02 explicitly lists shared Java differential comparison as unverified;
its required interaction includes Mire fetching Falls through its Mountain type,
paid costs before responses, tapped entry and subsequent surveil. CARD28 requires
the private keep/mill decision after entry. Existing `fetchThenSurveil` uses
Scalding Tarn, and the fetch family uses Flooded Strand/Tundra. Neither is
name-specific Mire qualification. R01's Surgical/Supplier/Dauthi adjudications
are not repeated or reclassified here.

Two exact-input schema-5 fixtures, `mireFallsKeep` and `mireFallsMill`, start with
Mire on One's battlefield and ordered library Falls, Bolt, Island, Mountain.
One activates Mire, both pass, One selects Falls, both pass again, then One
keeps or mills the Island. Five starting objects; both players start at 20 life.
The random tape `[0,0]` controls Fisher–Yates bounded draws for three remaining
cards. XMage searches a deterministic seed that emits those two draws and asserts
the before/after orders. Forge's existing shuffle hook returns the same exact
card collection in Island/Mountain/Bolt order. These are controlled outcomes,
not a claim that seeds or random algorithms are equal across engines.

## Substantive shared projection

- After activation (Rust checkpoint 1): One at 19, Mire sacrificed, no Falls on
  battlefield, four library cards and the fetch on stack; search has not occurred.
- Actual search callback (checkpoint 3): One, candidates **Mountain and Falls**,
  selected Falls. Island and Bolt are excluded despite being in the searched
  library. Both Java adapters assert actual native candidates.
- After fetch resolution / before surveil (checkpoint 4): Mire in graveyard,
  Falls tapped on battlefield, three library cards, one pending entry trigger.
  The native callbacks must not yet have performed surveil.
- Actual surveil request (checkpoint 6): One privately sees Island. Final state
  (checkpoint 7) distinguishes keep from mill, with full selected public objects,
  life, hand, tapped state, stack and library sizes in both branches.

Exact library order is asserted within native shuffle hooks. Rust's shared
projection compares the actual post-shuffle top from the surveil prompt, **not
unobservable remaining library order inferred from totals**. Priority-option
sets, both-perspective privacy leakage checks, fail-to-find, search restrictions,
response/removal/counter branches and whole-card equivalence remain unqualified.
No substitution of another fetchland or final-total-only agreement is accepted.

## Retained provenance and originals

`data/r02/originals/manifest.json` pins original revision, source path, source
SHA-256, discovered test methods, pending disposition and disabled annotations.
Original source and licenses are retained adjacent to it. XMage SurveilTest's
seven original methods exercise keep/mill/order with companion cards;
YasharnImplacableEarthTest exercises payment restrictions (including Flooded
Strand). Forge FlatMonteCarloGraveyardLandsTest contains the fetch-land keep-rule
original, alongside AI/companion tests. The wrapper runs these entire original
classes unchanged, recording each JUnit method as passed, failed or skipped.
None has been executed in this checkout; **pending is not passed**. They are
mechanic/AI evidence, not equivalent translations of the five-object fixtures.
No literal Mire/Falls original test was found in the inspected pinned test paths.
The retained class list is bounded discovery, not an exhaustive absence proof.

References remain pristine at RESUME pins: XMage
`688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`, Forge
`75a77f431f84c32dda05c43a44980acbaef872f0`; no R01 correction patch is needed
for this interaction. New source snapshots use read-only `git archive` from
historical `.tmp`; compilation, when granted, uses a ticket-local cache copy.

## Evidence in this checkout

- `artifacts/r02-rust/accepted-frozen/`: two eight-checkpoint recordings, exact
  replay logs, normalized projections and runner/input/tool hashes. Copied runner
  SHA-256 `cb6cf578cc88a13aa145f1373d57be6e5b4c22e479f3c85e991d5430eb5b867c`
  matches the preserved devour binary manifest. This is schema-41 historical
  engine evidence, **not a build from current HEAD**.
- `artifacts/r02-validation/first/`: nine passing focused Python tests, explicit
  rejection of a tampered checkpoint by real frozen Rust replay, commands and
  frozen binary identity check. Synthetic receipt tests are unit tests, never
  native execution evidence.
- `artifacts/r02-native/ready/`: latest pristine source archives, exact adapter
  installation, source inventories, fixture copies and preparation receipt.
  Source preparation only; no Java results or JUnit passes claimed.
- `artifacts/r02-native/{prepared,final}/`: superseded preparation receipts
  preserved. `prepared` predates the XMage library-target overload correction;
  both predate the final original runner/input binding. They are stale by design.
- `artifacts/r02-rust/{first,second,third,fourth,final}/`: retained attempts.
  Second/third failed fixture comparison because Rust serializes absent optional
  fields as null. The final tool normalizes only those documented optional
  assertion/opening defaults; decisions, setup and random tape remain exact.

Artifacts are ignored by git; preserve these directories alongside the commit.
`r02.validate` rejects stale input/tool receipts, changed binaries/recordings,
replay failures, native evidence omissions, skipped cases, changed sources and
any intermediate/choice/final mismatch. It deliberately never marks acceptance
complete: current-source Rust and originals are separate outstanding gates.

## Commands after BUILD grant

Use fresh absolute paths; preparation/recording/run outputs refuse overwrite.
`--build-slot-granted` is an explicit operator acknowledgement, not a lock or
permission grant. Run every native command serially, only once the owner grants
BUILD. The prepared source trees must still pass their inventories.

```sh
python3 tools/prepare_r02_native.py prepare "$PWD/artifacts/r02-native/new"
python3 tools/prepare_r02_native.py run "$PWD/artifacts/r02-native/new" xmage first --build-slot-granted
python3 tools/prepare_r02_native.py run "$PWD/artifacts/r02-native/new" forge first --build-slot-granted
python3 tools/run_r02_originals.py "$PWD/artifacts/r02-native/new" "$PWD/artifacts/r02-originals/first" --build-slot-granted
python3 tools/r02.py record /absolute/current-source-frozen-runner "$PWD/artifacts/r02-rust/current"
python3 tools/r02.py validate "$PWD/artifacts/r02-rust/current" "$PWD/artifacts/r02-native/new/runs/xmage/first" "$PWD/artifacts/r02-native/new/runs/forge/first"
python3 -m unittest discover -s tools -p test_r02.py
```

A current-source runner build needs the integrator's identity/provenance receipt;
this lane intentionally does not reuse R01's hardcoded integrated engine hash or
claim a historical binary has the current source identity. Native compile errors,
original failures/skips and projection disagreements must retain their outputs
and be resolved before checking the remaining ticket acceptance boxes.

## Family followups (not acceptance transfers)

- [CARD02 Mire](../../tickets/parallel-implementation/card02-qualify-bloodstained-mire-for-the-featured-izzet-matchup.md): fail-to-find with candidates, one-life loss, responses, restrictions and independent complete name qualification.
- [CARD28 Falls](../../tickets/parallel-implementation/card28-qualify-thundering-falls-for-the-featured-izzet-matchup.md): source removed, Consign, Torpor Orb, mana and Daze interactions, privacy and family entry boundaries.
- [CARD09 Strand](../../tickets/parallel-implementation/card09-qualify-flooded-strand-for-the-featured-izzet-matchup.md), [CARD19 Misty](../../tickets/parallel-implementation/card19-qualify-misty-rainforest-for-the-featured-izzet-matchup.md), [CARD21 Delta](../../tickets/parallel-implementation/card21-qualify-polluted-delta-for-the-featured-izzet-matchup.md), [CARD26 Tarn](../../tickets/parallel-implementation/card26-qualify-scalding-tarn-for-the-featured-izzet-matchup.md): reuse tooling patterns, but retain each printed subtype predicate, actual candidates, randomness and name-specific evidence; Mire results do not qualify them.
