package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.common.SimpleStaticAbility;
import mage.abilities.effects.ReplacementEffectImpl;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.CardType;
import mage.constants.Duration;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.events.GameEvent;
import mage.players.Player;
import mage.target.TargetCard;
import mage.target.common.TargetCardInLibrary;
import mage.util.RandomUtil;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Random;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiSearchWindowTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().setPrettyPrinting().create();
    private final JsonObject window;
    private final JsonObject branch;
    private final String name;
    private final String fetch;
    private final String selection;
    private final JsonObject result = new JsonObject();
    private int searches;
    private int shuffles;

    public MagicAiSearchWindowTest(JsonObject window, JsonObject branch, JsonObject fetch) {
        this.window = window;
        this.branch = branch;
        this.name = fetch.get("ticket").getAsString() + "-" + branch.get("branch").getAsString();
        this.fetch = fetch.get("name").getAsString();
        this.selection = JSON.fromJson(branch.get("choose"), String.class);
    }

    private static JsonObject read(String property) throws Exception {
        return JsonParser.parseString(new String(Files.readAllBytes(Paths.get(System.getProperty(property))),
                StandardCharsets.UTF_8)).getAsJsonObject();
    }

    @Parameterized.Parameters(name = "{index}")
    public static List<Object[]> cases() throws Exception {
        JsonObject input = read("magicai.fixture"), window = read("magicai.window");
        List<Object[]> cases = new ArrayList<>();
        input.getAsJsonArray("fetches").forEach(fetch -> window.getAsJsonArray("cases")
                .forEach(branch -> cases.add(new Object[] {window, branch.getAsJsonObject(), fetch.getAsJsonObject()})));
        return cases;
    }

    // Archive Aperture changes the native search event. The library and chooser remain engine-owned.
    private static final class ApertureEffect extends ReplacementEffectImpl {
        private final int limit;

        ApertureEffect(int limit) {
            super(Duration.WhileOnBattlefield, Outcome.Benefit);
            this.limit = limit;
            staticText = "If an opponent would search a library, they search only its top " + limit + " cards instead";
        }

        private ApertureEffect(ApertureEffect other) {
            super(other);
            this.limit = other.limit;
        }

        @Override public ApertureEffect copy() { return new ApertureEffect(this); }

        @Override public boolean checksEventType(GameEvent event, Game game) {
            return event.getType() == GameEvent.EventType.SEARCH_LIBRARY;
        }

        @Override public boolean applies(GameEvent event, Ability source, Game game) {
            Player controller = game.getPlayer(source.getControllerId());
            return controller != null && game.isOpponent(controller, event.getPlayerId());
        }

        @Override public boolean replaceEvent(GameEvent event, Ability source, Game game) {
            event.setAmount(Math.min(event.getAmount(), limit));
            return false;
        }
    }

    private class TracePlayer extends TestPlayer {
        TracePlayer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        TracePlayer(TracePlayer other) { super(other); }
        @Override public TestPlayer copy() { return new TracePlayer(this); }

        @Override public boolean priority(Game game) {
            captureActivation(game);
            boolean answer = super.priority(game);
            captureActivation(game);
            return answer;
        }

        @Override public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target,
                Ability source, Game game) {
            if (!(target.getOriginalTarget() instanceof TargetCardInLibrary)) {
                return super.chooseTarget(outcome, cards, target, source, game);
            }
            assertEquals(playerA.getId(), getId());
            assertTrue(result.has("activation"));
            assertEquals(0, shuffles);
            searches++;
            result.add("looked_at", JSON.toJsonTree(cards.getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList())));
            result.add("candidates", JSON.toJsonTree(target.possibleTargets(getId(), source, game, cards)
                    .stream().map(id -> game.getCard(id).getName()).sorted().collect(Collectors.toList())));
            if (selection == null) {
                result.add("selected", JSON.toJsonTree(null));
                return false;
            }
            assertTrue(super.chooseTarget(outcome, cards, target, source, game));
            result.addProperty("selected", game.getCard(target.getFirstTarget()).getName());
            return true;
        }

        @Override public void shuffleLibrary(Ability source, Game game) {
            assertEquals(playerA.getId(), getId());
            List<String> before = library(this, game);
            result.add("pre_shuffle_library", JSON.toJsonTree(before));
            long seed = 0;
            while (!allZero(seed, before.size())) seed++;
            RandomUtil.setSeed(seed);
            result.addProperty("shuffle_seed", seed);
            super.shuffleLibrary(source, game);
            shuffles++;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new TracePlayer(name, range);
    }

    private static boolean allZero(long seed, int size) {
        Random random = new Random(seed);
        for (int bound = size; bound > 1; bound--) {
            if (random.nextInt(bound) != 0) return false;
        }
        return true;
    }

    private static List<String> strings(JsonObject fixture, String key) {
        return Arrays.asList(JSON.fromJson(fixture.get(key), String[].class));
    }

    private static List<String> library(Player player, Game game) {
        return player.getLibrary().getCards(game).stream().map(Card::getName).collect(Collectors.toList());
    }

    private static List<String> graveyard(Player player, Game game) {
        return player.getGraveyard().getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList());
    }

    private void captureActivation(Game game) {
        Player one = game.getPlayer(playerA.getId()), two = game.getPlayer(playerB.getId());
        if (!result.has("activation") && one.getLife() == 19 && game.getStack().size() == 1) {
            assertTrue(game.getBattlefield().getAllActivePermanents(playerA.getId()).isEmpty());
            assertEquals(strings(branch, "library"), library(one, game));
            result.add("activation", JSON.toJsonTree(Arrays.asList(one.getLife(), two.getLife(),
                    game.getStack().size(), graveyard(one, game), one.getLibrary().size())));
        }
    }

    private void setupLibrary(TestPlayer player, List<String> cards) {
        removeAllCardsFromLibrary(player);
        for (int i = cards.size() - 1; i >= 0; i--) addCard(Zone.LIBRARY, player, cards.get(i));
    }

    @Test public void search() throws Exception {
        skipInitShuffling();
        setupLibrary(playerA, strings(branch, "library"));
        setupLibrary(playerB, strings(window, "opponent_library"));
        addCard(Zone.BATTLEFIELD, playerA, fetch);
        addCustomCardWithAbility(window.get("limiter").getAsString(), playerB,
                new SimpleStaticAbility(new ApertureEffect(window.get("window").getAsInt())), null,
                CardType.ENCHANTMENT, "{0}", Zone.BATTLEFIELD);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life");
        if (selection != null) addTarget(playerA, selection);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        Player one = game.getPlayer(playerA.getId()), two = game.getPlayer(playerB.getId());
        if (!result.has("selected")) result.add("selected", JSON.toJsonTree(null));
        result.addProperty("search_callbacks", searches);
        result.addProperty("shuffle_calls", shuffles);
        result.addProperty("entry_stack", game.getStack().size());
        result.add("battlefield", JSON.toJsonTree(game.getBattlefield().getAllActivePermanents(playerA.getId())
                .stream().map(card -> card.getName() + "|" + card.isTapped()).collect(Collectors.toList())));
        result.add("library", JSON.toJsonTree(library(one, game)));
        result.add("opponent_library", JSON.toJsonTree(library(two, game)));
        result.add("life", JSON.toJsonTree(Arrays.asList(one.getLife(), two.getLife())));
        result.add("graveyard", JSON.toJsonTree(Arrays.asList(graveyard(one, game), graveyard(two, game))));
        Files.write(Paths.get(System.getProperty("magicai.output"), name + ".json"),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
