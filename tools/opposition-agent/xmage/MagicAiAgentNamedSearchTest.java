package org.mage.test.magicai;

import mage.abilities.Ability;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.target.TargetCard;
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.util.UUID;

public class MagicAiAgentNamedSearchTest extends CardTestPlayerBase {
    private int callbacks;

    private class TracePlayer extends TestPlayer {
        TracePlayer(String name, RangeOfInfluence range) {
            super(new TestComputerPlayer(name, range));
        }

        TracePlayer(TracePlayer other) {
            super(other);
        }

        @Override public TestPlayer copy() {
            return new TracePlayer(this);
        }

        @Override public boolean choose(Outcome outcome, Cards cards, TargetCard target,
                Ability source, Game game) {
            if (!"Surgical Extraction".equals(source.getSourceObject(game).getName())) {
                return super.choose(outcome, cards, target, source, game);
            }
            callbacks++;
            System.out.println("AGENT_PROBE choice " + target.getZone() + " " + getName());
            if (target.getZone() != Zone.HAND) {
                for (UUID id : cards) {
                    if ("Lightning Bolt".equals(game.getCard(id).getName())) {
                        target.addTarget(id, source, game);
                        break;
                    }
                }
            }
            return true;
        }

        @Override public boolean chooseUse(Outcome outcome, String message, String secondMessage,
                String trueText, String falseText, Ability source, Game game) {
            if ("Continue".equals(trueText) && "Wait".equals(falseText)) {
                System.out.println("AGENT_PROBE control " + getName());
                return true;
            }
            return super.chooseUse(outcome, message, secondMessage, trueText, falseText, source, game);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new TracePlayer(name, range);
    }

    @Test public void ownLibraryAlongsideHandAndGraveyard() {
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
        addCard(Zone.BATTLEFIELD, playerB, "Opposition Agent");
        addCard(Zone.BATTLEFIELD, playerA, "Swamp");
        addCard(Zone.HAND, playerA, "Surgical Extraction");
        addCard(Zone.HAND, playerA, "Lightning Bolt");
        addCard(Zone.GRAVEYARD, playerA, "Lightning Bolt");
        addCard(Zone.LIBRARY, playerA, "Lightning Bolt");
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.LIBRARY, playerA, "Island");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Surgical Extraction", "Lightning Bolt");
        setChoice(playerA, "No");
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        System.out.println("AGENT_PROBE callbacks " + callbacks);
        assertExileCount(playerA, "Lightning Bolt", 2);
        assertHandCount(playerA, "Lightning Bolt", 1);
        assertGraveyardCount(playerA, "Lightning Bolt", 0);
        assertLibraryCount(playerA, "Lightning Bolt", 0);
        assertLibraryCount(playerA, "Forest", 1);
        assertLibraryCount(playerA, "Island", 1);
    }
}
