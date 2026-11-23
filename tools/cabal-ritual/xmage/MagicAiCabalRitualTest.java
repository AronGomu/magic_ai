package org.mage.test.magicai;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import static org.junit.Assert.assertEquals;

@RunWith(Parameterized.class)
public class MagicAiCabalRitualTest extends CardTestPlayerBase {
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private final int seat;
    private final int count;
    private int produced = -1;

    @Parameterized.Parameters(name = "seat={0}, count={1}")
    public static Object[][] cases() {
        return new Object[][] {{0, 6}, {1, 6}, {0, 7}, {1, 7}};
    }

    public MagicAiCabalRitualTest(int seat, int count) {
        this.seat = seat;
        this.count = count;
    }

    @Test
    public void ritual() {
        TestPlayer caster = seat == 0 ? playerA : playerB;
        TestPlayer opponent = seat == 0 ? playerB : playerA;
        activePlayer = caster;
        skipInitShuffling();
        addCard(Zone.HAND, caster, "Cabal Ritual");
        addCard(Zone.BATTLEFIELD, caster, "Swamp");
        addCard(Zone.BATTLEFIELD, caster, "Island");
        addCard(Zone.GRAVEYARD, caster, "Island", count);
        addCard(Zone.GRAVEYARD, opponent, "Forest", 7);
        castSpell(1, MAIN, caster, "Cabal Ritual");
        runCode("ritual uses the stack", 1, MAIN, caster, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            assertEquals(0, player.getManaPool().getBlack());
        });
        waitStackResolved(1, MAIN, caster);
        runCode("resolved Ritual mana", 1, MAIN, caster, (info, player, game) -> {
            produced = player.getManaPool().getBlack();
            assertEquals(count == 7 ? 5 : 3, produced);
            assertEquals(0, player.getManaPool().getBlue());
            assertEquals(0, game.getPlayer(opponent.getId()).getManaPool().getBlack());
        });
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertGraveyardCount(caster, "Cabal Ritual", 1);
        assertEquals(count == 7 ? 5 : 3, produced);
        System.out.printf("CABAL_PROBE seat=%d count=%d produced=%d%n", seat, count, produced);
    }
}
