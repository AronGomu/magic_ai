package forge.ai.simulation;

import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.card.MagicColor;
import forge.game.phase.PhaseType;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import static org.testng.Assert.*;

public class MagicAiCabalRitualTest extends AITest {
    @DataProvider
    public Object[][] cases() {
        return new Object[][] {{0, 6}, {1, 6}, {0, 7}, {1, 7}};
    }

    @Test(dataProvider = "cases")
    public void ritual(int seat, int count) {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        game.getPhaseHandler().setPriority(caster);
        addCard("Swamp", caster);
        addCard("Island", caster);
        for (int i = 0; i < count; i++) addCardToZone("Island", caster, ZoneType.Graveyard);
        for (int i = 0; i < 7; i++) addCardToZone("Forest", opponent, ZoneType.Graveyard);
        var ritual = addCardToZone("Cabal Ritual", caster, ZoneType.Hand);
        var spell = ritual.getFirstSpellAbility();
        spell.setActivatingPlayer(caster);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, spell, ignored -> {}));
        assertEquals(game.getStack().size(), 1);
        assertTrue(caster.getManaPool().isEmpty());
        game.getStack().resolveStack();
        assertTrue(game.getStack().isEmpty());
        assertTrue(game.getCardState(ritual).isInZone(ZoneType.Graveyard));
        int produced = caster.getManaPool().getAmountOfColor(MagicColor.BLACK);
        assertEquals(produced, count == 7 ? 5 : 3);
        assertEquals(caster.getManaPool().totalMana(), produced);
        assertTrue(opponent.getManaPool().isEmpty());
        System.out.printf("CABAL_PROBE seat=%d count=%d produced=%d%n", seat, count, produced);
    }
}
