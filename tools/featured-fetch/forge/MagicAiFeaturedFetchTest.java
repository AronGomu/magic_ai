package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import forge.util.MyRandom;
import org.apache.commons.lang3.tuple.ImmutablePair;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Random;

import static org.testng.Assert.*;

public class MagicAiFeaturedFetchTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().setPrettyPrinting().create();

    @DataProvider
    public Object[][] cases() throws Exception {
        JsonObject input = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.fixture")))).getAsJsonObject();
        var cases = new ArrayList<Object[]>();
        for (var row : input.getAsJsonArray("fetches")) {
            for (boolean decline : new boolean[] {false, true}) {
                cases.add(new Object[] {input, row.getAsJsonObject(), decline});
            }
        }
        return cases.toArray(Object[][]::new);
    }

    private static List<String> names(Player player, ZoneType zone) {
        return player.getCardsIn(zone).stream().map(Card::getName).toList();
    }

    @Test(dataProvider = "cases")
    public void search(JsonObject input, JsonObject row, boolean decline) throws Exception {
        var game = initAndCreateGame();
        Player one = game.getPlayers().get(0), two = game.getPlayers().get(1);
        one.setLife(20, null);
        two.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, one);
        String fetch = row.get("name").getAsString();
        String selected = decline ? null : input.get("choose").getAsString();
        var library = Arrays.asList(JSON.fromJson(input.get("library"), String[].class));
        var result = new JsonObject();
        one.dangerouslySetController(new PlayerControllerAi(game, one, one.getLobbyPlayer()) {
            @Override
            public Card chooseSingleCardForZoneChange(ZoneType destination, List<ZoneType> origin,
                    SpellAbility ability, CardCollection choices, DelayedReveal reveal,
                    String prompt, boolean optional, Player decider) {
                assertSame(decider, one);
                assertEquals(destination, ZoneType.Battlefield);
                assertEquals(origin, List.of(ZoneType.Library));
                assertFalse(result.has("candidates"));
                result.add("candidates", JSON.toJsonTree(choices.stream().map(Card::getName).sorted().toList()));
                if (decline) {
                    result.add("selected", JSON.toJsonTree(null));
                    return null;
                }
                Card card = choices.stream().filter(c -> c.getName().equals(selected)).findFirst().orElseThrow();
                result.addProperty("selected", card.getName());
                return card;
            }

            @Override
            public ImmutablePair<CardCollection, CardCollection> arrangeForSurveil(CardCollection top) {
                assertFalse(result.has("surveil"));
                result.add("surveil", JSON.toJsonTree(top.stream().map(Card::getName).toList()));
                return new ImmutablePair<>(new CardCollection(top), new CardCollection());
            }
        });

        Card source = addCardToZone(fetch, one, ZoneType.Battlefield);
        for (String card : library) addCardToZone(card, one, ZoneType.Library);
        assertEquals(names(one, ZoneType.Library), library);
        SpellAbility ability = source.getSpellAbilities().stream()
                .filter(a -> a.getApi() == ApiType.ChangeZone).findFirst().orElseThrow();
        ability.setActivatingPlayer(one);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(one, ability, playing -> {}));
        assertTrue(names(one, ZoneType.Battlefield).isEmpty());
        result.add("activation", JSON.toJsonTree(List.of(one.getLife(), two.getLife(),
                game.getStack().size(), names(one, ZoneType.Graveyard), names(one, ZoneType.Library).size())));
        assertFalse(result.has("candidates"));

        // Supply zero-valued random draws to the real Collections.shuffle.
        Random previous = MyRandom.getRandom();
        MyRandom.setRandom(new Random() {
            @Override public int nextInt() { return 0; }
        });
        try {
            game.getStack().resolveStack();
            assertEquals(MyRandom.callCount(), library.size() - (decline ? 1L : 2L));
            result.addProperty("shuffle_calls", 1);
        } finally {
            MyRandom.setRandom(previous);
        }

        game.getAction().checkStateEffects(false, new java.util.HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
        result.addProperty("entry_stack", game.getStack().size());
        result.add("battlefield", JSON.toJsonTree(one.getCardsIn(ZoneType.Battlefield).stream()
                .map(c -> c.getName() + "|" + c.isTapped()).toList()));
        assertFalse(result.has("surveil"));
        GameSimulator.resolveStack(game, two);
        assertEquals(game.getStack().size(), 0);
        result.add("library", JSON.toJsonTree(names(one, ZoneType.Library)));
        String branch = decline ? "decline" : "falls";
        Files.writeString(Path.of(System.getProperty("magicai.output"), row.get("ticket").getAsString()
                + "-" + branch + ".json"), JSON.toJson(result));
    }
}
