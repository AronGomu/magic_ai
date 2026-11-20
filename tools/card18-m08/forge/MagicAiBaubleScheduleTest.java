package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollectionView;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

import static org.testng.Assert.*;

/** Drives native casts, activation, phase transitions and stack resolution in the AI test harness. */
public class MagicAiBaubleScheduleTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String BAUBLE = "Mishra's Bauble";

    @DataProvider
    public Object[][] branches() {
        return new Object[][] {{"extra-upkeep"}, {"skipped-upkeep"}, {"extra-turn"}, {"skipped-turn"}};
    }

    private static String role(Game game, Player player) {
        assertNotNull(player);
        if (game.getPlayers().get(0) == player) return "One";
        assertSame(player, game.getPlayers().get(1));
        return "Two";
    }

    private static Card named(Player player, ZoneType zone, String name) {
        var found = player.getCardsIn(zone).stream().filter(card -> card.getName().equals(name)).toList();
        assertEquals(found.size(), 1, name + " in " + zone);
        return found.get(0);
    }

    private static JsonObject board(Player player) {
        JsonObject board = new JsonObject();
        board.add("hand", JSON.toJsonTree(player.getCardsIn(ZoneType.Hand).stream()
                .map(Card::getName).sorted().toList()));
        board.add("library", JSON.toJsonTree(player.getCardsIn(ZoneType.Library).stream()
                .map(Card::getName).toList()));
        board.add("graveyard", JSON.toJsonTree(player.getCardsIn(ZoneType.Graveyard).stream()
                .map(Card::getName).sorted().toList()));
        board.add("battlefield", JSON.toJsonTree(player.getCardsIn(ZoneType.Battlefield).stream()
                .map(card -> card.getName() + "|" + card.isTapped()).sorted().toList()));
        board.addProperty("life", player.getLife());
        return board;
    }

    private static JsonObject stackEntry(Game game, SpellAbility ability) {
        String name = ability.getHostCard().getName();
        JsonObject entry = new JsonObject();
        entry.addProperty("source", name);
        entry.addProperty("controller", role(game, ability.getActivatingPlayer()));
        if (BAUBLE.equals(name)) {
            assertEquals(entry.get("controller").getAsString(), "One");
            if (ability.isTrigger()) {
                assertEquals(ability.getApi(), ApiType.Draw);
                assertFalse(ability.usesTargeting());
                entry.addProperty("kind", "draw");
            } else {
                assertEquals(ability.getApi(), ApiType.PeekAndReveal);
                entry.addProperty("kind", "look");
                entry.addProperty("target", role(game, ability.getTargets().getFirstTargetedPlayer()));
            }
        } else {
            assertEquals(name, "Paradox Haze");
            assertTrue(ability.isTrigger());
            assertEquals(ability.getApi(), ApiType.AddPhase);
            entry.addProperty("kind", "trigger");
        }
        return entry;
    }

    private static void point(JsonObject points, String key, Game game) {
        assertFalse(points.has(key), key);
        var phase = game.getPhaseHandler();
        JsonObject point = new JsonObject();
        point.addProperty("turn", phase.getTurn());
        point.addProperty("active", role(game, phase.getPlayerTurn()));
        point.addProperty("step", switch (phase.getPhase()) {
            case UPKEEP -> "Upkeep";
            case DRAW -> "Draw";
            case MAIN1 -> "PrecombatMain";
            case END_OF_TURN -> "End";
            default -> throw new AssertionError(phase.getPhase());
        });
        point.addProperty("upkeeps", phase.getNumUpkeep());
        point.addProperty("extra_turn", phase.getPlayerTurn().isExtraTurn());
        point.add("players", JSON.toJsonTree(List.of(board(game.getPlayers().get(0)), board(game.getPlayers().get(1)))));
        JsonArray entries = new JsonArray();
        assertTrue(game.getStack().size() <= 1);
        if (!game.getStack().isEmpty()) {
            entries.add(stackEntry(game, game.getStack().peekAbility()));
        }
        point.add("stack", entries);
        points.add(key, point);
    }

    private static void play(Player player, SpellAbility ability, GameEntity target) {
        ability.setActivatingPlayer(player);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability, playing -> {
            if (target != null) {
                assertTrue(playing.canTarget(target));
                playing.getTargets().add(target);
            }
        }));
        var stack = player.getGame().getStack();
        assertEquals(stack.size(), 1);
        assertEquals(stack.peekAbility().getHostCard().getName(), ability.getHostCard().getName());
    }

    private static void resolve(Game game) {
        var stack = game.getStack();
        assertEquals(stack.size(), 1);
        stack.resolveStack();
        assertTrue(stack.isEmpty());
    }

    private static void cast(Player player, String name, GameEntity target) {
        // These scenarios supply the exact number of lands for each cast.
        for (Card land : player.getLandsInPlay()) {
            SpellAbility mana = land.getManaAbilities().get(0);
            mana.setActivatingPlayer(player);
            assertTrue(ComputerUtil.playNoStack(player, mana, player.getGame(), false));
        }
        play(player, named(player, ZoneType.Hand, name).getFirstSpellAbility(), target);
        resolve(player.getGame());
    }

    private static void activate(JsonObject trace, JsonObject points, Player one) {
        var game = one.getGame();
        var ability = named(one, ZoneType.Battlefield, BAUBLE).getSpellAbilities().stream()
                .filter(a -> a.getApi() == ApiType.PeekAndReveal).findFirst().orElseThrow();
        play(one, ability, one);
        point(points, "activation", game);
        assertFalse(trace.has("look"));
        resolve(game);
        assertTrue(trace.has("look"));
        point(points, "look_resolved", game);
    }

    @Test(dataProvider = "branches")
    public void schedule(String branch) throws Exception {
        JsonObject fixture = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.bauble.input")))).getAsJsonObject();
        Game game = initAndCreateGame();
        Player one = game.getPlayers().get(0);
        Player two = game.getPlayers().get(1);
        JsonObject trace = new JsonObject();
        JsonObject points = new JsonObject();

        JsonArray setup = new JsonArray();
        setup.addAll(fixture.getAsJsonArray("common"));
        setup.addAll(fixture.getAsJsonObject("cases").getAsJsonArray(branch));
        for (JsonElement object : setup) {
            JsonObject item = object.getAsJsonObject();
            Player owner = "One".equals(item.get("owner").getAsString()) ? one : two;
            addCardToZone(item.get("card").getAsString(), owner, ZoneType.valueOf(item.get("zone").getAsString()));
        }

        one.dangerouslySetController(new PlayerControllerAi(game, one, one.getLobbyPlayer()) {
            @Override
            public void reveal(CardCollectionView cards, ZoneType zone, Player owner, String prefix, boolean suffix) {
                assertTrue(points.has("activation"));
                assertFalse(trace.has("look"));
                assertEquals(zone, ZoneType.Library);
                assertSame(owner, one);
                assertEquals(cards.size(), 1);
                assertSame(cards.get(0), one.getCardsIn(ZoneType.Library).get(0));
                JsonObject look = new JsonObject();
                look.addProperty("actor", role(game, one));
                look.addProperty("card", cards.get(0).getName());
                trace.add("look", look);
            }
        });
        two.dangerouslySetController(new PlayerControllerAi(game, two, two.getLobbyPlayer()) {
            @Override
            public void reveal(CardCollectionView cards, ZoneType zone, Player owner, String prefix, boolean suffix) {
                fail("Private library callback reached the opponent");
            }
        });

        var phase = game.getPhaseHandler();
        // Initialize once before the first upkeep. The native phase hooks handle every advance.
        phase.devModeSet(PhaseType.UNTAP, one);
        Runnable observePhase = () -> {
            game.getStack().addAllTriggeredAbilitiesToStack();
            int turn = phase.getTurn();
            String prefix = "turn_" + turn + "_";
            switch (phase.getPhase()) {
                case UPKEEP -> {
                    String key = prefix + "upkeep_" + phase.getNumUpkeep();
                    point(points, key + "_begin", game);
                    if (!game.getStack().isEmpty()) resolve(game);
                    if ("extra-upkeep".equals(branch) && turn == 2 && phase.getNumUpkeep() == 1) {
                        assertTrue(points.getAsJsonObject(key + "_begin").getAsJsonArray("stack").size() == 1);
                        activate(trace, points, one);
                    }
                    point(points, key + "_end", game);
                }
                case DRAW -> {
                    assertTrue(game.getStack().isEmpty());
                    if (turn > 1) point(points, prefix + "draw", game);
                }
                case END_OF_TURN -> {
                    assertTrue(game.getStack().isEmpty());
                    if ("skipped-turn".equals(branch) && turn == 1) cast(two, "Meditate", null);
                    point(points, prefix + "end", game);
                }
                default -> assertTrue(game.getStack().isEmpty());
            }
        };

        assertTrue(phase.devAdvanceToPhase(PhaseType.MAIN1, observePhase));
        if ("extra-upkeep".equals(branch)) {
            cast(one, "Paradox Haze", two);
            assertSame(named(one, ZoneType.Battlefield, "Paradox Haze").getPlayerAttachedTo(), two);
        } else {
            activate(trace, points, one);
            if ("extra-turn".equals(branch)) cast(one, "Time Walk", null);
        }
        point(points, "turn_1_main", game);
        for (int turn = 2; turn <= 4; turn++) {
            assertTrue(phase.devAdvanceThroughTurnEnd(PhaseType.MAIN1, observePhase));
            assertEquals(phase.getTurn(), turn);
            assertEquals(phase.getPhase(), PhaseType.MAIN1);
            if ("skipped-upkeep".equals(branch) && turn == 2) {
                cast(two, "Disenchant", named(one, ZoneType.Battlefield, "Eon Hub"));
                named(one, ZoneType.Graveyard, "Eon Hub");
            }
            assertTrue(game.getStack().isEmpty());
            point(points, "turn_" + turn + "_main", game);
        }

        assertFalse(game.isGameOver());
        assertTrue(trace.has("look"));
        trace.add("points", points);
        Files.writeString(Path.of(System.getProperty("magicai.bauble.output"), branch + ".json"), trace + "\n");
    }
}
