package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.card.Card;
import forge.game.card.CardCollection;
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

public class MagicAiPreordainTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String CARD = "Preordain";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var path = Path.of(System.getProperty("magicai.preordain.input"));
        JsonParser.parseString(Files.readString(path)).getAsJsonArray().forEach(window -> {
            rows.add(new Object[] {window.getAsJsonObject(), 0});
            rows.add(new Object[] {window.getAsJsonObject(), 1});
        });
        return rows.toArray(Object[][]::new);
    }

    private static CardCollection select(JsonObject input, String field, CardCollection cards) {
        var selected = new CardCollection();
        input.getAsJsonArray(field).forEach(index -> selected.add(cards.get(index.getAsInt())));
        return selected;
    }

    private static List<String> names(Iterable<Card> cards) {
        var names = new ArrayList<String>();
        for (var card : cards) names.add(card.getName());
        return names;
    }

    @Test(dataProvider = "windows")
    public void preordain(JsonObject input, int seat) throws Exception {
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
        input.getAsJsonArray("library").forEach(card -> addCardToZone(card.getAsString(), caster, ZoneType.Library));
        for (var card : List.of("Swamp", "Plains")) addCardToZone(card, opponent, ZoneType.Library);
        game.getAction().checkStateEffects(false, new HashSet<>());
        var scry = new JsonObject();
        caster.dangerouslySetController(new PlayerControllerAi(game, caster, caster.getLobbyPlayer()) {
            @Override public ImmutablePair<CardCollection, CardCollection> arrangeForScry(CardCollection looked) {
                assertTrue(caster.getCardsIn(ZoneType.Hand).isEmpty(), "scry must precede the draw");
                assertEquals(looked.size(), Math.min(2, caster.getCardsIn(ZoneType.Library).size()));
                assertFalse(scry.has("looked"));
                var top = select(input, "top", looked);
                var bottom = select(input, "bottom", looked);
                if (!looked.isEmpty()) {
                    scry.add("looked", JSON.toJsonTree(names(looked)));
                    scry.add("top", JSON.toJsonTree(names(top)));
                    scry.add("bottom", JSON.toJsonTree(names(bottom)));
                }
                return new ImmutablePair<>(top, bottom);
            }
        });
        opponent.dangerouslySetController(new PlayerControllerAi(game, opponent, opponent.getLobbyPlayer()) {
            @Override public ImmutablePair<CardCollection, CardCollection> arrangeForScry(CardCollection looked) {
                throw new AssertionError("Opponent received the private scry decision");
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
        assertEquals(scry.has("looked"), !input.getAsJsonArray("library").isEmpty());
        var finalState = new JsonObject();
        finalState.add("hands", JSON.toJsonTree(players.stream().map(p -> names(p.getCardsIn(ZoneType.Hand))).toList()));
        finalState.add("libraries", JSON.toJsonTree(players.stream().map(p -> names(p.getCardsIn(ZoneType.Library))).toList()));
        finalState.add("graveyards", JSON.toJsonTree(players.stream().map(p -> names(p.getCardsIn(ZoneType.Graveyard))).toList()));
        finalState.addProperty("stack_size", game.getStack().size());
        finalState.addProperty("opponent_won", game.isGameOver() && opponent.getOutcome().hasWon());
        var result = new JsonObject();
        result.add("cast", cast);
        result.add("scry", scry.has("looked") ? scry : com.google.gson.JsonNull.INSTANCE);
        result.add("final", finalState);
        String file = input.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty("magicai.preordain.output"), file), result.toString());
    }
}
