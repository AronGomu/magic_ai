package org.mage.test.magicai;

import com.google.gson.JsonObject;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.stack.StackObject;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.file.Files;
import java.nio.file.Paths;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.Collection;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiCityOfTraitorsTest extends CardTestPlayerBase {
    private static final String CITY = "City of Traitors";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private final int seat;
    private final boolean moon;

    public MagicAiCityOfTraitorsTest(int seat, boolean moon) {
        this.seat = seat;
        this.moon = moon;
    }

    @Parameterized.Parameters(name = "seat={0}, blood moon={1}")
    public static Collection<Object[]> scenarios() {
        return Arrays.asList(new Object[][] {{0, false}, {1, false}, {0, true}, {1, true}});
    }

    @Test
    public void city() throws Exception {
        TestPlayer actor = seat == 0 ? playerA : playerB;
        TestPlayer opponent = seat == 0 ? playerB : playerA;
        activePlayer = actor;
        addCard(Zone.BATTLEFIELD, actor, CITY);
        if (moon) addCard(Zone.BATTLEFIELD, opponent, "Blood Moon");
        addCard(Zone.HAND, actor, "Island");

        JsonObject result = new JsonObject();
        playLand(1, MAIN, actor, "Island");
        runCode("observe City after the land play", 1, MAIN, actor, (info, player, game) -> {
            int triggers = game.getStack().size();
            assertEquals(moon ? 0 : 1, triggers);
            if (!moon) {
                StackObject trigger = game.getStack().peek();
                assertEquals(CITY, game.getCard(trigger.getSourceId()).getName());
                assertEquals(actor.getId(), trigger.getControllerId());
            }
            result.addProperty("triggers", triggers);
        });
        activateManaAbility(1, MAIN, actor, moon ? "{T}: Add {R}" : "{T}: Add {C}{C}");
        runCode("inspect City mana before sacrifice", 1, MAIN, actor, (info, player, game) -> {
            int red = player.getManaPool().getRed();
            int colorless = player.getManaPool().getColorless();
            assertEquals(moon ? 1 : 0, red);
            assertEquals(moon ? 0 : 2, colorless);
            result.addProperty("red", red);
            result.addProperty("colorless", colorless);
        });
        if (!moon) waitStackResolved(1, MAIN, actor);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        boolean sacrificed = currentGame.getPlayer(actor.getId()).getGraveyard().getCards(currentGame)
                .stream().anyMatch(card -> CITY.equals(card.getName()));
        assertEquals(!moon, sacrificed);
        assertTrue(currentGame.getStack().isEmpty());
        result.addProperty("sacrificed", sacrificed);
        Files.write(Paths.get(System.getProperty("magicai.city.output"),
                (moon ? "moon" : "response") + (seat == 0 ? "-One.json" : "-Two.json")),
                result.toString().getBytes(StandardCharsets.UTF_8));
    }
}
