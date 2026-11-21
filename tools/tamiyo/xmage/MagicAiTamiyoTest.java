package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.players.Player;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collection;
import java.util.List;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiTamiyoTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String FRONT = "Tamiyo, Inquisitive Student";
    private static final String BACK = "Tamiyo, Seasoned Scholar";
    private static final String CLUE = "Clue Token";
    private static final String VANGUARD = "Elite Vanguard";
    private static final String CENTAUR = "Centaur Courser";
    private static final String GREEN = "Veil of Summer";
    private static final String BOLT = "Lightning Bolt";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final PhaseStep COMBAT = PhaseStep.BEGIN_COMBAT;

    @Parameterized.Parameters(name = "{0}-{1}")
    public static Collection<Object[]> windows() throws Exception {
        byte[] bytes = Files.readAllBytes(Paths.get(System.getProperty("magicai.tamiyo.input")));
        String[] windows = JSON.fromJson(new String(bytes, StandardCharsets.UTF_8), String[].class);
        List<Object[]> rows = new ArrayList<>();
        for (String window : windows) {
            for (String seat : Arrays.asList("One", "Two")) {
                rows.add(new Object[] {window, seat});
            }
        }
        return rows;
    }

    private final String window;
    private final String seat;
    private final JsonObject result = new JsonObject();

    public MagicAiTamiyoTest(String window, String seat) {
        this.window = window;
        this.seat = seat;
    }

    private static long count(Game game, Player player, String name) {
        return game.getBattlefield().getAllActivePermanents().stream()
                .filter(card -> card.getName().equals(name) && card.getControllerId().equals(player.getId()))
                .count();
    }

    private static Permanent permanent(Game game, String name) {
        return game.getBattlefield().getAllActivePermanents().stream()
                .filter(card -> card.getName().equals(name)).findFirst().get();
    }

    private static int loyalty(Game game) {
        return permanent(game, BACK).getCounters(game).getCount(CounterType.LOYALTY);
    }

    private void attackAndDraw(TestPlayer actor, TestPlayer opponent) {
        addCard(Zone.BATTLEFIELD, opponent, CENTAUR);
        runCode("Two cards drawn", 1, COMBAT, actor, (info, player, game) ->
                result.addProperty("after_two_front", count(game, player, FRONT)));
        attack(1, actor, FRONT, opponent);
        runCode("Clue after attack trigger", 1, PhaseStep.END_COMBAT, actor, (info, player, game) ->
                result.addProperty("after_attack_clues", count(game, player, CLUE)));
        activateAbility(1, PhaseStep.POSTCOMBAT_MAIN, actor, "{2}, Sacrifice");
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        result.addProperty("after_payment_clues", count(currentGame, actor, CLUE));
        result.addProperty("after_draw_hand", actor.getHand().size());
        result.addProperty("after_draw_front", count(currentGame, actor, FRONT));
        result.addProperty("after_draw_loyalty", loyalty(currentGame));
    }

    private void plusTwo(TestPlayer actor, TestPlayer opponent) {
        addCard(Zone.BATTLEFIELD, opponent, VANGUARD);
        addCard(Zone.BATTLEFIELD, opponent, CENTAUR);
        runCode("Loyalty after +2", 3, COMBAT, actor, (info, player, game) ->
                result.addProperty("after_payment_loyalty", loyalty(game)));
        attack(4, opponent, VANGUARD, BACK);
        attack(4, opponent, CENTAUR, actor);
        setChoice(actor, "Until");
        runCode("Power after attack triggers", 4, PhaseStep.DECLARE_BLOCKERS, opponent,
                (info, player, game) -> result.add("after_triggers_power", JSON.toJsonTree(Arrays.asList(
                        permanent(game, VANGUARD).getPower().getValue(),
                        permanent(game, CENTAUR).getPower().getValue()))));
        setStopAt(4, PhaseStep.END_COMBAT);
        execute();
        result.addProperty("after_combat_life", actor.getLife());
        result.addProperty("after_combat_loyalty", loyalty(currentGame));
    }

    private void minusThree(TestPlayer actor, TestPlayer opponent, boolean green) {
        String target = green ? GREEN : BOLT;
        addCard(Zone.GRAVEYARD, actor, target);
        addCard(Zone.GRAVEYARD, actor, "Grizzly Bears");
        addCard(Zone.GRAVEYARD, opponent, "Ponder");
        if (green) {
            addCard(Zone.HAND, actor, BOLT);
        }
        activateAbility(5, MAIN, actor, "-3");
        addTarget(actor, target);
        if (green) {
            setChoice(actor, "Red");
            waitStackResolved(5, MAIN, actor);
            castSpell(5, MAIN, actor, BOLT, opponent);
        }
        setStopAt(5, COMBAT);
        execute();
        result.addProperty("after_payment_loyalty", loyalty(currentGame));
        result.addProperty("after_resolution_returned", actor.getHand().getCards(currentGame).stream()
                .map(Card::getName).anyMatch(target::equals));
        result.addProperty("after_resolution_opponent_life", opponent.getLife());
    }

    private void minusSeven(TestPlayer actor) {
        activateAbility(5, MAIN, actor, "+2");
        activateAbility(7, MAIN, actor, "+2");
        int[] priorHandSize = new int[1];
        runCode("Library and hand before -7", 9, MAIN, actor, (info, player, game) -> {
            result.addProperty("before_library", player.getLibrary().size());
            priorHandSize[0] = player.getHand().size();
        });
        activateAbility(9, MAIN, actor, "-7");
        runCode("Hand after -7", 9, COMBAT, actor, (info, player, game) ->
                result.addProperty("drawn", player.getHand().size() - priorHandSize[0]));
        setStopAt(10, PhaseStep.UPKEEP);
        execute();
        assertEmblemCount(actor, 1);
        assertEmblemCount(actor == playerA ? playerB : playerA, 0);
        result.addProperty("emblem", true);
        result.addProperty("after_library", actor.getLibrary().size());
        result.addProperty("hand_after_cleanup", actor.getHand().size());
        result.addProperty("loyalty", loyalty(currentGame));
    }

    @Test
    public void tamiyo() throws Exception {
        boolean early = window.equals("attack_and_third_draw");
        TestPlayer actor = seat.equals("One") ? playerA : playerB;
        TestPlayer opponent = actor == playerA ? playerB : playerA;
        activePlayer = actor;
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(actor);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, actor, "Forest", 17);
        addCard(Zone.LIBRARY, opponent, "Plains", 8);
        addCard(Zone.BATTLEFIELD, actor, FRONT);
        addCard(Zone.BATTLEFIELD, actor, "Island", 5);
        addCard(Zone.HAND, actor, "Divination");
        castSpell(early ? 1 : 3, MAIN, actor, "Divination");
        if (!early) {
            waitStackResolved(3, MAIN, actor);
            activateAbility(3, MAIN, actor, "+2");
        }

        switch (window) {
            case "attack_and_third_draw": attackAndDraw(actor, opponent); break;
            case "plus_two": plusTwo(actor, opponent); break;
            case "minus_three_green": minusThree(actor, opponent, true); break;
            case "minus_three_other": minusThree(actor, opponent, false); break;
            case "minus_seven": minusSeven(actor); break;
            default: throw new AssertionError(window);
        }
        assertTrue(result.size() >= 3);
        Files.write(Paths.get(System.getProperty("magicai.tamiyo.output"), window + "-" + seat + ".json"),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
