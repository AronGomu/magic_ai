package org.mage.test.magicai;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.constants.Outcome;
import mage.cards.Cards;
import mage.target.TargetCard;
import mage.abilities.Ability;
import mage.game.Game;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;
import static org.junit.Assert.*;

/** The target is eligible for the optional search; targeting does not exile it. */
public class MagicAiSurgicalOptionalityTest extends CardTestPlayerBase {
    private int optionalChoices;
    private int selection; // 0: none, 1: hidden zones only, 2: every matching card
    private boolean expanded;
    private int hiddenViews;
    private static class ChooseNone extends TestPlayer {
        private final MagicAiSurgicalOptionalityTest trace;
        ChooseNone(String name, mage.constants.RangeOfInfluence range, MagicAiSurgicalOptionalityTest trace) {
            super(new TestComputerPlayer(name, range)); this.trace = trace;
        }
        ChooseNone(ChooseNone other) { super(other); trace = other.trace; }
        @Override public TestPlayer copy() { return new ChooseNone(this); }
        @Override public boolean choose(Outcome outcome, Cards cards, TargetCard target, Ability source, Game game) {
            if (source.getSourceObject(game).getName().equals("Surgical Extraction")) {
                assertEquals(0, target.getMinNumberOfTargets());
                assertTrue(target.getTargets().isEmpty());
                trace.optionalChoices++;
                boolean hidden = target.getZone() == Zone.HAND || target.getZone() == Zone.LIBRARY;
                if (trace.expanded && hidden) {
                    assertTrue("Search exposes nonmatching cards to the searcher",
                            cards.getCards(game).stream().anyMatch(c -> c.getName().equals("Forest")));
                    trace.hiddenViews++;
                }
                if (trace.selection == 2 || (trace.selection == 1 && hidden)) {
                    for (java.util.UUID id : cards) {
                        if (game.getCard(id).getName().equals("Lightning Bolt")) {
                            target.addTarget(id, source, game);
                            assertTrue(target.getTargets().contains(id));
                        }
                    }
                }
                return true;
            }
            return super.choose(outcome, cards, target, source, game);
        }
    }
    @Override protected TestPlayer createNewPlayer(String name, mage.constants.RangeOfInfluence range) {
        return new ChooseNone(name, range, this);
    }
    @Test public void choosingZeroMayLeaveTheTargetInItsGraveyard() {
        runSelection(0, false, false, false);
    }
    @Test public void choosingZeroLeavesAllMatchingCopies() {
        runSelection(0, true, false, false);
    }
    @Test public void choosingHiddenCopiesCanLeaveBothGraveyardCopies() {
        runSelection(1, true, false, false);
    }
    @Test public void choosingAllExilesEveryMatchingCopy() {
        runSelection(2, true, false, false);
    }
    @Test public void ownGraveyardMayBeTargetedAndLeftUnchanged() {
        runSelection(0, true, true, false);
    }
    @Test public void twoLifeCanPayWithoutBlackMana() {
        runSelection(0, true, false, true);
    }
    private void runSelection(int selection, boolean expanded, boolean own, boolean life) {
        this.selection = selection; this.expanded = expanded;
        TestPlayer owner = own ? playerA : playerB;
        removeAllCardsFromLibrary(playerA); removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
        if (!life) addCard(Zone.BATTLEFIELD, playerA, "Swamp");
        addCard(Zone.HAND, playerA, "Surgical Extraction");
        addCard(Zone.GRAVEYARD, owner, "Lightning Bolt", expanded ? 2 : 1);
        if (expanded) {
            addCard(Zone.HAND, owner, "Lightning Bolt");
            addCard(Zone.LIBRARY, owner, "Lightning Bolt");
            addCard(Zone.HAND, owner, "Forest");
            addCard(Zone.LIBRARY, owner, "Forest");
        }
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Surgical Extraction", "Lightning Bolt");
        setChoice(playerA, life ? "Yes" : "No");
        setStrictChooseMode(true); setStopAt(1, PhaseStep.BEGIN_COMBAT); execute();
        assertTrue("Native optional-search choice was observed", optionalChoices > 0);
        if (expanded) assertEquals("Both searched private zones expose their cards", 2, hiddenViews);
        assertExileCount(owner, "Lightning Bolt", selection == 2 ? 4 : selection == 1 ? 2 : 0);
        assertGraveyardCount(owner, "Lightning Bolt", selection == 2 ? 0 : expanded ? 2 : 1);
        if (expanded) {
            assertHandCount(owner, "Lightning Bolt", selection == 0 ? 1 : 0);
            assertLibraryCount(owner, "Lightning Bolt", selection == 0 ? 1 : 0);
            assertHandCount(owner, "Forest", 1);
            assertLibraryCount(owner, "Forest", 1);
        }
        assertLife(playerA, life ? 18 : 20);
        assertGraveyardCount(playerA, "Surgical Extraction", 1);
    }
}
