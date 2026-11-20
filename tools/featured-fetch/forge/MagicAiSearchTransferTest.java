package forge.ai.simulation;

import com.google.common.eventbus.Subscribe;
import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.LobbyPlayerAi;
import forge.ai.PlayerControllerAi;
import forge.card.CardRarity;
import forge.card.CardRules;
import forge.deck.Deck;
import forge.game.Game;
import forge.game.GameRules;
import forge.game.GameStage;
import forge.game.GameType;
import forge.game.Match;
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
import forge.game.player.PlayerController;
import forge.game.player.RegisteredPlayer;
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

public class MagicAiSearchTransferTest extends AITest {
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
        private int taps;
        private final List<String> shuffles = new ArrayList<>();

        EventTrace(Card fetch) {
            fetchId = fetch.getId();
        }

        @Subscribe public void tap(GameEventCardTapped event) {
            if (event.card().getId() == fetchId && event.tapped()) taps++;
        }

        @Subscribe public void shuffle(GameEventShuffle event) {
            shuffles.add(event.player().getName());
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
        addFixtureEnchantment(owner, List.of("Name:" + window.get("limiter").getAsString(), "ManaCost:0", "Types:Enchantment",
                "S:Mode$ Continuous | Affected$ Player.Opponent | AddKeyword$ LimitSearchLibrary"
                        + " | Description$ Opponents search only the top four cards of a library.",
                "Oracle:Opponents search only the top four cards of a library."));
    }

    private static void addKeeper(Player owner, String name) {
        addFixtureEnchantment(owner, List.of("Name:" + name, "ManaCost:0", "Types:Enchantment",
                "S:Mode$ Continuous | Affected$ Opponent | ControlOpponentsSearchingLibrary$ You"
                        + " | Description$ You control your opponents while they're searching their libraries.",
                "Oracle:You control your opponents while they're searching their libraries."));
    }

    private static void addFixtureEnchantment(Player owner, List<String> script) {
        var rules = new CardRules.Reader();
        script.forEach(rules::parseLine);
        Card card = Card.fromPaperCard(new PaperCard(rules.getCard(), "BFZ", CardRarity.Common), owner);
        card.setGameTimestamp(owner.getGame().getNextTimestamp());
        owner.getZone(ZoneType.Battlefield).add(card);
    }

    private static void update(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static Game newGame(LobbyPlayerAi searcher, LobbyPlayerAi opponent) {
        var players = List.of(new RegisteredPlayer(new Deck()).setPlayer(searcher),
                new RegisteredPlayer(new Deck()).setPlayer(opponent));
        var rules = new GameRules(GameType.Constructed);
        var game = new Game(players, rules, new Match(rules, players, "Transferred fetch"));
        game.setAge(GameStage.Play);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, game.getPlayers().get(0));
        game.getPhaseHandler().onStackResolved();
        return game;
    }

    private record ChoiceTrace(String selection, JsonObject result, List<JsonObject> callbacks,
                               List<String> confirmations) {
        PlayerController controller(Player subject, LobbyPlayerAi receiver) {
            return new PlayerControllerAi(subject.getGame(), subject, receiver) {
                @Override public Card chooseSingleCardForZoneChange(ZoneType destination, List<ZoneType> origin,
                        SpellAbility ability, CardCollection choices, DelayedReveal reveal,
                        String prompt, boolean optional, Player decider) {
                    assertEquals(destination, ZoneType.Battlefield);
                    assertEquals(origin, List.of(ZoneType.Library));
                    var call = new JsonObject();
                    call.addProperty("chooser", receiver.getName());
                    call.addProperty("decision_player", decider.getName());
                    call.addProperty("ability_controller", ability.getActivatingPlayer().getName());
                    call.addProperty("controlling_player", subject.getControllingPlayer() == null
                            ? null : subject.getControllingPlayer().getName());
                    call.add("candidates", JSON.toJsonTree(choices.stream().map(Card::getName).sorted().toList()));
                    call.add("looked_at", reveal == null ? JSON.toJsonTree(null) : JSON.toJsonTree(
                            reveal.getCards().stream().map(CardView::getName).sorted().toList()));
                    call.add("library_owners", JSON.toJsonTree(reveal == null ? List.of()
                            : List.of(reveal.getOwner().getName())));
                    call.addProperty("optional", optional);
                    callbacks.add(call);
                    if (selection == null) return null;
                    Card card = choices.stream().filter(c -> c.getName().equals(selection)).findFirst().orElse(null);
                    if (card != null) result.addProperty("selected", card.getName());
                    return card;
                }

                @Override public boolean confirmAction(SpellAbility ability, PlayerActionConfirmMode mode,
                        String message, List<String> options, Card card, Map<String, Object> params) {
                    if (mode == PlayerActionConfirmMode.ChangeZoneGeneral) {
                        confirmations.add(receiver.getName());
                        return true;
                    }
                    return super.confirmAction(ability, mode, message, options, card, params);
                }
            };
        }
    }

