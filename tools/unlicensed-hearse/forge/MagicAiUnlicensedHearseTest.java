package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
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
import java.util.HashSet;
import java.util.List;
import java.util.function.Consumer;

import static org.testng.Assert.*;

public class MagicAiUnlicensedHearseTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String HEARSE = "Unlicensed Hearse";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var input = Files.readString(Path.of(System.getProperty("magicai.hearse.input")));
        JsonParser.parseString(input).getAsJsonArray().forEach(row -> {
            for (int seat : new int[]{0, 1}) rows.add(new Object[]{row.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static boolean enabled(JsonObject window, String key) {
        return window.has(key) && window.get(key).getAsBoolean();
    }

    private static Card inZone(Player player, ZoneType zone, String name) {
        return player.getCardsIn(zone).stream().filter(c -> c.getName().equals(name)).findFirst().orElseThrow();
    }

    private static SpellAbility activated(Card source, ApiType api) {
        return source.getSpellAbilities().stream().filter(sa -> sa.isAbility() && sa.getApi() == api)
                .findFirst().orElseThrow();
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
        return game.getStack().peekAbility();
    }

    private static JsonObject state(Game game, Player a, Player b, Card hearse, Card pilot) {
        var state = new JsonObject();
        for (var zone : List.of(ZoneType.Graveyard, ZoneType.Exile)) {
            state.add(zone == ZoneType.Graveyard ? "graveyard" : "exile",
                    JSON.toJsonTree(List.of(a, b).stream().map(p -> game.getCardsIn(zone).stream()
                            .filter(c -> c.getOwner().equals(p)).map(Card::getName).sorted().toList()).toList()));
        }
        var current = game.getCardState(hearse);
        JsonObject vehicle = null;
        if (current.isInZone(ZoneType.Battlefield)) {
            vehicle = new JsonObject();
            vehicle.addProperty("tapped", current.isTapped());
            vehicle.addProperty("artifact", current.isArtifact());
            vehicle.addProperty("vehicle", current.getType().hasSubtype("Vehicle"));
            vehicle.addProperty("creature", current.isCreature());
            vehicle.add("stats", JSON.toJsonTree(current.isCreature()
                    ? List.of(current.getNetPower(), current.getNetToughness()) : null));
        }
        state.add("hearse", vehicle);
        state.addProperty("pilot_tapped", game.getCardState(pilot).isTapped());
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    @Test(dataProvider = "windows")
    public void unlicensedHearse(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        var hearse = addCard(HEARSE, a);
        var pilot = addCard("Pashalik Mons", a);
        if (!enabled(window, "empty_graveyards")) {
            addCardToZone("Preordain", a, ZoneType.Graveyard);
            addCardToZone("Ornithopter", b, ZoneType.Graveyard);
            addCardToZone("Ponder", b, ZoneType.Graveyard);
        }
        var response = window.has("response") ? window.get("response").getAsString() : "";
        var reply = switch (response) {
            case "vacuum" -> addCard("Ghost Vacuum", b);
            case "crypt" -> addCard("Tormod's Crypt", b);
            case "destroy" -> addCardToZone("Disenchant", b, ZoneType.Hand);
            default -> null;
        };
        if (response.equals("destroy")) addCards("Plains", 2, b);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a, 1);
        settle(game);

        var stacked = play(a, activated(hearse, ApiType.ChangeZone), sa ->
                window.getAsJsonArray("targets").forEach(value -> {
                    var name = value.getAsString();
                    var card = inZone(name.equals("Preordain") ? a : b, ZoneType.Graveyard, name);
                    assertTrue(sa.canTarget(card));
                    sa.getTargets().add(card);
                }));
        var trace = new JsonObject();
        var announcement = new JsonObject();
        announcement.add("targets", JSON.toJsonTree(stacked.getTargets().getTargetCards().stream()
                .map(Card::getName).sorted().toList()));
        announcement.add("state", state(game, a, b, hearse, pilot));
        trace.add("exile_announcement", announcement);

        switch (response) {
            case "vacuum" -> play(b, activated(reply, ApiType.ChangeZone),
                    sa -> sa.getTargets().add(inZone(b, ZoneType.Graveyard, "Ornithopter")));
            case "crypt" -> play(b, activated(reply, ApiType.ChangeZoneAll), sa -> sa.getTargets().add(b));
            case "destroy" -> play(b, reply.getFirstSpellAbility(), sa -> sa.getTargets().add(hearse));
        }
        if (reply != null) resolve(game);
        resolve(game);
        trace.add("after_exile", state(game, a, b, hearse, pilot));
        JsonObject crew = null;
        if (enabled(window, "crew")) {
            var ability = hearse.getSpellAbilities().stream().filter(sa -> sa.isKeyword(Keyword.CREW))
                    .findFirst().orElseThrow();
            play(a, ability, sa -> {});
            crew = state(game, a, b, hearse, pilot);
            assertTrue(pilot.isTapped());
            resolve(game);
        }
        trace.add("crew_announcement", crew);
        trace.add("final", state(game, a, b, hearse, pilot));
        JsonObject cleanup = null;
        if (enabled(window, "cleanup")) {
            // Run the native cleanup command queue and observe the next upkeep.
            game.getEndOfTurn().executeUntil();
            game.getPhaseHandler().devModeSet(PhaseType.UPKEEP, b, 2);
            settle(game);
            cleanup = state(game, a, b, hearse, pilot);
        }
        trace.add("after_cleanup", cleanup);
        Files.writeString(Path.of(System.getProperty("magicai.hearse.output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(trace));
    }
}
