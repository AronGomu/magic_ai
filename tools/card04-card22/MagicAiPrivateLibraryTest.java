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
import mage.abilities.ActivatedAbility;
import mage.abilities.TriggeredAbility;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.stack.StackObject;
import mage.target.Target;
import mage.util.RandomUtil;
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import static org.junit.Assert.*;

/** Original test script. XMage supplies the cards, resolution and callbacks. */
public class MagicAiPrivateLibraryTest extends CardTestPlayerBase {
    private static final String BAUBLE = "Mishra's Bauble";
    private final Gson gson = new Gson();
    private final JsonObject trace = new JsonObject();
    private final List<String> returned = new ArrayList<>();
    private final boolean throughUpkeep = Boolean.getBoolean("magicai.privateLibrary.throughUpkeep");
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
        public boolean priority(Game game) {
            if (throughUpkeep) {
                captureBauble(game);
            }
            return super.priority(game);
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
            if (throughUpkeep) {
                assertTrue(trace.has("activation"));
                assertTrue(game.getState().getDelayed().isEmpty());
            }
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

    private JsonObject board(TestPlayer player, Game game) {
        JsonObject state = state(player, game);
        state.addProperty("life", player.getLife());
        state.add("battlefield", gson.toJsonTree(game.getBattlefield().getAllActivePermanents(player.getId())
                .stream().map(p -> p.getName() + "|" + p.isTapped()).sorted().collect(Collectors.toList())));
        return state;
    }

    private void baublePoint(String key, Game game, String step, List<String> stack) {
        TestPlayer caster = (TestPlayer) game.getPlayer(playerA.getId());
        TestPlayer opponent = (TestPlayer) game.getPlayer(playerB.getId());
        JsonObject point = new JsonObject();
        point.addProperty("turn", game.getTurnNum());
        point.addProperty("active", game.getActivePlayerId().equals(caster.getId()) ? "One" : "Two");
        point.addProperty("step", step);
        point.add("players", gson.toJsonTree(Arrays.asList(board(caster, game), board(opponent, game))));
        point.add("stack", gson.toJsonTree(stack));
        trace.add(key, point);
    }

    private void requireScheduledDraw(Game game) {
        assertEquals(1, game.getState().getDelayed().size());
        Ability draw = game.getState().getDelayed().iterator().next();
        assertEquals(playerA.getId(), draw.getControllerId());
        assertEquals(BAUBLE, game.getObject(draw.getSourceId()).getName());
    }

    private void captureBauble(Game game) {
        PhaseStep step = game.getStep().getType();
        if (game.getTurnNum() == 1 && step == PhaseStep.PRECOMBAT_MAIN && !trace.has("look_resolved")) {
            StackObject top = game.getStack().peek();
            if (!trace.has("activation") && top != null && top.getStackAbility() instanceof ActivatedAbility
                    && BAUBLE.equals(game.getObject(top.getSourceId()).getName())) {
                assertEquals(1, game.getStack().size());
                assertTrue(game.getState().getDelayed().isEmpty());
                assertEquals(playerA.getId(), top.getControllerId());
                assertEquals(playerA.getId(), top.getStackAbility().getFirstTarget());
                baublePoint("activation", game, "PrecombatMain", Collections.singletonList(BAUBLE + "|One|look"));
            } else if (trace.has("bauble_prompt") && game.getStack().isEmpty()) {
                requireScheduledDraw(game);
                trace.add("final", state((TestPlayer) game.getPlayer(playerA.getId()), game));
                baublePoint("look_resolved", game, "PrecombatMain", Collections.emptyList());
            }
        }
        if (game.getTurnNum() == 1 && step == PhaseStep.END_TURN && !trace.has("turn_end")) {
            assertTrue(game.getStack().isEmpty());
            requireScheduledDraw(game);
            baublePoint("turn_end", game, "End", Collections.emptyList());
        }
        if (game.getTurnNum() == 2 && step == PhaseStep.UPKEEP) {
            assertEquals(playerB.getId(), game.getActivePlayerId());
            assertTrue(game.getState().getDelayed().isEmpty());
            if (!trace.has("upkeep_pending")) {
                assertEquals(1, game.getStack().size());
                StackObject draw = game.getStack().peek();
                assertTrue(draw.getStackAbility() instanceof TriggeredAbility);
                assertEquals(playerA.getId(), draw.getControllerId());
                assertEquals(BAUBLE, game.getObject(draw.getSourceId()).getName());
                assertNull(draw.getStackAbility().getFirstTarget());
                baublePoint("upkeep_pending", game, "Upkeep", Collections.singletonList(BAUBLE + "|One|draw"));
            } else if (game.getStack().isEmpty() && !trace.has("upkeep_resolved")) {
                baublePoint("upkeep_resolved", game, "Upkeep", Collections.emptyList());
            }
        }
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
        setStopAt(throughUpkeep ? 2 : 1, throughUpkeep ? PhaseStep.UPKEEP : PhaseStep.BEGIN_COMBAT);
        execute();

        assertEquals(returns, returned);
        trace.add("returned", gson.toJsonTree(returned));
        for (String key : Arrays.asList("return_prompt", "order_prompt", "shuffle_prompt", "bauble_prompt")) {
            assertTrue("Missing " + key, trace.has(key));
        }
        assertEquals(shuffle, trace.has("shuffled"));
        assertFalse(currentGame.hasEnded());
        if (throughUpkeep) {
            for (String key : Arrays.asList("activation", "look_resolved", "turn_end", "upkeep_pending", "upkeep_resolved")) {
                assertTrue("Missing " + key, trace.has(key));
            }
        } else {
            trace.add("final", state((TestPlayer) currentGame.getPlayer(playerA.getId()), currentGame));
        }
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
