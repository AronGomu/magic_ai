package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.keyword.DeathtouchAbility;
import mage.abilities.keyword.LifelinkAbility;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.StackAbility;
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
import java.util.List;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

/** Strict native attack, block and trigger choices with observations between stack steps. */
@RunWith(Parameterized.class)
public class MagicAiBarrowgoyfTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.barrowgoyf.";
    private static final String BARROW = "Barrowgoyf";

    private final JsonObject window;
    private final int seat;

    public MagicAiBarrowgoyfTest(String name, JsonObject window, int seat) {
        this.window = window;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{0}, seat={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))),
                StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(input).getAsJsonArray().forEach(window -> {
            JsonObject row = window.getAsJsonObject();
            for (int i = 0; i < 2; i++) rows.add(new Object[]{row.get("name").getAsString(), row, i});
        });
        return rows;
    }

    private static JsonObject state(Game game, TestPlayer a, TestPlayer b) {
        List<Player> players = Arrays.asList(game.getPlayer(a.getId()), game.getPlayer(b.getId()));
        Permanent barrow = game.getBattlefield().getAllActivePermanents().stream()
                .filter(c -> c.getControllerId().equals(a.getId()) && c.getName().equals(BARROW))
                .findFirst().orElse(null);
        JsonObject row = new JsonObject();
        row.add("stats", JSON.toJsonTree(barrow == null ? null
                : Arrays.asList(barrow.getPower().getValue(), barrow.getToughness().getValue())));
        row.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).collect(Collectors.toList())));
        row.add("library_sizes", JSON.toJsonTree(players.stream()
                .map(p -> p.getLibrary().size()).collect(Collectors.toList())));
        row.add("graveyards", JSON.toJsonTree(players.stream().map(p -> p.getGraveyard().getCards(game)
                .stream().map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        row.add("exile", JSON.toJsonTree(players.stream().map(p -> game.getExile().getCardsOwned(game, p.getId())
                .stream().map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        row.add("own_hand", JSON.toJsonTree(players.get(0).getHand().getCards(game)
                .stream().map(Card::getName).sorted().collect(Collectors.toList())));
        row.addProperty("stack", game.getStack().size());
        return row;
    }

    @Test
    public void barrowgoyf() throws Exception {
        TestPlayer a = seat == 0 ? playerA : playerB;
        TestPlayer b = seat == 0 ? playerB : playerA;
        activePlayer = a;
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.BATTLEFIELD, a, BARROW);
        addCard(Zone.GRAVEYARD, a, "Lotus Petal");
        addCard(Zone.EXILED, a, "Delver of Secrets");
        addCard(Zone.LIBRARY, b, "Island");
        addCard(Zone.HAND, b, "Lightning Bolt");
        window.getAsJsonArray("opponent_graveyard").forEach(c ->
                addCard(Zone.GRAVEYARD, b, c.getAsString()));
        if (window.has("opponent_permanent")) {
            addCard(Zone.BATTLEFIELD, b, window.get("opponent_permanent").getAsString());
        }
        JsonArray library = window.getAsJsonArray("library");
        for (int i = library.size() - 1; i >= 0; i--) {
            addCard(Zone.LIBRARY, a, library.get(i).getAsString());
        }
        JsonObject trace = new JsonObject();
        runCode("before combat", 1, PhaseStep.BEGIN_COMBAT, a, (info, player, game) -> {
            Permanent barrow = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(c -> c.getName().equals(BARROW)).findFirst().orElseThrow(AssertionError::new);
            assertTrue(barrow.getAbilities(game).containsClass(DeathtouchAbility.class));
            assertTrue(barrow.getAbilities(game).containsClass(LifelinkAbility.class));
            trace.add("before", state(game, a, b));
        });
        attack(1, a, BARROW, b);
        boolean blocked = window.has("block") && window.get("block").getAsBoolean();
        if (blocked) {
            block(1, b, "Grizzly Bears", BARROW);
        } else {
            boolean shortLibrary = window.get("name").getAsString().equals("short-library");
            if (!shortLibrary || !"corrected".equals(System.getProperty(IO + "mode"))) {
                setChoice(a, window.get("mill").getAsBoolean());
            }
            if (window.has("recovery")) {
                setChoice(a, window.get("recovery").getAsString());
            } else if (window.get("name").getAsString().equals("decline-recovery")) {
                setChoice(a, TestPlayer.CHOICE_SKIP);
            }
        }
        PhaseStep damage = PhaseStep.COMBAT_DAMAGE;
        runCode("damage before stack resolution", 1, damage, a, (info, player, game) -> {
            assertEquals(blocked ? 0 : 1, game.getStack().size());
            if (!blocked) {
                StackAbility trigger = (StackAbility) game.getStack().getFirst();
                assertTrue(trigger.isTriggeredAbility());
                assertEquals(a.getId(), trigger.getControllerId());
                assertEquals(BARROW, trigger.getSourcePermanentOrLKI(game).getName());
                assertTrue(trigger.getTargets().isEmpty());
            }
            trace.add("dealt", state(game, a, b));
        });
        if (!blocked) {
            waitStackResolved(1, damage, a, true);
        }
        runCode("after Barrowgoyf resolves", 1, damage, a, (info, player, game) -> {
            assertTrue(game.getStack().isEmpty());
            trace.add("after", state(game, a, b));
        });
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertEquals(3, trace.size());
        String name = window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.write(Paths.get(System.getProperty(IO + "output"), name),
                JSON.toJson(trace).getBytes(StandardCharsets.UTF_8));
    }
}
