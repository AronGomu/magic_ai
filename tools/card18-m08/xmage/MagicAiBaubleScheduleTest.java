package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.ActivatedAbility;
import mage.abilities.DelayedTriggeredAbilities;
import mage.abilities.TriggeredAbility;
import mage.abilities.effects.common.DrawCardSourceControllerEffect;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.stack.StackObject;
import mage.game.stack.SpellStack;
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.file.Files;
import java.nio.file.Paths;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.Locale;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

/** Observes native priority windows and lets the full game run between them. */
public class MagicAiBaubleScheduleTest extends CardTestPlayerBase {
    private static final String BAUBLE = "Mishra's Bauble";
    private final Gson json = new Gson();
    private final JsonObject trace = new JsonObject();
    private final JsonObject points = new JsonObject();
    private int turnSeen;
    private int upkeep;
    private int upkeepStep;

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

        @Override
        public boolean priority(Game game) {
            capture(game);
            return super.priority(game);
        }

        @Override
        public void lookAtCards(String message, Cards cards, Game game) {
            assertTrue(message, message.contains(BAUBLE));
            assertEquals(playerA.getId(), getId());
            assertTrue(points.has("activation"));
            assertFalse(trace.has("look"));
            assertEquals(1, cards.size());
            Card card = cards.getCards(game).iterator().next();
            assertEquals(getLibrary().getCards(game).get(0).getId(), card.getId());
            JsonObject look = new JsonObject();
            look.addProperty("actor", role(getId()));
            look.addProperty("card", card.getName());
            trace.add("look", look);
            super.lookAtCards(message, cards, game);
        }
    }

    @Override
    protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private String role(UUID id) {
        if (playerA.getId().equals(id)) return "One";
        assertEquals(playerB.getId(), id);
        return "Two";
    }

    private JsonObject board(TestPlayer player, Game game) {
        JsonObject board = new JsonObject();
        board.add("hand", json.toJsonTree(player.getHand().getCards(game).stream()
                .map(Card::getName).sorted().collect(Collectors.toList())));
        board.add("library", json.toJsonTree(player.getLibrary().getCards(game).stream()
                .map(Card::getName).collect(Collectors.toList())));
        board.add("graveyard", json.toJsonTree(player.getGraveyard().getCards(game).stream()
                .map(Card::getName).sorted().collect(Collectors.toList())));
        board.add("battlefield", json.toJsonTree(game.getBattlefield().getAllActivePermanents(player.getId()).stream()
                .map(p -> p.getName() + "|" + p.isTapped()).sorted().collect(Collectors.toList())));
        board.addProperty("life", player.getLife());
        return board;
    }

    private JsonObject stackEntry(StackObject item, Game game) {
        Ability ability = item.getStackAbility();
        String card = game.getObject(item.getSourceId()).getName();
        JsonObject entry = new JsonObject();
        entry.addProperty("source", card);
        entry.addProperty("controller", role(item.getControllerId()));
        if (BAUBLE.equals(card)) {
            assertEquals(playerA.getId(), item.getControllerId());
            if (ability instanceof ActivatedAbility) {
                assertNotNull(ability.getFirstTarget());
                entry.addProperty("kind", "look");
                entry.addProperty("target", role(ability.getFirstTarget()));
            } else {
                assertTrue(ability instanceof TriggeredAbility);
                assertTrue(ability.getTargets().isEmpty());
                assertTrue(ability.getEffects().get(0) instanceof DrawCardSourceControllerEffect);
                entry.addProperty("kind", "draw");
            }
        } else {
            assertEquals("Paradox Haze", card);
            assertTrue(ability instanceof TriggeredAbility);
            entry.addProperty("kind", "trigger");
        }
        return entry;
    }

    private void capture(Game game) {
        int turn = game.getTurnNum();
        PhaseStep phase = game.getStep().getType();
        if (turn != turnSeen) {
            turnSeen = turn;
            upkeep = 0;
        }
        boolean newUpkeep = phase == PhaseStep.UPKEEP && upkeepStep != game.getState().getStepNum();
        if (newUpkeep) {
            upkeepStep = game.getState().getStepNum();
            upkeep++;
        }
        String step;
        switch (phase) {
            case UPKEEP: step = "Upkeep"; break;
            case DRAW: step = "Draw"; break;
            case PRECOMBAT_MAIN: step = "PrecombatMain"; break;
            case END_TURN: step = "End"; break;
            default: return;
        }
        if (turn == 1 && phase == PhaseStep.DRAW) return;
        SpellStack stack = game.getStack();
        boolean activation = stack.size() == 1 && stack.peek().getStackAbility() instanceof ActivatedAbility
                && BAUBLE.equals(game.getObject(stack.peek().getSourceId()).getName());
        boolean postLook = stack.isEmpty() && trace.has("look") && !points.has("look_resolved");
        if (!newUpkeep && !stack.isEmpty() && !activation) return;
        if (activation && points.has("activation")) return;

        JsonObject point = new JsonObject();
        point.addProperty("turn", turn);
        point.addProperty("active", role(game.getActivePlayerId()));
        point.addProperty("step", step);
        point.addProperty("upkeeps", upkeep);
        point.addProperty("extra_turn", game.getState().isExtraTurn());
        TestPlayer one = (TestPlayer) game.getPlayer(playerA.getId());
        TestPlayer two = (TestPlayer) game.getPlayer(playerB.getId());
        point.add("players", json.toJsonTree(Arrays.asList(board(one, game), board(two, game))));
        JsonArray entries = new JsonArray();
        assertTrue(stack.size() <= 1);
        if (!stack.isEmpty()) entries.add(stackEntry(stack.peek(), game));
        point.add("stack", entries);
        DelayedTriggeredAbilities delayed = game.getState().getDelayed();
        assertTrue(delayed.size() <= 1);
        for (Ability ability : delayed) {
            assertEquals(BAUBLE, game.getObject(ability.getSourceId()).getName());
            assertEquals(one.getId(), ability.getControllerId());
        }
        point.addProperty("pending_bauble", !delayed.isEmpty());

        String prefix = "turn_" + turn + "_";
        if (newUpkeep) points.add(prefix + "upkeep_" + upkeep + "_begin", point);
        if (activation) points.add("activation", point);
        if (postLook) points.add("look_resolved", point);
        if (stack.isEmpty()) {
            switch (phase) {
                case UPKEEP: points.add(prefix + "upkeep_" + upkeep + "_end", point); break;
                case DRAW: points.add(prefix + "draw", point); break;
                case PRECOMBAT_MAIN: points.add(prefix + "main", point); break;
                case END_TURN: points.add(prefix + "end", point); break;
                default: throw new AssertionError(step);
            }
        }
    }

    private void run(String branch) throws Exception {
        JsonObject setup = JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.bauble.input"))), StandardCharsets.UTF_8)).getAsJsonObject();
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
        JsonArray objects = new JsonArray();
        objects.addAll(setup.getAsJsonArray("common"));
        objects.addAll(setup.getAsJsonObject("cases").getAsJsonArray(branch));
        for (int i = objects.size() - 1; i >= 0; --i) {
            JsonObject obj = objects.get(i).getAsJsonObject();
            TestPlayer owner = "One".equals(obj.get("owner").getAsString()) ? playerA : playerB;
            addCard(Zone.valueOf(obj.get("zone").getAsString().toUpperCase(Locale.ROOT)),
                    owner, obj.get("card").getAsString());
        }
        PhaseStep main = PhaseStep.PRECOMBAT_MAIN;
        if ("extra-upkeep".equals(branch)) {
            castSpell(1, main, playerA, "Paradox Haze", playerB);
            waitStackResolved(2, PhaseStep.UPKEEP);
            activateAbility(2, PhaseStep.UPKEEP, playerA, "{T}, Sacrifice", playerA);
        } else {
            activateAbility(1, main, playerA, "{T}, Sacrifice", playerA);
            switch (branch) {
                case "extra-turn":
                    waitStackResolved(1, main);
                    castSpell(1, main, playerA, "Time Walk");
                    break;
                case "skipped-turn":
                    castSpell(1, PhaseStep.END_TURN, playerB, "Meditate");
                    break;
                case "skipped-upkeep":
                    castSpell(2, main, playerB, "Disenchant", "Eon Hub");
                    break;
                default: throw new AssertionError(branch);
            }
        }
        setStrictChooseMode(true);
        setStopAt(4, main);
        execute();

        assertFalse(currentGame.hasEnded());
        assertTrue(trace.has("look"));
        assertTrue(points.has("activation"));
        assertTrue(points.getAsJsonObject("look_resolved").get("pending_bauble").getAsBoolean());
        assertTrue(points.has("turn_4_main"));
        trace.add("points", points);
        Files.write(Paths.get(System.getProperty("magicai.bauble.output"), branch + ".json"),
                (trace.toString() + "\n").getBytes(StandardCharsets.UTF_8));
    }

    @Test public void extraUpkeep() throws Exception { run("extra-upkeep"); }
    @Test public void skippedUpkeep() throws Exception { run("skipped-upkeep"); }
    @Test public void extraTurn() throws Exception { run("extra-turn"); }
    @Test public void skippedTurn() throws Exception { run("skipped-turn"); }
}
