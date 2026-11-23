package forge.ai.simulation;

import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.card.CounterEnumType;
import forge.game.phase.PhaseType;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.util.HashSet;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiLilianasDefeatTest extends AITest {
    private static final String DEFEAT = "Liliana's Defeat";
    private static final String WALKER = "Liliana Vess";
    private static final String CREATURE = "Orcish Bowmasters";

    @DataProvider
    public Object[][] cases() {
        return new Object[][] {{0, WALKER}, {1, WALKER}, {0, CREATURE}, {1, CREATURE}};
    }

    @Test(dataProvider = "cases")
    public void defeat(int seat, String targetName) {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        var walker = addCard(WALKER, opponent);
        walker.setCounters(CounterEnumType.LOYALTY, 5);
        var creature = addCard(CREATURE, opponent);
        addCard("Delver of Secrets", opponent);
        var black = addCard("Swamp", caster);
        var blue = addCard("Island", caster);
        var card = addCardToZone(DEFEAT, caster, ZoneType.Hand);
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getPhaseHandler().setPriority(caster);
        var target = targetName.equals(WALKER) ? walker : creature;
        var spell = card.getFirstSpellAbility();
        spell.setActivatingPlayer(caster);
        var candidates = game.getCardsIn(ZoneType.Battlefield).stream()
                .filter(spell::canTarget).map(permanent -> permanent.getName()).sorted().toList();
        assertEquals(candidates, List.of(WALKER, CREATURE));
        assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, spell, announced -> {
            assertTrue(announced.canTarget(target));
            announced.getTargets().add(target);
        }));
        assertTrue(black.isTapped());
        assertFalse(blue.isTapped());
        assertEquals(game.getStack().size(), 1);
        game.getStack().resolveStack();
        game.getAction().checkStateEffects(false, new HashSet<>());
        assertTrue(game.getCardState(target).isInZone(ZoneType.Graveyard));
        assertTrue(game.getCardState(card).isInZone(ZoneType.Graveyard));
        assertEquals(caster.getLife(), 20);
        assertEquals(opponent.getLife(), target == walker ? 17 : 20);
        System.out.printf("DEFEAT_PROBE seat=%d target=%s candidates=%s life=%d,%d%n",
                seat, targetName, candidates, caster.getLife(), opponent.getLife());
    }
}
