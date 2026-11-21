package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CounterType;
import forge.game.keyword.Keyword;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashSet;
import java.util.List;
import java.util.function.Consumer;

import static org.testng.Assert.*;

public class MagicAiGhostVacuumTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String VACUUM = "Ghost Vacuum";

    @DataProvider
    public Object[][] windows() throws Exception {
        var input = Files.readString(Path.of(System.getProperty("magicai.ghost-vacuum.input")));
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(input).getAsJsonArray().forEach(row -> {
            for (int seat : new int[]{0, 1}) rows.add(new Object[]{row.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static int turn(JsonObject row, String key) {
        return row.has(key) ? row.get(key).getAsInt() : 0;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility play(Player actor, SpellAbility ability, Consumer<SpellAbility> announce) {
        var game = actor.getGame();
        game.getPhaseHandler().setPriority(actor);
        ability.setActivatingPlayer(actor);
        assertTrue(ability.canPlay(), ability.toString());
        int before = game.getStack().size();
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, announce), ability.toString());
        settle(game);
        assertEquals(game.getStack().size(), before + 1);
        var stacked = game.getStack().peekAbility();
        assertEquals(stacked.getHostCard().getId(), ability.getHostCard().getId());
        assertEquals(stacked.getApi(), ability.getApi());
        return stacked;
    }

    private static SpellAbility activation(Card source, ApiType api) {
        return source.getSpellAbilities().stream().filter(sa -> sa.isAbility() && sa.getApi() == api)
                .findFirst().orElseThrow();
    }

    private static Card inZone(Player player, ZoneType zone, String name) {
        return player.getCardsIn(zone).stream().filter(c -> c.getName().equals(name)).findFirst().orElseThrow();
    }

    // Use Forge's fixture phase setter and its card untap operation; the
    // intervening turns have no relevant optional actions.
    private static void main(Game game, Player a, Player b, int turn) {
        var active = turn % 2 == 1 ? a : b;
        game.getPhaseHandler().devModeSet(PhaseType.UNTAP, active, turn);
        active.getCardsIn(ZoneType.Battlefield).forEach(c -> c.untap(active));
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, active, turn);
        settle(game);
    }

    private static String role(Player a, Player player) {
        return a.equals(player) ? "activator" : "opponent";
    }

    private static JsonObject state(Game game, Player a, Player b) {
        var result = new JsonObject();
        for (var zone : List.of(ZoneType.Graveyard, ZoneType.Exile)) {
            result.add(zone == ZoneType.Graveyard ? "graveyard" : "exile",
                    JSON.toJsonTree(List.of(a, b).stream().map(p -> game.getCardsIn(zone).stream()
                            .filter(c -> c.getOwner().equals(p)).map(Card::getName).sorted().toList()).toList()));
        }
        var creatures = new JsonArray();
        game.getCardsIn(ZoneType.Battlefield).stream().filter(Card::isCreature)
                .sorted(Comparator.comparing(Card::getName)).forEach(c -> {
                    var value = new JsonObject();
                    value.addProperty("card", c.getName());
                    value.addProperty("owner", role(a, c.getOwner()));
                    value.addProperty("controller", role(a, c.getController()));
                    value.addProperty("tapped", c.isTapped());
                    value.addProperty("artifact", c.isArtifact());
                    value.add("stats", JSON.toJsonTree(List.of(c.getNetPower(), c.getNetToughness())));
                    value.add("subtypes", JSON.toJsonTree(c.getType().getSubtypes().stream().sorted().toList()));
                    value.addProperty("flying", c.hasKeyword(Keyword.FLYING));
                    value.addProperty("flying_counters", c.getCounters(CounterType.getType("Flying")));
                    creatures.add(value);
                });
        result.add("returned", creatures);
        result.addProperty("stack_size", game.getStack().size());
        return result;
    }

    @Test(dataProvider = "windows")
    public void ghostVacuum(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        int recast = turn(window, "recast_turn");
        String response = window.has("response") ? window.get("response").getAsString() : "";
        var source = addCard(VACUUM, a);
        long initialStamp = source.getGameTimestamp();
        var islands = addCards("Island", recast == 0 ? 6 : 7, a);
        addCard("Island", b);
        addCards("Plains", 2, b);
        addCardToZone("Delver of Secrets", a, ZoneType.Graveyard);
        addCardToZone("Ornithopter", b, ZoneType.Graveyard);
        addCardToZone("Ponder", b, ZoneType.Graveyard);
        if (window.has("cage")) addCard("Grafdigger's Cage", b);
        var reply = switch (response) {
            case "crypt" -> addCard("Tormod's Crypt", b);
            case "destroy" -> addCardToZone("Disenchant", b, ZoneType.Hand);
            case "bounce" -> addCardToZone("Boomerang Basics", b, ZoneType.Hand);
            case "stifle" -> addCardToZone("Stifle", b, ZoneType.Hand);
            default -> null;
        };
        var exiles = new JsonArray();
        for (var item : window.getAsJsonArray("exiles")) {
            var exile = item.getAsJsonObject();
            int number = turn(exile, "turn");
            main(game, a, b, number);
            if (number == recast) {
                var hand = inZone(a, ZoneType.Hand, VACUUM);
                var cast = play(a, hand.getFirstSpellAbility(), sa -> {});
                assertEquals(cast.getPayingMana().size(), 1);
                resolve(game);
                source = inZone(a, ZoneType.Battlefield, VACUUM);
                assertNotEquals(source.getGameTimestamp(), initialStamp);
            }
            String name = exile.get("target").getAsString();
            Player owner = name.equals("Delver of Secrets") ? a : b;
            var target = inZone(owner, ZoneType.Graveyard, name);
            var stacked = play(a, activation(source, ApiType.ChangeZone), sa -> {
                assertTrue(sa.canTarget(target));
                sa.getTargets().add(target);
            });
            assertEquals(stacked.getTargets().getFirstTargetedCard().getId(), target.getId());
            assertTrue(game.getCardState(source).isTapped());
            assertTrue(game.getCardState(target).isInZone(ZoneType.Graveyard));
            assertEquals(game.getStack().size(), 1);
            var check = new JsonObject();
            check.addProperty("target", name);
            check.addProperty("owner", role(a, target.getOwner()));
            check.addProperty("turn", game.getPhaseHandler().getTurn());
            check.addProperty("source_tapped", game.getCardState(source).isTapped());
            check.addProperty("stack_size", game.getStack().size());
            exiles.add(check);
            var current = source;
            if (response.equals("crypt")) {
                play(b, activation(reply, ApiType.ChangeZoneAll), sa -> sa.getTargets().add(b));
                resolve(game);
            } else if (response.equals("destroy")) {
                play(b, reply.getFirstSpellAbility(), sa -> sa.getTargets().add(current));
                resolve(game);
            }
            resolve(game);
            assertTrue(game.getCardState(target).isInZone(ZoneType.Exile));
            if (response.equals("bounce") && number == 1) {
                main(game, a, b, 2);
                play(b, reply.getFirstSpellAbility(), sa -> sa.getTargets().add(current));
                resolve(game);
                assertTrue(game.getCardState(source).isInZone(ZoneType.Hand));
            }
        }
        var trace = new JsonObject();
        trace.add("exiles", exiles);
        trace.add("return_activation", JsonNull.INSTANCE);
        int returnTurn = turn(window, "return_turn");
        if (returnTurn > 0) {
            main(game, a, b, returnTurn);
            var stacked = play(a, activation(source, ApiType.ChangeZoneAll), sa -> {});
            var check = new JsonObject();
            check.addProperty("turn", game.getPhaseHandler().getTurn());
            check.addProperty("mana_paid", stacked.getPayingMana().size());
            check.addProperty("lands_tapped", islands.stream().filter(Card::isTapped).count());
            check.addProperty("targets", stacked.getTargets().size());
            check.addProperty("source_in_graveyard", game.getCardState(source).isInZone(ZoneType.Graveyard));
            check.addProperty("stack_size", game.getStack().size());
            assertEquals(stacked.getPayingMana().size(), 6);
            assertTrue(game.getCardState(source).isInZone(ZoneType.Graveyard));
            trace.add("return_activation", check);
            if (response.equals("stifle")) {
                play(b, reply.getFirstSpellAbility(), sa -> sa.getTargets().add(stacked));
                resolve(game);
            }
            if (!game.getStack().isEmpty()) resolve(game);
        }
        var output = state(game, a, b);
        assertEquals(output.getAsJsonArray("returned").size(), window.getAsJsonArray("returned").size());
        assertTrue(game.getStack().isEmpty());
        trace.add("final", output);
        Files.writeString(Path.of(System.getProperty("magicai.ghost-vacuum.output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(trace));
    }
}
