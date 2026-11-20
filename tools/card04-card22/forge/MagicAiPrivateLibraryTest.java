package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardCollectionView;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.player.PlayerActionConfirmMode;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import forge.util.MyRandom;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import java.util.Random;

import static org.testng.Assert.*;

/** Drives the native spell, activation, and phase handlers from the same input as XMage. */
public class MagicAiPrivateLibraryTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String BAUBLE = "Mishra's Bauble";

    @DataProvider
    public Object[][] branches() {
        return new Object[][] {{false}, {true}};
    }

    private static List<String> names(CardCollectionView cards) {
        return cards.stream().map(Card::getName).toList();
    }

    private static Card named(CardCollectionView cards, String name) {
        var matches = cards.stream().filter(card -> card.getName().equals(name)).toList();
        assertEquals(matches.size(), 1, name + " in " + names(cards));
        return matches.get(0);
    }

    private static JsonObject state(Player player) {
        JsonObject state = new JsonObject();
        state.add("hand", JSON.toJsonTree(names(player.getCardsIn(ZoneType.Hand)).stream().sorted().toList()));
        state.add("library", JSON.toJsonTree(names(player.getCardsIn(ZoneType.Library))));
        state.add("graveyard", JSON.toJsonTree(names(player.getCardsIn(ZoneType.Graveyard)).stream().sorted().toList()));
        return state;
    }

    private static JsonObject board(Player player) {
        JsonObject board = state(player);
        board.addProperty("life", player.getLife());
        board.add("battlefield", JSON.toJsonTree(player.getCardsIn(ZoneType.Battlefield).stream()
                .map(card -> card.getName() + "|" + card.isTapped()).sorted().toList()));
        return board;
    }

    private static void capture(JsonObject trace, String key, Player actor, JsonElement choice) {
        assertFalse(trace.has(key), key);
        JsonObject point = state(actor);
        point.addProperty("actor", "One");
        if (choice != null) point.add("choice", choice);
        trace.add(key, point);
    }

    private static void baublePoint(JsonObject trace, String key, Game game, Player one, Player two,
            List<String> stack) {
        assertFalse(trace.has(key), key);
        assertEquals(game.getStack().size(), stack.size());
        var phase = game.getPhaseHandler();
        JsonObject point = new JsonObject();
        point.addProperty("turn", phase.getTurn());
        point.addProperty("active", phase.getPlayerTurn() == one ? "One" : "Two");
        point.addProperty("step", switch (phase.getPhase()) {
            case MAIN1 -> "PrecombatMain";
            case END_OF_TURN -> "End";
            case UPKEEP -> "Upkeep";
            default -> throw new AssertionError("Unexpected phase " + phase.getPhase());
        });
        point.add("players", JSON.toJsonTree(List.of(board(one), board(two))));
        point.add("stack", JSON.toJsonTree(stack));
        trace.add(key, point);
    }

    private static void cast(Game game, Player player, Card island, String name) {
        SpellAbility mana = island.getManaAbilities().get(0);
        mana.setActivatingPlayer(player);
        assertTrue(ComputerUtil.playNoStack(player, mana, game, false));
        SpellAbility spell = named(player.getCardsIn(ZoneType.Hand), name).getFirstSpellAbility();
        spell.setActivatingPlayer(player);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, spell, playing -> {}));
        assertEquals(game.getStack().size(), 1);
        assertSame(game.getStack().peekAbility().getHostCard(), spell.getHostCard());
        game.getStack().resolveStack();
        assertTrue(game.getStack().isEmpty());
    }

    private static long shuffleSeed(int size, int[] tape) {
        assertEquals(tape.length, size - 1);
        for (long seed = 0; seed < 100_000; seed++) {
            Random random = new Random(seed);
            int i = 0;
            while (i < tape.length && random.nextInt(size - i) == tape[i]) i++;
            if (i == tape.length) return seed;
        }
        throw new AssertionError("No seed reproduced the fixture swap outcomes");
    }

    @Test(dataProvider = "branches")
    public void cantripsThroughBaubleUpkeep(boolean shuffle) throws Exception {
        JsonObject input = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.privateLibrary.input")))).getAsJsonObject();
        JsonObject setup = input.getAsJsonObject("setup");
        List<String> returns = List.of(JSON.fromJson(input.get("return_top_first"), String[].class));
        List<String> order = List.of(JSON.fromJson(input.get("order_top_first"), String[].class));
        int[] tape = JSON.fromJson(input.get("shuffle_tape"), int[].class);
        JsonObject trace = new JsonObject();
        Game game = initAndCreateGame();
        Player one = game.getPlayers().get(0);
        Player two = game.getPlayers().get(1);
        assertEquals(setup.get("active").getAsString(), "One");
        one.setLife(setup.getAsJsonArray("life").get(0).getAsInt(), null);
        two.setLife(setup.getAsJsonArray("life").get(1).getAsInt(), null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, one);
        for (JsonElement object : setup.getAsJsonArray("objects")) {
            JsonObject item = object.getAsJsonObject();
            Player owner = "One".equals(item.get("owner").getAsString()) ? one : two;
            addCardToZone(item.get("card").getAsString(), owner, ZoneType.valueOf(item.get("zone").getAsString()));
        }
        Random originalRandom = MyRandom.getRandom();
        one.dangerouslySetController(new PlayerControllerAi(game, one, one.getLobbyPlayer()) {
            private int selected;

            @Override
            public Card chooseSingleCardForZoneChange(ZoneType destination, List<ZoneType> origin,
                    SpellAbility ability, CardCollection cards, DelayedReveal reveal, String prompt,
                    boolean optional, Player decider) {
                assertSame(decider, one);
                assertSame(ability.getActivatingPlayer(), one);
                assertEquals(ability.getHostCard().getName(), "Brainstorm");
                assertEquals(origin, List.of(ZoneType.Hand));
                assertEquals(destination, ZoneType.Library);
                if (selected == 0) capture(trace, "return_prompt", one, JSON.toJsonTree(names(cards).stream().sorted().toList()));
                return named(cards, returns.get(selected++));
            }

            @Override
            public CardCollectionView orderMoveToZoneList(CardCollectionView cards, ZoneType destination,
                    SpellAbility ability) {
                assertSame(ability.getActivatingPlayer(), one);
                assertEquals(destination, ZoneType.Library);
                List<String> wanted;
                if (ability.getHostCard().getName().equals("Ponder")) {
                    capture(trace, "order_prompt", one, JSON.toJsonTree(names(cards)));
                    wanted = order;
                } else {
                    assertEquals(ability.getHostCard().getName(), "Brainstorm");
                    assertEquals(selected, returns.size());
                    wanted = returns;
                    trace.add("returned", JSON.toJsonTree(wanted.stream().map(name -> named(cards, name).getName()).toList()));
                }
                assertEquals(cards.size(), wanted.size());
                CardCollection bottomFirst = new CardCollection();
                for (int i = wanted.size() - 1; i >= 0; i--) bottomFirst.add(named(cards, wanted.get(i)));
                return bottomFirst;
            }

            @Override
            public boolean confirmAction(SpellAbility ability, PlayerActionConfirmMode mode, String message,
                    List<String> options, Card shown, Map<String, Object> params) {
                assertSame(ability.getActivatingPlayer(), one);
                assertEquals(ability.getHostCard().getName(), "Ponder");
                capture(trace, "shuffle_prompt", one, JSON.toJsonTree(shuffle));
                if (shuffle) MyRandom.setRandom(new Random(shuffleSeed(one.getCardsIn(ZoneType.Library).size(), tape)));
                return shuffle;
            }

            @Override
            public CardCollectionView cheatShuffle(CardCollectionView shuffled) {
                assertTrue(shuffle);
                assertEquals(MyRandom.callCount(), (long) tape.length);
                capture(trace, "shuffled", one, null);
                trace.getAsJsonObject("shuffled").add("library", JSON.toJsonTree(names(shuffled)));
                MyRandom.setRandom(originalRandom);
                return shuffled;
            }

            @Override
            public void reveal(CardCollectionView cards, ZoneType zone, Player owner, String prefix, boolean suffix) {
                assertTrue(trace.has("activation"));
                assertEquals(zone, ZoneType.Library);
                assertSame(owner, one);
                assertEquals(cards.size(), 1);
                assertSame(cards.get(0), one.getCardsIn(ZoneType.Library).get(0));
                capture(trace, "bauble_prompt", one, JSON.toJsonTree(names(cards)));
            }
        });
        two.dangerouslySetController(new PlayerControllerAi(game, two, two.getLobbyPlayer()) {
            @Override
            public void reveal(CardCollectionView cards, ZoneType zone, Player owner, String prefix, boolean suffix) {
                fail("Private library callback reached the opponent");
            }
        });

        var islands = one.getCardsIn(ZoneType.Battlefield).stream().filter(c -> c.getName().equals("Island")).toList();
        assertEquals(islands.size(), 2);
        cast(game, one, islands.get(0), "Brainstorm");
        try {
            cast(game, one, islands.get(1), "Ponder");
        } finally {
            MyRandom.setRandom(originalRandom);
        }
        assertEquals(trace.has("shuffled"), shuffle);

        Card bauble = named(one.getCardsIn(ZoneType.Battlefield), BAUBLE);
        SpellAbility ability = bauble.getSpellAbilities().stream()
                .filter(a -> a.getApi() == ApiType.PeekAndReveal).findFirst().orElseThrow();
        ability.setActivatingPlayer(one);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(one, ability, playing -> {
            assertTrue(playing.canTarget(one));
            playing.getTargets().add(one);
        }));
        var look = game.getStack().peekAbility();
        assertEquals(look.getApi(), ApiType.PeekAndReveal);
        assertSame(look.getActivatingPlayer(), one);
        assertSame(look.getTargets().getFirstTargetedPlayer(), one);
        assertFalse(trace.has("bauble_prompt"));
        baublePoint(trace, "activation", game, one, two, List.of(BAUBLE + "|One|look"));
        game.getStack().resolveStack();
        assertTrue(trace.has("bauble_prompt"));
        trace.add("final", state(one));
        baublePoint(trace, "look_resolved", game, one, two, List.of());

        // This drives native end, cleanup, untap and upkeep hooks without auto-resolving the draw.
        assertTrue(game.getPhaseHandler().devAdvanceThroughTurnEnd(PhaseType.UPKEEP, () -> {
            assertTrue(game.getStack().isEmpty(), "Unexpected trigger before upkeep");
            if (game.getPhaseHandler().getPhase() == PhaseType.END_OF_TURN) {
                baublePoint(trace, "turn_end", game, one, two, List.of());
            }
        }));
        assertTrue(trace.has("turn_end"));
        game.getStack().addAllTriggeredAbilitiesToStack();
        assertSame(game.getPhaseHandler().getPlayerTurn(), two);
        assertEquals(game.getStack().size(), 1);
        var draw = game.getStack().peekAbility();
        assertTrue(draw.isTrigger());
        assertEquals(draw.getApi(), ApiType.Draw);
        assertEquals(draw.getHostCard().getName(), BAUBLE);
        assertSame(draw.getActivatingPlayer(), one);
        assertFalse(draw.usesTargeting());
        baublePoint(trace, "upkeep_pending", game, one, two, List.of(BAUBLE + "|One|draw"));
        game.getStack().resolveStack();
        baublePoint(trace, "upkeep_resolved", game, one, two, List.of());
        assertFalse(game.isGameOver());

        Path output = Path.of(System.getProperty("magicai.privateLibrary.output"));
        Files.writeString(output.resolve(shuffle ? "shuffle.json" : "keep.json"), trace + "\n");
    }
}
