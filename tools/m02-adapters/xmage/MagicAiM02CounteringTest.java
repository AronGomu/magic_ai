package org.mage.test.magicai;

import mage.abilities.effects.common.CantBeCounteredControlledEffect;
import mage.constants.*;
import mage.filter.StaticFilters;
import mage.game.Game;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

/** Authored component probe; not a Veil cast or Loxodon original translation.
 * Preparation only: not compiled or executed. Native trace comparison pending.
 */
public class MagicAiM02CounteringTest extends CardTestPlayerBase {
    private boolean protect, grantBeforeCast, granted;

    private void capture(Game game) {
        if (!protect || granted || game.isSimulation()
                || game.getTurnNum() != 1
                || game.getTurnStepType() != PhaseStep.PRECOMBAT_MAIN) return;
        if (!grantBeforeCast && (game.getStack().size() != 1
                || !game.getStack().getFirst().getName().equals("Lightning Bolt"))) return;
        // Native CR 611.2c rule-changing effect. No draw, color history, or hexproof.
        mage.cards.Card source = game.getPlayer(playerA.getId()).getHand().getCards(game)
                .stream().filter(c -> c.getName().equals("Giant Growth")).findFirst().orElseThrow();
        mage.abilities.Ability context = source.getSpellAbility().copy();
        context.setControllerId(playerA.getId());
        game.addEffect(new CantBeCounteredControlledEffect(
                StaticFilters.FILTER_SPELL, Duration.EndOfTurn), context);
        game.applyEffects();
        granted = true;
    }
    private static class Scripted extends TestPlayer {
        private final MagicAiM02CounteringTest probe;
        Scripted(String name, RangeOfInfluence range, MagicAiM02CounteringTest probe) {
            super(new org.mage.test.player.TestComputerPlayer(name, range)); this.probe = probe;
        }
        Scripted(Scripted other) { super(other); probe = other.probe; }
        @Override public TestPlayer copy() { return new Scripted(this); }
        @Override public boolean priority(Game game) {
            probe.capture(game); boolean result = super.priority(game); probe.capture(game); return result;
        }
    }
    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Scripted(name, range, this);
    }
    private void scenario(boolean protectedSpell, boolean beforeCast) {
        protect = protectedSpell; grantBeforeCast = beforeCast;
        addCard(Zone.HAND, playerA, "Giant Growth");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.HAND, playerA, "Lightning Bolt");
        addCard(Zone.BATTLEFIELD, playerB, "Island", 2);
        addCard(Zone.HAND, playerB, "Counterspell");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning Bolt", playerB);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Counterspell", "Lightning Bolt", "Lightning Bolt");
        setStrictChooseMode(true); setStopAt(1, PhaseStep.BEGIN_COMBAT); execute();
        org.junit.Assert.assertEquals(protect, granted);
        assertLife(playerA, 20); assertLife(playerB, protect ? 17 : 20);
        assertGraveyardCount(playerA, "Lightning Bolt", 1);
        assertGraveyardCount(playerB, "Counterspell", 1);
    }
    @Test public void existingSpell() { scenario(true, false); }
    @Test public void futureSpell() { scenario(true, true); }
    @Test public void ordinaryCounter() { scenario(false, false); }
}
