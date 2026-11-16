# S02 selected Oracle/mechanic/test matrix review

This is a completed **definition and gap inventory review**, not implementation,
passing-test coverage, or whole-card qualification. C03/A01 own that downstream
work. The final 11 provenance-joined variants add Blightsteel Colossus, Cave-In,
Batterskull and the captured 0/0 black Phyrexian Germ definition. Six additional
paragraphs were explicitly inspected: Equip 5, +4/+4 vigilance/lifelink, living
weapon, two damage to each creature/player, trample/infect/indestructible, and
Equipment self-return for 3. Shared alternate-cost and graveyard-replacement
paragraphs already had reviewed exact-text witnesses. The review covers 745 selected Oracle identities and 67 semantic dependency
objects (812 matrix rows), including all faces. Unselected candidate identities
remain in the conservative envelope; they are not mislabeled reviewed release
members.

## What was actually inspected

The implementation agent read the actual pinned Oracle paragraphs, grouped for
inspection into four packets: 700 general-effect paragraphs, 315 keyword/short
effect paragraphs, 144 mana/search/entry paragraphs, and 129 generated/copy/
outside paragraphs. There are 1,294 unique paragraphs, with every use bound to
its Oracle identity, face index and original exact text. Normalizing a source's
own name to `SELF` only shares inspection work; exact text remains in each use
and final matrix ability row. Empty-text basic lands/vanilla/helper definitions
were separately reviewed through types, characteristics and rules, not called
missing Oracle records.

The acknowledged packet is `data/selected-pool/review/oracle-inspection-packet.json`.
`review-manifest.json` lists explicit paragraph IDs under each reviewed family,
the exact packet hash, all selected/dependency IDs, 33 individual exception
reviews and the symbolic-domain decisions. These approvals were written **after
reading the packets**. Lexical categories alone cannot set review status: the
freezer refuses a changed packet/identity set, missing explicit approval, or an
uncovered paragraph. The paragraphs, family assignments and exceptions are
reviewable without trusting a summary count.

A family is a reusable implementation/test prerequisite, not a claim that every
clause is equivalent. Each matrix row preserves every exact Oracle clause and
face, ability form, reviewed families, rule-section hashes, evidence, missing
implementation/test obligations and object prerequisites. Parameters/conditions
are never replaced by a generic family description.

## Family findings and test obligations

- **Definitions and characteristics:** names, costs, color, types/subtypes,
  P/T/loyalty and CDA/layer implications. Basic lands derive mana abilities from
  subtypes; Grist outside the battlefield and Planar Nexus nonbasic land types
  are explicit exceptions. Future tests must check exact identity, face, zone,
  type/color/mana/P-T predicates and stale-source rejection.
- **Costs, permissions and mana:** alternate/additional costs, hybrid/Phyrexian/
  colorless payments, life/sacrifice/exile/discard costs, restrictions on spending,
  cast permissions/expiry, evoke/escape/warp/retrace, impending, kicker and
  reductions/minimums. Trinisphere and type-conditioned uncounterability need
  ordering tests, not a generic mana fixture. Waterbend/exhaust is a cost and
  persistent-use-state requirement; source spending and cast history are explicit.
- **Triggers, activation and linkage:** ordinary/reflexive/delayed triggers,
  intervening conditions, once-per-turn resolution counts, optional costs,
  linked exile/reanimation, loyalty actions and LKI. Test APNAP/event order,
  target timing, source/control changes, simultaneous events and delayed expiry.
- **Zones, library and decisions:** draw/mill/search/reveal/discard, exact target
  predicates and legal-target rechecks, ordered/random placement, modes/divisions,
  ownership and hidden-information choices. These manipulate existing admitted
  objects; a name-based tutor does not manufacture a new card definition.
- **Continuous/replacement/prohibition:** ability loss, animation, types/colors,
  P/T, protection/hexproof, entry replacement, prevention, restrictions and cannot
  overrides. Preserve layer timestamps/dependencies and replacement ordering;
  Veil's player/permanent color restrictions are not generic hexproof coverage.
- **Combat, life, damage and counters:** requirements/restrictions, attack/block
  costs, strike/trample/protection/deathtouch/lifelink, fight/divided damage,
  energy/stun/oil/loyalty counters, damage prevention and SBA/win timing.
- **Generated/copy/faces/outside:** full findings below. All exact source clauses
  and token/helper face definitions were inspected, including generation inside
  dungeon rooms, emblems and tokens; these do not become independently legal
  deck entries.
- **Turn/control/random/game-end:** extra turns, ending/restarting games,
  controlling another player, hidden simultaneous commitments, random choices
  and dice. These require seeded trace and actor/visibility tests downstream.
  Restart/controlled turns are missing mechanics where not established by saved
  evidence, not missing pool identities.

Pinned rule references are validated against the November 6 CR and hashed by
complete section/subsection in the final matrix. Family test obligations are
attached to every applicable exact clause; existing bounded test/review paths and
hashes remain visible. A mechanic absent from current evidence remains an
explicit future `primitive:<family>` prerequisite. Object prerequisites are
`object:<Oracle identity>`. C03 can create/reuse actual tickets; this lane does
not edit CARD/new-mechanic tickets or invent passing coverage.

