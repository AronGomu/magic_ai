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
import forge.game.event.GameEventCardTapped;
import forge.game.event.GameEventShuffle;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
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
import java.util.Random;

import static org.testng.Assert.*;

public class MagicAiForbiddenFetchTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().setPrettyPrinting().create();

    private static JsonObject read(String property) throws Exception {
        return JsonParser.parseString(Files.readString(Path.of(System.getProperty(property)))).getAsJsonObject();
    }

    @DataProvider
    public Object[][] cases() throws Exception {
        var input = read("magicai.fixture");
        var prohibition = read("magicai.prohibition");
        var cases = new ArrayList<Object[]>();
        input.getAsJsonArray("fetches").forEach(element -> {
            var row = element.getAsJsonObject();
            cases.add(new Object[] {input, prohibition, row, false});
            if (row.get("ticket").equals(prohibition.get("reopen"))) {
                cases.add(new Object[] {input, prohibition, row, true});
            }
        });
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

    private static Card original(Player owner, ZoneType zone, String... script) {
        var rules = new CardRules.Reader();
        Arrays.stream(script).forEach(rules::parseLine);
        Card card = Card.fromPaperCard(new PaperCard(rules.getCard(), "BFZ", CardRarity.Common), owner);
        card.setGameTimestamp(owner.getGame().getNextTimestamp());
        owner.getZone(zone).add(card);
        return card;
    }

    private static void play(Player player, SpellAbility ability, Card target) {
        ability.setActivatingPlayer(player);
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability, playing -> {
            if (target != null) {
                assertTrue(playing.canTarget(target));
                playing.resetTargets();
                playing.getTargets().add(target);
            }
        }));
    }

    private static void update(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    @Test(dataProvider = "cases")
    public void search(JsonObject input, JsonObject prohibition, JsonObject row, boolean reopen) throws Exception {
        var game = initAndCreateGame();
        Player one = game.getPlayers().get(0), two = game.getPlayers().get(1);
        one.setLife(20, null);
        two.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, one);

        String fetch = row.get("name").getAsString();
        String gateName = prohibition.get("gate").getAsString();
        String selection = prohibition.get("choose").getAsString();
        var library = strings(input, "library");
        var opponentLibrary = strings(prohibition, "opponent_library");
        var result = new JsonObject();
        var callbacks = new ArrayList<JsonObject>();
        one.dangerouslySetController(new PlayerControllerAi(game, one, one.getLobbyPlayer()) {
            @Override public Card chooseSingleCardForZoneChange(ZoneType destination, List<ZoneType> origin,
                    SpellAbility ability, CardCollection choices, DelayedReveal reveal,
                    String prompt, boolean optional, Player decider) {
                assertSame(decider, one);
                assertEquals(destination, ZoneType.Battlefield);
                assertEquals(origin, List.of(ZoneType.Library));
                var call = new JsonObject();
                call.add("candidates", JSON.toJsonTree(choices.stream().map(Card::getName).sorted().toList()));
                call.addProperty("delayed_reveal", reveal != null);
                callbacks.add(call);
                if (choices.isEmpty() && reveal == null) {
                    return super.chooseSingleCardForZoneChange(destination, origin, ability,
                            choices, reveal, prompt, optional, decider);
                }
                Card card = choices.stream().filter(c -> c.getName().equals(selection)).findFirst().orElseThrow();
                result.addProperty("selected", card.getName());
                return card;
            }
        });

        Card source = addCardToZone(fetch, one, ZoneType.Battlefield);
        for (String card : library) addCardToZone(card, one, ZoneType.Library);
        for (String card : opponentLibrary) addCardToZone(card, two, ZoneType.Library);
        Card gate = original(two, ZoneType.Battlefield, "Name:" + gateName, "ManaCost:0", "Types:Enchantment",
                "S:Mode$ Continuous | Affected$ Opponent | AddKeyword$ CantSearchLibrary"
                        + " | Description$ Your opponents can't search libraries.",
                "Oracle:Your opponents can't search libraries.");
        Card remover = original(one, ZoneType.Hand, "Name:" + prohibition.get("remover").getAsString(),
                "ManaCost:0", "Types:Instant",
                "A:SP$ Destroy | Cost$ 0 | ValidTgts$ Permanent | SpellDescription$ Destroy target permanent.",
                "Oracle:Destroy target permanent.");
        update(game);
        assertEquals(names(one, ZoneType.Library), library);
        assertTrue(one.hasKeyword("CantSearchLibrary"));
        assertFalse(two.hasKeyword("CantSearchLibrary"));
        var events = new EventTrace(source, one);
        game.subscribeToEvents(events);

        SpellAbility ability = source.getSpellAbilities().stream()
                .filter(a -> a.getApi() == ApiType.ChangeZone).findFirst().orElseThrow();
        play(one, ability, null);
        assertEquals(events.taps, 1);
        assertTrue(names(one, ZoneType.Battlefield).isEmpty());
        result.add("activation", JSON.toJsonTree(List.of(one.getLife(), two.getLife(),
                game.getStack().size(), names(one, ZoneType.Graveyard), names(one, ZoneType.Library).size())));
        assertTrue(callbacks.isEmpty());
        assertEquals(events.shuffles, 0);
        if (reopen) {
            play(one, remover.getFirstSpellAbility(), gate);
            result.addProperty("response_stack", game.getStack().size());
            game.getStack().resolveStack();
            update(game);
        } else {
            result.add("response_stack", JSON.toJsonTree(null));
        }
        assertEquals(game.getStack().size(), 1);
        assertEquals(one.hasKeyword("CantSearchLibrary"), !reopen);
        result.addProperty("gate_on_battlefield_before_fetch", names(two, ZoneType.Battlefield).contains(gateName));
        assertTrue(callbacks.isEmpty());
        assertEquals(events.shuffles, 0);

        int searchesBefore = one.getLibrarySearched();
        Random previous = MyRandom.getRandom();
        MyRandom.setRandom(new Random() {
            @Override public int nextInt() { return 0; }
        });
        try {
            game.getStack().resolveStack();
            result.addProperty("shuffle_draws", MyRandom.callCount());
        } finally {
            MyRandom.setRandom(previous);
        }
        update(game);
        result.add("search_callbacks", JSON.toJsonTree(callbacks));
        result.add("candidates", callbacks.isEmpty() ? JSON.toJsonTree(List.of()) : callbacks.get(0).get("candidates"));
        result.addProperty("private_search_offer", callbacks.stream().anyMatch(call ->
                call.get("delayed_reveal").getAsBoolean() || !call.getAsJsonArray("candidates").isEmpty()));
        result.addProperty("library_searches", one.getLibrarySearched() - searchesBefore);
        if (!result.has("selected")) result.add("selected", JSON.toJsonTree(null));
        result.addProperty("shuffle_calls", events.shuffles);
        result.addProperty("entry_stack", game.getStack().size());
        result.add("battlefield", JSON.toJsonTree(one.getCardsIn(ZoneType.Battlefield).stream()
                .map(c -> c.getName() + "|" + c.isTapped()).toList()));
        result.add("library", JSON.toJsonTree(names(one, ZoneType.Library)));
        result.add("opponent_library", JSON.toJsonTree(names(two, ZoneType.Library)));
        result.add("life", JSON.toJsonTree(List.of(one.getLife(), two.getLife())));
        result.add("graveyard", JSON.toJsonTree(List.of(names(one, ZoneType.Graveyard).stream().sorted().toList(),
                names(two, ZoneType.Graveyard).stream().sorted().toList())));
        String ticket = row.get("ticket").getAsString();
        Files.writeString(Path.of(System.getProperty("magicai.output"), ticket + (reopen ? "-reopen" : "-blocked") + ".json"),
                JSON.toJson(result));
        assertEquals(events.shuffles, 1);
        assertEquals(events.otherShuffles, 0);
        assertEquals(game.getStack().size(), 0);
    }
}
