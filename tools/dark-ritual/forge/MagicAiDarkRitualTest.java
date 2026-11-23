package forge.ai.simulation;

import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.card.MagicColor;
import forge.game.phase.PhaseType;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import static org.testng.Assert.*;

public class MagicAiDarkRitualTest extends AITest {
    @DataProvider
    public Object[][] cases() {
        return new Object[][] {{0, false}, {1, false}, {0, true}, {1, true}};
    }

    @Test(dataProvider = "cases")
    public void ritual(int seat, boolean countered) {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        game.getPhaseHandler().setPriority(caster);
        addCard("Swamp", caster);
        addCard("Island", opponent);
        addCard("Island", opponent);
        var ritual = addCardToZone("Dark Ritual", caster, ZoneType.Hand);
        var counter = addCardToZone("Counterspell", opponent, ZoneType.Hand);
        var goyf = addCardToZone("Nethergoyf", caster, ZoneType.Hand);
        var spell = ritual.getFirstSpellAbility();
        spell.setActivatingPlayer(caster);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, spell, ignored -> {}));
        assertEquals(game.getStack().size(), 1);
        assertTrue(caster.getManaPool().isEmpty());
        if (countered) {
            game.getPhaseHandler().setPriority(opponent);
            var target = game.getStack().peekAbility();
            var response = counter.getFirstSpellAbility();
            response.setActivatingPlayer(opponent);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(opponent, response, announced -> {
                assertTrue(announced.canTarget(target));
                announced.getTargets().add(target);
            }));
        }
        game.getStack().resolveStack();
        assertTrue(game.getStack().isEmpty());
        assertTrue(game.getCardState(ritual).isInZone(ZoneType.Graveyard));
        int produced = caster.getManaPool().getAmountOfColor(MagicColor.BLACK);
        assertEquals(produced, countered ? 0 : 3);
        if (!countered) {
            game.getPhaseHandler().setPriority(caster);
            var followUp = goyf.getFirstSpellAbility();
            followUp.setActivatingPlayer(caster);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, followUp, ignored -> {}));
            assertEquals(caster.getManaPool().getAmountOfColor(MagicColor.BLACK), 2);
            game.getStack().resolveStack();
            assertTrue(game.getCardState(goyf).isInZone(ZoneType.Battlefield));
        }
        assertTrue(game.getPhaseHandler().devAdvanceToPhase(PhaseType.COMBAT_BEGIN, null));
        assertTrue(caster.getManaPool().isEmpty());
        System.out.printf("RITUAL_PROBE seat=%d countered=%s produced=%d%n", seat, countered, produced);
    }
}