## Semantic closure decisions

**Unnamed/custom/variable tokens and emblems.** The exact effect plus CR111/114
is the definition. It retains token count, variable X, P/T, colors, types, names,
abilities, tapped/attacking status, duration, and delayed sacrifice/exile. An
inline token named Ajani's Pridemate has that token's printed effect, not the
ordinary card's abilities. Derived quantities are symbolic expressions, not an
attempt to enumerate all future numeric values. Copies/parameters may generate
new instances, never new unbounded playable card definitions. Token/emblem
nested abilities use the same closure rules. Art/helper cards do not override
Oracle effect characteristics.

**Copies.** CR707 operates on admitted cards/spells/abilities or objects generated
from them. Every inspected copy clause supplies its exact exceptions (including
nonlegendary/name/type/P-T/ability differences), target conditions and cleanup.
Spell/ability copies, permanents entering as copies, token copies and copying an
exiled/graveyard card are separate downstream tests. Closing this symbolic domain
does not require importing every global name/printing or infinitely many stacked
copy effects. Morph/manifest/cloak represent existing admitted cards under CR708;
physical reminder cards are presentation metadata. Cloak and Dagger's name is
explicitly not a cloak keyword effect.

**Faces, meld and preparation.** An alternate face/Room/omen/adventure/preparation
spell stays bound to its parent Oracle identity and face index. Meld constituents
and result definitions are captured without automatically admitting a referenced
constituent as a deck member. Prepared-state reset/permissions and exact casting
history are downstream mechanics. A global exact-name namespace is resolved
before face aliases: `Ancestral Recall` imports the banned standalone card,
never the legal prepared creature's Ancestral Recall face. The frozen deck
membership check consequently rejects it. Cast the alternative only through its
legal parent and rules permission.

**Outside game and names/types.** Pinned MTR §3.16 confines tournament outside-game
card choices to the registered sideboard, already in each variant union. Companion
construction and designation need downstream full-deck qualification; bare
sideboard presence is not a designation. No arbitrary collection is added. Names
or creature/land types used as choices/predicates are pinned metadata. Grist,
Planar Nexus, named searches and self-name history do not instantiate all matching
cards. Global naming metadata includes unselected/banned names without granting
playable membership.

**Dungeon domain and exception.** The full pinned bulk was enumerated for actual
Dungeon type lines (not the Dungeon Master planeswalker subtype). It contains
the three ordinary dungeons, Undercity, and Baldur's Gate Wilderness. The first
four are captured/reviewed, including room paths, generated tokens, completion
history and entry restrictions. Baldur's Gate Wilderness is an oversized special
event aid: the [official announcement](https://magic.wizards.com/en/news/announcements/a-new-dungeon-awaits-with-battle-for-baldurs-gate-50th-anniversary-edition)
explicitly prohibits using it elsewhere. Its body/receipt/hash is pinned under
`data/selected-pool/review/sources/`; the exclusion does **not** rely on the
misleading fact that ordinary dungeons also aren't deck-legal cards. A new
Dungeon identity/type in the bulk invalidates the reviewed domain and requires
re-review. This closes a gap a fixed list of three names alone would miss.

**Rules state and non-card choices.** Monarch, initiative, city's blessing,
day/night, speed, poison/rad/energy and prepared state are rules state, not new
playable helper cards. Goblin Game uses simultaneous hidden numeric commitments
for its physical item choices; implementing those choices is a downstream gap,
not a requirement to add non-Magic items to card scope. Karn's restart and
Emrakul/Opposition Agent control preserve admitted object identities and change
turn/decision/visibility authority, not the definition universe. Commander-only
permission text is inert in two-player Legacy.

## Exception review and boundary

The manifest's 33 hashed paragraph exceptions identify their exact source card
names, inspected text and specific disposition/test gap. They include Grist,
Trinisphere, Birthing Ritual, Veil, Kaito, Goblin Game, Invasion Submersible,
Approach, Triumph of Saint Katherine, prepared Ancestral Recall, Planar Nexus,
Cloak and Dagger, Animate Dead, Lich's Relic, Thassa's Oracle, Amped Raptor,
Emrakul's controlled turn/exile permission, Confusion in the Ranks, Mishra meld,
Opposition Agent, Dauthi Voidwalker, Goblin Welder, Karn restart, and the three
new joined identities. Batterskull attaches the new Germ before SBAs, rather than
giving the token the Equipment's characteristics; Blightsteel infect and its
shuffle replacement are distinct from ordinary life damage/dies triggers. Broad family
coverage never erases these exception obligations.

All 812 definition/matrix reviews are complete for inventory purposes. Missing
implementation, missing/applicability-reviewed upstream tests, incomplete native
comparisons and whole-card/deck qualification remain explicit C03/A01 work. No
card becomes implemented or qualified because this matrix is reviewed; conversely
those downstream gaps do not circularly block S02's scope freeze.
