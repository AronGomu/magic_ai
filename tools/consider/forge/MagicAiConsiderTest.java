package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CounterType;
import forge.game.phase.PhaseType;
import forge.game.zone.ZoneType;
import org.apache.commons.lang3.tuple.ImmutablePair;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiConsiderTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String CARD = "Consider";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var path = Path.of(System.getProperty("magicai.consider.input"));
        JsonParser.parseString(Files.readString(path)).getAsJsonArray().forEach(window -> {
            for (int seat : new int[] {0, 1}) rows.add(new Object[] {window.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static List<String> names(Iterable<Card> cards) {
        var names = new ArrayList<String>();
        for (var card : cards) names.add(card.getName());
        return names;
    }

    @Test(dataProvider = "windows")
    public void consider(JsonObject input, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        var players = List.of(caster, opponent);
        caster.setLife(20, null);
        opponent.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        var spell = addCardToZone(CARD, caster, ZoneType.Hand);
        var island = addCard("Island", caster);
        addCardToZone("Lightning Bolt", opponent, ZoneType.Hand);
        if (input.has("replacement")) addCard(input.get("replacement").getAsString(), opponent);
        for (var card : input.getAsJsonArray("library")) {
            addCardToZone(card.getAsString(), caster, ZoneType.Library);
        }
        for (var card : List.of("Swamp", "Plains")) addCardToZone(card, opponent, ZoneType.Library);
        game.getAction().checkStateEffects(false, new HashSet<>());
        var surveil = new JsonObject();
        caster.dangerouslySetController(new PlayerControllerAi(game, caster, caster.getLobbyPlayer()) {
            @Override public ImmutablePair<CardCollection, CardCollection> arrangeForSurveil(CardCollection looked) {
                assertTrue(caster.getCardsIn(ZoneType.Hand).isEmpty(), "surveil must precede the draw");
                assertEquals(names(looked), List.of(caster.getCardsIn(ZoneType.Library).get(0).getName()));
                assertFalse(surveil.has("looked"));
                var top = new CardCollection();
                var graveyard = new CardCollection();
                (input.get("to_graveyard").getAsBoolean() ? graveyard : top).addAll(looked);
                surveil.add("looked", JSON.toJsonTree(names(looked)));
                surveil.add("top", JSON.toJsonTree(names(top)));
                surveil.add("graveyard", JSON.toJsonTree(names(graveyard)));
                return new ImmutablePair<>(top, graveyard);
            }
        });
        opponent.dangerouslySetController(new PlayerControllerAi(game, opponent, opponent.getLobbyPlayer()) {
            @Override public ImmutablePair<CardCollection, CardCollection> arrangeForSurveil(CardCollection looked) {
                throw new AssertionError("Opponent received the private surveil decision");
            }
        });

        game.getPhaseHandler().setPriority(caster);
        var printed = spell.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        assertTrue(printed.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, printed, announce -> {}));
        var stacked = game.getStack().peekAbility();
        assertEquals(stacked.getHostCard().getId(), spell.getId());
        assertTrue(stacked.getHostCard().isInZone(ZoneType.Stack));
        assertTrue(island.isTapped());
        var cast = new JsonObject();
        cast.addProperty("mana_value", stacked.getHostCard().getCMC());
        cast.addProperty("targets", stacked.getTargets().size());
        cast.addProperty("mana_paid", stacked.getPayingMana().size());

        game.getStack().resolveStack();
        game.getAction().checkStateEffects(false, new HashSet<>());
        assertEquals(surveil.has("looked"), !input.get("to_graveyard").isJsonNull());
        var result = new JsonObject();
        var after = new JsonObject();
        after.add("hands", JSON.toJsonTree(players.stream()
                .map(p -> names(p.getCardsIn(ZoneType.Hand)).stream().sorted().toList()).toList()));
        after.add("libraries", JSON.toJsonTree(players.stream().map(p -> names(p.getCardsIn(ZoneType.Library))).toList()));
        after.add("graveyards", JSON.toJsonTree(players.stream().map(p -> names(p.getCardsIn(ZoneType.Graveyard))).toList()));
        var exile = new JsonObject();
        for (var card : game.getCardsIn(ZoneType.Exile)) {
            if (card.getOwner().equals(caster)) exile.addProperty(card.getName(), card.getCounters(CounterType.getType("VOID")));
        }
        after.add("caster_exile", exile);
        after.addProperty("stack_size", game.getStack().size());
        after.addProperty("opponent_won", game.isGameOver() && opponent.getOutcome().hasWon());
        result.add("cast", cast);
        result.add("surveil", surveil.has("looked") ? surveil : JsonNull.INSTANCE);
        result.add("final", after);
        var filename = input.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty("magicai.consider.output"), filename), result.toString());
    }
}
