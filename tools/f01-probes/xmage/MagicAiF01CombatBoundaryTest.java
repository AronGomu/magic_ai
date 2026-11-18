package org.mage.test.magicai;

import mage.MageInt;
import mage.cards.CardImpl;
import mage.cards.CardSetInfo;
import mage.cards.decks.Deck;
import mage.constants.CardType;
import mage.constants.MultiAmountType;
import mage.constants.MultiplayerAttackOption;
import mage.constants.Outcome;
import mage.constants.RangeOfInfluence;
import mage.constants.Rarity;
import mage.game.Game;
import mage.game.TwoPlayerDuel;
import mage.game.mulligan.MulliganType;
import mage.game.permanent.PermanentCard;
import mage.game.turn.CombatDamageStep;
import mage.players.StubPlayer;
import mage.util.MultiAmountMessage;
import org.junit.Test;

import java.util.Collections;
import java.util.List;
import java.util.UUID;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertTrue;

public class MagicAiF01CombatBoundaryTest {
    private static final class Runner extends CardImpl {
        Runner(UUID owner) {
            super(owner, new CardSetInfo("Ridgeglass Runner", "F01", "1", Rarity.COMMON),
                    new CardType[] {CardType.CREATURE}, "{R}");
            power = new MageInt(3);
            toughness = new MageInt(1);
        }

        private Runner(Runner card) {
            super(card);
        }

        @Override
        public Runner copy() {
            return new Runner(this);
        }
    }

    private static final class ProbePlayer extends StubPlayer {
        ProbePlayer(String name) {
            super(name, RangeOfInfluence.ALL);
        }

        @Override
        public List<Integer> getMultiAmountWithIndividualConstraints(Outcome outcome,
                List<MultiAmountMessage> amounts, int min, int max, MultiAmountType type, Game game) {
            throw new AssertionError("Unexpected damage assignment callback");
        }
    }

    @Test
    public void unblockedDamageRunsWithoutAssignmentCallbacks() {
        Game game = new TwoPlayerDuel(MultiplayerAttackOption.LEFT, RangeOfInfluence.ALL,
                MulliganType.LONDON.getMulligan(0), 60, 20, 7);
        StubPlayer one = new ProbePlayer("One");
        StubPlayer two = new ProbePlayer("Two");
        for (StubPlayer player : new StubPlayer[] {one, two}) {
            game.addPlayer(player, new Deck());
            player.init(game);
        }
        one.updateRange(game);
        two.updateRange(game);
        game.getState().setActivePlayerId(one.getId());
        one.setLife(17, game, null);
        two.setLife(19, game, null);
        Runner card = new Runner(one.getId());
        game.loadCards(Collections.singleton(card), one.getId());
        PermanentCard runner = new PermanentCard(card, one.getId(), game);
        game.addPermanent(runner, 0);
        game.getCombat().setAttacker(one.getId());
        game.getCombat().setDefenders(game);
        assertTrue(game.getCombat().addAttackerToCombat(runner.getId(), two.getId(), game));
        game.addPlayerQueryEventListener(event -> {
            throw new AssertionError("Unexpected player query: " + event.getQueryType());
        });
        assertEquals(19, two.getLife());

        // The normal phase scheduler invokes this before granting priority.
        new CombatDamageStep(false).beginStep(game, one.getId());
        assertEquals(16, two.getLife());
        System.out.println("F01 XMage: unblocked 3 damage applied on step entry with no player query");
    }
}