    @Test(dataProvider = "cases")
    public void search(JsonObject window, JsonObject branch, JsonObject fetch) throws Exception {
        String selection = JSON.fromJson(branch.get("choose"), String.class);
        var result = new JsonObject();
        var callbacks = new ArrayList<JsonObject>();
        var confirmations = new ArrayList<String>();
        var trace = new ChoiceTrace(selection, result, callbacks, confirmations);
        var searcher = new LobbyPlayerAi("searcher", null);
        var opponent = new LobbyPlayerAi("opponent", null) {
            @Override public PlayerController createMindSlaveController(Player master, Player slave) {
                assertSame(master.getLobbyPlayer(), this);
                return trace.controller(slave, this);
            }
        };
        Game game = newGame(searcher, opponent);
        Player one = game.getPlayers().get(0), two = game.getPlayers().get(1);
        one.setLife(20, null);
        two.setLife(20, null);
        one.dangerouslySetController(trace.controller(one, searcher));
        two.dangerouslySetController(trace.controller(two, opponent));

        Card source = addCardToZone(fetch.get("name").getAsString(), one, ZoneType.Battlefield);
        var library = strings(branch, "library");
        for (String card : library) addCardToZone(card, one, ZoneType.Library);
        for (String card : strings(window, "opponent_library")) addCardToZone(card, two, ZoneType.Library);
        addAperture(two, window);
        String keeper = read("magicai.transfer").get("controller_effect").getAsString();
        addKeeper(two, keeper);
        update(game);
        assertEquals(names(one, ZoneType.Library), library);
        assertTrue(one.hasKeyword("LimitSearchLibrary"));
        assertFalse(two.hasKeyword("LimitSearchLibrary"));
        var events = new EventTrace(source);
        game.subscribeToEvents(events);

        SpellAbility ability = source.getSpellAbilities().stream()
                .filter(a -> a.getApi() == ApiType.ChangeZone).findFirst().orElseThrow();
        ability.setActivatingPlayer(one);
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(one, ability, playing -> {}));
        assertTrue(names(one, ZoneType.Battlefield).isEmpty());
        assertTrue(callbacks.isEmpty());
        assertTrue(events.shuffles.isEmpty());
        result.addProperty("ability_controller", game.getStack().peekAbility().getActivatingPlayer().getName());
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
        result.add("shuffles", JSON.toJsonTree(events.shuffles));
        result.addProperty("control_restored", one.getControllingPlayer() == null);
        result.addProperty("entry_stack", game.getStack().size());
        String limiter = window.get("limiter").getAsString();
        var lands = game.getCardsIn(ZoneType.Battlefield).stream()
                .filter(card -> !card.getName().equals(keeper) && !card.getName().equals(limiter)).toList();
        result.add("battlefield", JSON.toJsonTree(lands.stream()
                .map(card -> card.getName() + "|" + card.isTapped()).sorted().toList()));
        result.addProperty("selected_owner", lands.isEmpty() ? null : lands.get(0).getOwner().getName());
        result.addProperty("selected_controller",
                lands.isEmpty() ? null : lands.get(0).getController().getName());
        result.add("library", JSON.toJsonTree(names(one, ZoneType.Library)));
        result.add("opponent_library", JSON.toJsonTree(names(two, ZoneType.Library)));
        result.add("life", JSON.toJsonTree(List.of(one.getLife(), two.getLife())));
        result.add("graveyard", JSON.toJsonTree(List.of(names(one, ZoneType.Graveyard), names(two, ZoneType.Graveyard))));
        String name = fetch.get("ticket").getAsString() + "-" + branch.get("branch").getAsString();
        Files.writeString(Path.of(System.getProperty("magicai.output"), name + ".json"), JSON.toJson(result));
    }
}
