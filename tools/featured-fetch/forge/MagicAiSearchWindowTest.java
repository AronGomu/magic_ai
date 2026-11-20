package forge.ai.simulation;

import com.google.common.eventbus.Subscribe;
import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.CardRarity;
import forge.card.CardRules;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardView;
import forge.game.event.GameEventCardTapped;
import forge.game.event.GameEventShuffle;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.player.PlayerActionConfirmMode;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import forge.item.PaperCard;
import forge.util.MyRandom;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Random;

import static org.testng.Assert.*;

public class MagicAiSearchWindowTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().setPrettyPrinting().create();

    private static JsonObject read(String property) throws Exception {
        return JsonParser.parseString(Files.readString(Path.of(System.getProperty(property)))).getAsJsonObject();
    }

    @DataProvider
    public Object[][] cases() throws Exception {
        var input = read("magicai.fixture");
        var window = read("magicai.window");
        var cases = new ArrayList<Object[]>();
        input.getAsJsonArray("fetches").forEach(fetch -> window.getAsJsonArray("cases")
                .forEach(branch -> cases.add(new Object[] {window, branch.getAsJsonObject(), fetch.getAsJsonObject()})));
        return cases.toArray(Object[][]::new);
    }

    public static final class EventTrace {
        private final int fetchId;
        private final int searcherId;
        private int taps;
        private int shuffles;
        private int otherShuffles;

        EventTrace(Card fetch, Player searcher) {
            fetchId = fetch.getId();
            searcherId = searcher.getId();
        }

        @Subscribe public void tap(GameEventCardTapped event) {
            if (event.card().getId() == fetchId && event.tapped()) taps++;
        }

        @Subscribe public void shuffle(GameEventShuffle event) {
            if (event.player().getId() == searcherId) shuffles++;
            else otherShuffles++;
        }
    }

    private static List<String> strings(JsonObject fixture, String key) {
        return Arrays.asList(JSON.fromJson(fixture.get(key), String[].class));
    }

    private static List<String> names(Player player, ZoneType zone) {
        return player.getCardsIn(zone).stream().map(Card::getName).toList();
    }

    private static void addAperture(Player owner, JsonObject window) {
        // Forge's stock search-limit keyword evaluates exactly the top four cards.
        assertEquals(window.get("window").getAsInt(), 4);
        var rules = new CardRules.Reader();
        List.of("Name:" + window.get("limiter").getAsString(), "ManaCost:0", "Types:Enchantment",
                "S:Mode$ Continuous | Affected$ Player.Opponent | AddKeyword$ LimitSearchLibrary"
                        + " | Description$ Opponents search only the top four cards of a library.",
                "Oracle:Opponents search only the top four cards of a library.").forEach(rules::parseLine);
        Card card = Card.fromPaperCard(new PaperCard(rules.getCard(), "BFZ", CardRarity.Common), owner);
        card.setGameTimestamp(owner.getGame().getNextTimestamp());
        owner.getZone(ZoneType.Battlefield).add(card);
    }

    private static void update(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    @Test(dataProvider = "cases")
    public void search(JsonObject window, JsonObject branch, JsonObject fetch) throws Exception {
        Game game = initAndCreateGame();
        Player one = game.getPlayers().get(0), two = game.getPlayers().get(1);
        one.setLife(20, null);
        two.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, one);
        String selection = JSON.fromJson(branch.get("choose"), String.class);
        var result = new JsonObject();
        var callbacks = new ArrayList<JsonObject>();
        var confirmations = new ArrayList<String>();
        one.dangerouslySetController(new PlayerControllerAi(game, one, one.getLobbyPlayer()) {
            @Override public Card chooseSingleCardForZoneChange(ZoneType destination, List<ZoneType> origin,
                    SpellAbility ability, CardCollection choices, DelayedReveal reveal,
                    String prompt, boolean optional, Player decider) {
                assertSame(decider, one);
                assertEquals(destination, ZoneType.Battlefield);
                assertEquals(origin, List.of(ZoneType.Library));
                var call = new JsonObject();
                call.add("candidates", JSON.toJsonTree(choices.stream().map(Card::getName).sorted().toList()));
                call.add("looked_at", reveal == null ? JSON.toJsonTree(null) : JSON.toJsonTree(
                        reveal.getCards().stream().map(CardView::getName).sorted().toList()));
                call.addProperty("optional", optional);
                callbacks.add(call);
                if (selection == null) return null;
                Card card = choices.stream().filter(c -> c.getName().equals(selection)).findFirst().orElseThrow();
                result.addProperty("selected", card.getName());
                return card;
            }

            @Override public boolean confirmAction(SpellAbility ability, PlayerActionConfirmMode mode,
                    String message, List<String> options, Card card, Map<String, Object> params) {
                if (mode == PlayerActionConfirmMode.ChangeZoneGeneral) {
                    confirmations.add(mode.name());
                    return true;
                }
                return super.confirmAction(ability, mode, message, options, card, params);
            }
        });

        Card source = addCardToZone(fetch.get("name").getAsString(), one, ZoneType.Battlefield);
        var library = strings(branch, "library");
        for (String card : library) addCardToZone(card, one, ZoneType.Library);
        for (String card : strings(window, "opponent_library")) addCardToZone(card, two, ZoneType.Library);
        addAperture(two, window);
        update(game);
        assertEquals(names(one, ZoneType.Library), library);
        assertTrue(one.hasKeyword("LimitSearchLibrary"));
        assertFalse(two.hasKeyword("LimitSearchLibrary"));
        var events = new EventTrace(source, one);
        game.subscribeToEvents(events);

        SpellAbility ability = source.getSpellAbilities().stream()
                .filter(a -> a.getApi() == ApiType.ChangeZone).findFirst().orElseThrow();
        ability.setActivatingPlayer(one);
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(one, ability, playing -> {}));
        assertTrue(names(one, ZoneType.Battlefield).isEmpty());
        assertTrue(callbacks.isEmpty());
        assertEquals(events.shuffles, 0);
        result.add("activation", JSON.toJsonTree(List.of(one.getLife(), two.getLife(),
                game.getStack().size(), names(one, ZoneType.Graveyard), names(one, ZoneType.Library).size())));

        int searchesBefore = one.getLibrarySearched();
        Random previous = MyRandom.getRandom();
        var preShuffle = new ArrayList<String>();
        MyRandom.setRandom(new Random() {
            @Override public int nextInt() {
                if (preShuffle.isEmpty()) preShuffle.addAll(names(one, ZoneType.Library));
                return 0;
            }
        });
        try {
            game.getStack().resolveStack();
            result.addProperty("shuffle_draws", MyRandom.callCount());
        } finally {
            MyRandom.setRandom(previous);
        }
        update(game);
        result.add("pre_shuffle_library", JSON.toJsonTree(preShuffle));
        result.add("search_callbacks", JSON.toJsonTree(callbacks));
        result.add("confirmations", JSON.toJsonTree(confirmations));
        result.addProperty("library_searches", one.getLibrarySearched() - searchesBefore);
        if (!result.has("selected")) result.add("selected", JSON.toJsonTree(null));
        result.addProperty("tap_calls", events.taps);
        result.addProperty("shuffle_calls", events.shuffles);
        result.addProperty("opponent_shuffle_calls", events.otherShuffles);
        result.addProperty("entry_stack", game.getStack().size());
        result.add("battlefield", JSON.toJsonTree(one.getCardsIn(ZoneType.Battlefield).stream()
                .map(c -> c.getName() + "|" + c.isTapped()).toList()));
        result.add("library", JSON.toJsonTree(names(one, ZoneType.Library)));
        result.add("opponent_library", JSON.toJsonTree(names(two, ZoneType.Library)));
        result.add("life", JSON.toJsonTree(List.of(one.getLife(), two.getLife())));
        result.add("graveyard", JSON.toJsonTree(List.of(names(one, ZoneType.Graveyard), names(two, ZoneType.Graveyard))));
        String name = fetch.get("ticket").getAsString() + "-" + branch.get("branch").getAsString();
        Files.writeString(Path.of(System.getProperty("magicai.output"), name + ".json"), JSON.toJson(result));
    }
}
