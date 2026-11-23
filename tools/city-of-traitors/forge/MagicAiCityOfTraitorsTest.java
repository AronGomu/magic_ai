package forge.ai.simulation;

import com.google.gson.JsonObject;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.card.MagicColor;
import forge.card.mana.ManaAtom;
import forge.game.phase.PhaseType;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;

import static org.testng.Assert.*;

public class MagicAiCityOfTraitorsTest extends AITest {
    private static final String CITY = "City of Traitors";

    @DataProvider
    public Object[][] scenarios() {
        return new Object[][] {{0, false}, {1, false}, {0, true}, {1, true}};
    }

    @Test(dataProvider = "scenarios")
    public void city(int seat, boolean moon) throws Exception {
        var game = initAndCreateGame();
        var actor = game.getPlayers().get(seat);
        var opponent = game.getPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, actor);
        game.getPhaseHandler().setPriority(actor);
        var city = addCard(CITY, actor);
        if (moon) addCard("Blood Moon", opponent);
        var land = addCardToZone("Island", actor, ZoneType.Hand);
        game.getAction().checkStateEffects(false);
        assertNotNull(actor.playLand(land, null));
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();

        int triggers = game.getStack().size();
        assertEquals(triggers, moon ? 0 : 1);
        if (!moon) {
            var trigger = game.getStack().peekAbility();
            assertTrue(trigger.isTrigger());
            assertEquals(trigger.getHostCard().getName(), CITY);
            assertSame(trigger.getActivatingPlayer(), actor);
        }
        var mana = city.getManaAbilities().stream().map(sa -> sa.copy(actor))
                .filter(SpellAbility::canPlay).findFirst().orElseThrow();
        assertTrue(ComputerUtil.playNoStack(actor, mana, game, false));
        int red = actor.getManaPool().getAmountOfColor(MagicColor.RED);
        int colorless = actor.getManaPool().getAmountOfColor((byte) ManaAtom.COLORLESS);
        assertEquals(red, moon ? 1 : 0);
        assertEquals(colorless, moon ? 0 : 2);
        if (!moon) game.getStack().resolveStack();
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
        boolean sacrificed = actor.getCardsIn(ZoneType.Graveyard).stream().anyMatch(c -> CITY.equals(c.getName()));
        assertEquals(sacrificed, !moon);
        assertTrue(game.getStack().isEmpty());

        var result = new JsonObject();
        result.addProperty("triggers", triggers);
        result.addProperty("red", red);
        result.addProperty("colorless", colorless);
        result.addProperty("sacrificed", sacrificed);
        Files.writeString(Path.of(System.getProperty("magicai.city.output"),
                (moon ? "moon" : "response") + (seat == 0 ? "-One.json" : "-Two.json")), result.toString());
    }
}
