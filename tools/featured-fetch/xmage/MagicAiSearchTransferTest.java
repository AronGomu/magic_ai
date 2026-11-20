package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.MageObject;
import mage.abilities.Ability;
import mage.abilities.common.SimpleStaticAbility;
import mage.abilities.effects.ReplacementEffectImpl;
import mage.abilities.effects.common.replacement.YouControlYourOpponentsWhileSearchingReplacementEffect;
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
import mage.game.permanent.Permanent;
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
import java.util.Map;
import java.util.Optional;
import java.util.Random;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiSearchTransferTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().setPrettyPrinting().create();
    private final JsonObject window;
    private final JsonObject branch;
    private final String name;
    private final String fetch;
    private final String selection;
    private final JsonObject result = new JsonObject();
    private final List<JsonObject> searches = new ArrayList<>();
    private final List<String> controllers = new ArrayList<>();
    private final List<String> shuffles = new ArrayList<>();
    private final List<String> replacementDecisions = new ArrayList<>();

    public MagicAiSearchTransferTest(JsonObject window, JsonObject branch, JsonObject fetch) {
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

        @Override public int chooseReplacementEffect(Map<String, String> effects, Map<String, MageObject> objects,
                Game game) {
            replacementDecisions.add(role(getId()));
            // Both modifiers apply to SEARCH_LIBRARY. Their order does not affect these cases.
            return 0;
        }

        @Override public boolean chooseUse(Outcome outcome, String message, String secondMessage,
                String trueText, String falseText, Ability source, Game game) {
            if ("Continue".equals(trueText) && "Wait".equals(falseText)) {
                controllers.add(role(getId()));
                return true;
            }
            return super.chooseUse(outcome, message, secondMessage, trueText, falseText, source, game);
        }

        @Override public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target,
                Ability source, Game game) {
            if (!(target.getOriginalTarget() instanceof TargetCardInLibrary)) {
                return super.chooseTarget(outcome, cards, target, source, game);
            }
            List<Card> offered = target.possibleTargets(target.getAffectedAbilityControllerId(getId()), source, game, cards)
                    .stream().map(game::getCard).collect(Collectors.toList());
            JsonObject payload = new JsonObject();
            payload.addProperty("chooser", role(getId()));
            payload.addProperty("ability_controller", role(source.getControllerId()));
            payload.addProperty("optional", !target.isRequired());
            payload.add("looked_at", JSON.toJsonTree(cards.getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList())));
            payload.add("library_owners", JSON.toJsonTree(cards.getCards(game).stream()
                    .map(card -> role(card.getOwnerId())).distinct().sorted().collect(Collectors.toList())));
            payload.add("candidates", JSON.toJsonTree(offered.stream()
                    .map(Card::getName).sorted().collect(Collectors.toList())));
            searches.add(payload);

            if (selection == null) return false;
            Optional<Card> selected = offered.stream().filter(card -> card.getName().equals(selection)).findFirst();
            if (!selected.isPresent()) return false;
            target.addTarget(selected.get().getId(), source, game);
            result.addProperty("selected", selected.get().getName());
            return true;
        }

        @Override public void shuffleLibrary(Ability source, Game game) {
            shuffles.add(role(getId()));
            List<String> before = library(this, game);
            long seed = 0;
            while (!allZero(seed, before.size())) seed++;
            RandomUtil.setSeed(seed);
            result.addProperty("shuffle_seed", seed);
            result.add("pre_shuffle_library", JSON.toJsonTree(before));
            super.shuffleLibrary(source, game);
        }
    }

    private String role(UUID id) {
        if (playerA.getId().equals(id)) return "searcher";
        if (playerB.getId().equals(id)) return "opponent";
        return null;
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
            result.addProperty("ability_controller", role(game.getStack().peek().getControllerId()));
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

        String keeper = read("magicai.transfer").get("controller_effect").getAsString();
        addCustomCardWithAbility(keeper, playerB,
                new SimpleStaticAbility(new YouControlYourOpponentsWhileSearchingReplacementEffect()), null,
                CardType.ENCHANTMENT, "{0}", Zone.BATTLEFIELD);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life");
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        Player one = game.getPlayer(playerA.getId()), two = game.getPlayer(playerB.getId());
        if (!result.has("selected")) result.add("selected", JSON.toJsonTree(null));
        result.add("search_callbacks", JSON.toJsonTree(searches));
        result.add("replacement_decisions", JSON.toJsonTree(replacementDecisions));
        result.add("control_confirmations", JSON.toJsonTree(controllers));
        result.add("shuffles", JSON.toJsonTree(shuffles));
        result.addProperty("control_restored", one.getTurnControlledBy().equals(one.getId()));
        result.addProperty("entry_stack", game.getStack().size());
        String limiter = window.get("limiter").getAsString();
        List<Permanent> lands = game.getBattlefield().getAllActivePermanents().stream()
                .filter(card -> !card.getName().equals(keeper) && !card.getName().equals(limiter))
                .collect(Collectors.toList());
        result.add("battlefield", JSON.toJsonTree(lands.stream()
                .map(card -> card.getName() + "|" + card.isTapped()).sorted().collect(Collectors.toList())));
        result.addProperty("selected_owner", lands.isEmpty() ? null : role(lands.get(0).getOwnerId()));
        result.addProperty("selected_controller", lands.isEmpty() ? null : role(lands.get(0).getControllerId()));
        result.add("library", JSON.toJsonTree(library(one, game)));
        result.add("opponent_library", JSON.toJsonTree(library(two, game)));
        result.add("life", JSON.toJsonTree(Arrays.asList(one.getLife(), two.getLife())));
        result.add("graveyard", JSON.toJsonTree(Arrays.asList(graveyard(one, game), graveyard(two, game))));
        Files.write(Paths.get(System.getProperty("magicai.output"), name + ".json"),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
