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
public class MagicAiDarkRitualTest extends CardTestPlayerBase {
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private final int seat;
    private final boolean countered;
    private int produced = -1;

    @Parameterized.Parameters(name = "seat={0}, countered={1}")
    public static Object[][] cases() {
        return new Object[][] {{0, false}, {1, false}, {0, true}, {1, true}};
    }

    public MagicAiDarkRitualTest(int seat, boolean countered) {
        this.seat = seat;
        this.countered = countered;
    }

    @Test
    public void ritual() {
        TestPlayer caster = seat == 0 ? playerA : playerB;
        TestPlayer opponent = seat == 0 ? playerB : playerA;
        activePlayer = caster;
        skipInitShuffling();
        addCard(Zone.HAND, caster, "Dark Ritual");
        addCard(Zone.HAND, caster, "Nethergoyf");
        addCard(Zone.HAND, opponent, "Counterspell");
        addCard(Zone.BATTLEFIELD, caster, "Swamp");
        addCard(Zone.BATTLEFIELD, opponent, "Island", 2);
        castSpell(1, MAIN, caster, "Dark Ritual");
        runCode("ritual uses the stack", 1, MAIN, caster, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            assertEquals(0, player.getManaPool().getBlack());
        });
        if (countered) {
            castSpell(1, MAIN, opponent, "Counterspell", "Dark Ritual", "Dark Ritual");
        }
        waitStackResolved(1, MAIN, caster);
        runCode("resolved Ritual mana", 1, MAIN, caster, (info, player, game) -> {
            produced = player.getManaPool().getBlack();
            assertEquals(countered ? 0 : 3, produced);
        });
        if (!countered) {
            castSpell(1, MAIN, caster, "Nethergoyf");
            runCode("Nethergoyf uses one black mana", 1, MAIN, caster, (info, player, game) -> {
                assertEquals(2, player.getManaPool().getBlack());
            });
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertGraveyardCount(caster, "Dark Ritual", 1);
        assertPermanentCount(caster, "Nethergoyf", countered ? 0 : 1);
        assertEquals(0, currentGame.getPlayer(caster.getId()).getManaPool().getBlack());
        if (countered) {
            assertGraveyardCount(opponent, "Counterspell", 1);
        }
        assertEquals(countered ? 0 : 3, produced);
        System.out.printf("RITUAL_PROBE seat=%d countered=%s produced=%d%n", seat, countered, produced);
    }
}
