package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.List;
import java.util.Locale;
import java.util.Random;
import java.util.stream.Collectors;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.target.Target;
import mage.util.RandomUtil;
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import static org.junit.Assert.*;

/** Original test script. XMage supplies the cards, resolution and callbacks. */
public class MagicAiPrivateLibraryTest extends CardTestPlayerBase {
    private final Gson gson = new Gson();
    private final JsonObject trace = new JsonObject();
    private final List<String> returned = new ArrayList<>();
    private List<Integer> shuffleTape;

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) {
            super(new TestComputerPlayer(name, range));
        }

        Observer(Observer other) {
            super(other);
        }

        @Override
        public TestPlayer copy() {
            return new Observer(this);
        }

        private void requireActor() {
            assertEquals(playerA.getId(), getId());
        }

        @Override
        public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            if ("Brainstorm".equals(source.getSourceObject(game).getName())) {
                requireActor();
                if (returned.isEmpty()) {
                    capture("return_prompt", game, state(this, game).getAsJsonArray("hand"));
                }
                boolean chosen = super.chooseTarget(outcome, target, source, game);
                assertTrue(chosen);
                returned.add(0, game.getCard(target.getFirstTarget()).getName());
                return true;
            }
            return super.chooseTarget(outcome, target, source, game);
        }

        @Override
        public void lookAtCards(Ability source, String message, Cards cards, Game game) {
            if ("Ponder".equals(source.getSourceObject(game).getName())) {
                requireActor();
                List<String> top = library(this, game).subList(0, cards.size());
                assertEquals(top.stream().sorted().collect(Collectors.toList()), names(cards, game));
                capture("order_prompt", game, gson.toJsonTree(top));
            }
            super.lookAtCards(source, message, cards, game);
        }

        @Override
        public boolean chooseUse(Outcome outcome, String message, String detail, String yes,
                                 String no, Ability source, Game game) {
            assertEquals("Ponder", source.getSourceObject(game).getName());
            requireActor();
            boolean shuffle = super.chooseUse(outcome, message, detail, yes, no, source, game);
            capture("shuffle_prompt", game, gson.toJsonTree(shuffle));
            return shuffle;
        }

        @Override
        public void shuffleLibrary(Ability source, Game game) {
            assertEquals("Ponder", source.getSourceObject(game).getName());
            requireActor();
            int size = getLibrary().size();
            assertEquals(size - 1, shuffleTape.size());
            // Match bounded swap outcomes while exercising XMage's real shuffle.
            // This does not assume equivalent Rust and Java seed algorithms.
            for (int seed = 0; seed < 100_000; seed++) {
                Random random = new Random(seed);
                List<Integer> outcomes = new ArrayList<Integer>();
                for (int bound = size; bound > 1; bound--) {
                    outcomes.add(random.nextInt(bound));
                }
                if (outcomes.equals(shuffleTape)) {
                    RandomUtil.setSeed(seed);
                    super.shuffleLibrary(source, game);
                    capture("shuffled", game, null);
                    return;
                }
            }
            fail("No seed reproduced the requested swap outcomes");
        }

        @Override
        public void lookAtCards(String message, Cards cards, Game game) {
            requireActor();
            assertTrue(cards.getCards(game).stream().allMatch(c -> c.getOwnerId().equals(getId())));
            capture("bauble_prompt", game, gson.toJsonTree(names(cards, game)));
            super.lookAtCards(message, cards, game);
        }

        private void capture(String key, Game game, JsonElement choice) {
            assertFalse(key, trace.has(key));
            JsonObject point = state(this, game);
            point.addProperty("actor", "One");
            if (choice != null) {
                point.add("choice", choice);
            }
            trace.add(key, point);
        }
    }

    @Override
    protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private List<String> names(Cards cards, Game game) {
        return cards.getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList());
    }

    private List<String> library(TestPlayer player, Game game) {
        return player.getLibrary().getCards(game).stream().map(Card::getName).collect(Collectors.toList());
    }

    private JsonObject state(TestPlayer player, Game game) {
        JsonObject state = new JsonObject();
        state.add("hand", gson.toJsonTree(names(player.getHand(), game)));
        state.add("library", gson.toJsonTree(library(player, game)));
        state.add("graveyard", gson.toJsonTree(names(player.getGraveyard(), game)));
        return state;
    }

    private List<String> topFirst(JsonObject fixture, String key) {
        List<String> names = new ArrayList<>();
        for (JsonElement element : fixture.getAsJsonArray(key)) {
            names.add(element.getAsString());
        }
        return names;
    }

    private void runBranch(boolean shuffle) throws Exception {
        JsonObject fixture = JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.privateLibrary.input"))), StandardCharsets.UTF_8))
                .getAsJsonObject();
        shuffleTape = new ArrayList<>();
        for (JsonElement element : fixture.getAsJsonArray("shuffle_tape")) {
            shuffleTape.add(element.getAsInt());
        }
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
        JsonArray setup = fixture.getAsJsonObject("setup").getAsJsonArray("objects");
        for (int i = setup.size() - 1; i >= 0; i--) {
            JsonObject object = setup.get(i).getAsJsonObject();
            TestPlayer owner = "One".equals(object.get("owner").getAsString()) ? playerA : playerB;
            Zone zone = Zone.valueOf(object.get("zone").getAsString().toUpperCase(Locale.ROOT));
            addCard(zone, owner, object.get("card").getAsString());
        }
        PhaseStep main = PhaseStep.PRECOMBAT_MAIN;
        castSpell(1, main, playerA, "Brainstorm");
        List<String> returns = topFirst(fixture, "return_top_first");
        for (int i = returns.size() - 1; i >= 0; i--) {
            addTarget(playerA, returns.get(i));
        }
        waitStackResolved(1, main);
        castSpell(1, main, playerA, "Ponder");
        List<String> order = topFirst(fixture, "order_top_first");
        Collections.reverse(order);
        for (String card : order.subList(0, order.size() - 1)) {
            setChoice(playerA, card);
        }
        setChoice(playerA, shuffle ? "Yes" : "No");
        waitStackResolved(1, main);
        activateAbility(1, main, playerA, "{T}, Sacrifice", playerA);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertEquals(returns, returned);
        trace.add("returned", gson.toJsonTree(returned));
        for (String key : Arrays.asList("return_prompt", "order_prompt", "shuffle_prompt", "bauble_prompt")) {
            assertTrue("Missing " + key, trace.has(key));
        }
        assertEquals(shuffle, trace.has("shuffled"));
        assertFalse(currentGame.hasEnded());
        trace.add("final", state((TestPlayer) currentGame.getPlayer(playerA.getId()), currentGame));
        Files.write(Paths.get(System.getProperty("magicai.privateLibrary.output"),
                shuffle ? "shuffle.json" : "keep.json"), (trace.toString() + "\n").getBytes(StandardCharsets.UTF_8));
    }

    @Test
    public void keepThenLook() throws Exception {
        runBranch(false);
    }

    @Test
    public void shuffleThenLook() throws Exception {
        runBranch(true);
    }
}
