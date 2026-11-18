package org.mage.test.magicai;

import com.google.gson.Gson;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import mage.players.ManaPool;
import mage.players.Player;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;

import static org.junit.Assert.*;

public class MagicAiBasicLandPlayTest extends CardTestPlayerBase {
    @Test
    public void island() throws Exception {
        check("Island", "U");
    }

    @Test
    public void mountain() throws Exception {
        check("Mountain", "R");
    }

    private void check(String name, String color) throws Exception {
        PhaseStep main = PhaseStep.PRECOMBAT_MAIN;
        addCard(Zone.HAND, playerA, name, 2);
        addCard(Zone.HAND, playerB, name);
        boolean[] checks = new boolean[5];
        int[] counts = new int[2];

        playLand(1, main, playerA, name);
        runCode("land play limits", 1, main, playerA, (info, player, game) -> {
            Player opponent = game.getPlayer(playerB.getId());
            Card opposingLand = opponent.getHand().getCards(game).stream()
                    .filter(card -> name.equals(card.getName())).findFirst().orElseThrow(() -> new AssertionError(name));
            Card second = player.getHand().getCards(game).stream()
                    .filter(card -> name.equals(card.getName())).findFirst().orElseThrow(() -> new AssertionError(name));
            Permanent land = game.getBattlefield().getAllActivePermanents(player.getId()).stream()
                    .filter(card -> name.equals(card.getName())).findFirst().orElseThrow(() -> new AssertionError(name));
            checks[0] = !opponent.playLand(opposingLand, game, false);
            checks[1] = !player.playLand(second, game, false);
            checks[2] = !land.isTapped();
            assertTrue(checks[0]);
            assertTrue(checks[1]);
            assertTrue(checks[2]);
            assertEquals(0, game.getStack().size());
        });

        activateManaAbility(1, main, playerA, "{T}: Add {" + color + "}");
        runCode("stackless mana", 1, main, playerA, (info, player, game) -> {
            Permanent land = game.getBattlefield().getAllActivePermanents(player.getId()).stream()
                    .filter(card -> name.equals(card.getName())).findFirst().orElseThrow(() -> new AssertionError(name));
            checks[3] = land.isTapped();
            counts[0] = game.getStack().size();
            ManaPool pool = player.getManaPool();
            counts[1] = color.equals("U") ? pool.getBlue() : pool.getRed();
            assertTrue(checks[3]);
            assertEquals(0, counts[0]);
            assertEquals(1, counts[1]);
        });
        runCode("pool at beginning of combat", 1, PhaseStep.BEGIN_COMBAT, playerA, (info, player, game) -> {
            checks[4] = player.getManaPool().isEmpty();
            assertTrue(checks[4]);
        });
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        Object[] projection = new Object[] {checks[0], checks[1], checks[2], checks[3],
                counts[0], counts[1], checks[4]};
        assertTrue(checks[3]);
        assertTrue(checks[4]);
        Files.write(Paths.get(System.getProperty("magicai.output"), name + ".json"),
                new Gson().toJson(projection).getBytes(StandardCharsets.UTF_8));
    }
}
