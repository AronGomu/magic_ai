package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.Mana;
import mage.abilities.Abilities;
import mage.abilities.Ability;
import mage.abilities.mana.ActivatedManaAbilityImpl;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.CardType;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.SuperType;
import mage.constants.Zone;
import mage.game.Game;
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

import java.nio.file.Files;
import java.nio.file.Paths;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.List;
import java.util.Random;
import java.util.UUID;
import java.util.stream.Collectors;
import java.util.stream.Stream;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiSteamVentsTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final JsonObject window;
    private final List<String> library;
    private final int seat;
    private final String landName;
    private final JsonObject result = new JsonObject();
    private UUID actor;
    private UUID opponent;
    private UUID sourceId;
    private int sourceCounter;
    private boolean shuffled;

    public MagicAiSteamVentsTest(JsonObject window, List<String> library, int seat, String landName) {
        this.window = window;
        this.library = library;
        this.seat = seat;
        this.landName = landName;
    }

    @Parameterized.Parameters(name = "{index}, seat={2}")
    public static List<Object[]> windows() throws Exception {
        JsonObject input = JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.vents.input"))), StandardCharsets.UTF_8)).getAsJsonObject();
        List<String> library = new ArrayList<>();
        input.getAsJsonArray("library").forEach(card -> library.add(card.getAsString()));
        String landName = input.has("land") ? input.get("land").getAsString() : "Steam Vents";
        List<Object[]> tests = new ArrayList<>();
        input.getAsJsonArray("windows").forEach(row -> {
            for (int seat : new int[]{0, 1}) tests.add(new Object[]{row.getAsJsonObject(), library, seat, landName});
        });
        return tests;
    }

    private static List<String> library(Player player, Game game) {
        return player.getLibrary().getCards(game).stream().map(Card::getName).collect(Collectors.toList());
    }

    @Test
    public void vents() throws Exception {
        TestPlayer a = seat == 0 ? playerA : playerB;
        TestPlayer b = seat == 0 ? playerB : playerA;
        actor = a.getId();
        opponent = b.getId();
        activePlayer = a;
        for (String key : Arrays.asList("activation", "search", "choice", "library", "mana_made")) {
            result.add(key, JsonNull.INSTANCE);
        }
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        skipInitShuffling();
        addCard(Zone.HAND, a, "Island");
        addCard(Zone.LIBRARY, b, landName);
        if (window.has("blood_moon")) addCard(Zone.BATTLEFIELD, b, "Blood Moon");
        setLife(a, window.get("life").getAsInt());
        if (window.has("fetch")) {
            List<String> initial = new ArrayList<>(library);
            Collections.reverse(initial);
            for (String name : initial) addCard(Zone.LIBRARY, a, name);
            addCard(Zone.BATTLEFIELD, a, window.get("fetch").getAsString());
            activateAbility(1, MAIN, a, "{T}, Pay 1 life");
        } else {
            addCard(Zone.HAND, a, landName);
            checkPlayableAbility(landName + " is a legal land play", 1, MAIN, a, "Play " + landName, true);
            playLand(1, MAIN, a, landName);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertTrue(result.has("entered"));
        if (window.has("fetch")) {
            assertFalse(result.get("activation").isJsonNull());
            assertFalse(result.get("search").isJsonNull());
            assertTrue(shuffled);
            result.add("library", JSON.toJsonTree(library(currentGame.getPlayer(actor), currentGame)));
        }
        Files.write(Paths.get(System.getProperty("magicai.vents.output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")),
                result.toString().getBytes(StandardCharsets.UTF_8));
    }

    private static String manaName(Mana mana) {
        assertEquals(1, mana.count());
        if (mana.getBlue() == 1) return "Blue";
        if (mana.getBlack() == 1) return "Black";
        assertEquals(1, mana.getRed());
        return "Red";
    }

    private void captureActivation(Game game) {
        if (!window.has("fetch") || !result.get("activation").isJsonNull()
                || game.getStack().size() != 1) return;
        Player a = game.getPlayer(actor);
        List<String> yard = a.getGraveyard().getCards(game).stream().map(Card::getName).collect(Collectors.toList());
        assertEquals(Collections.singletonList(window.get("fetch").getAsString()), yard);
        assertTrue(game.getBattlefield().getAllActivePermanents(actor).isEmpty());
        JsonObject activation = new JsonObject();
        activation.addProperty("life", a.getLife());
        activation.add("graveyard", JSON.toJsonTree(yard));
        activation.addProperty("library_size", a.getLibrary().size());
        activation.addProperty("stack_size", game.getStack().size());
        result.add("activation", activation);
    }

    private boolean captureEntry(Game game, Player player) {
        if (!player.getId().equals(actor) || result.has("entered")) return false;
        if (sourceId == null && !window.has("fetch")) {
            player.getHand().getCards(game).stream().filter(c -> landName.equals(c.getName()))
                    .findFirst().ifPresent(card -> {
                        sourceId = card.getId();
                        sourceCounter = game.getState().getZoneChangeCounter(sourceId);
                    });
        }
        Permanent land = game.getBattlefield().getAllActivePermanents(actor).stream()
                .filter(p -> landName.equals(p.getName())).findFirst().orElse(null);
        if (land == null || !game.getStack().isEmpty()) return false;
        assertEquals(actor, land.getOwnerId());
        assertEquals(actor, land.getControllerId());
        assertEquals(sourceId, land.getId());
        assertNotEquals(sourceCounter, game.getState().getZoneChangeCounter(sourceId));
        assertTrue(land.getCardType(game).contains(CardType.LAND));
        assertFalse(land.getSuperType(game).contains(SuperType.BASIC));
        assertTrue(land.getColor(game).isColorless());
        assertEquals(window.has("fetch"), player.getPlayable(game, true).stream()
                .anyMatch(ability -> ability.toString().startsWith("Play Island")));

        Abilities<ActivatedManaAbilityImpl> usable =
                land.getAbilities(game).getAvailableActivatedManaAbilities(Zone.BATTLEFIELD, actor, game);
        JsonObject entered = new JsonObject();
        entered.addProperty("life", player.getLife());
        entered.addProperty("opponent_life", game.getPlayer(opponent).getLife());
        entered.addProperty("name", land.getName());
        entered.addProperty("tapped", land.isTapped());
        entered.addProperty("mana_value", land.getManaValue());
        entered.add("subtypes", JSON.toJsonTree(Stream.of(SubType.FOREST, SubType.ISLAND, SubType.MOUNTAIN,
                        SubType.PLAINS, SubType.SWAMP)
                .filter(t -> land.hasSubtype(t, game)).map(SubType::getDescription)
                .collect(Collectors.toList())));
        entered.add("mana_choices", JSON.toJsonTree(usable.stream().flatMap(a -> a.getNetMana(game).stream())
                .map(MagicAiSteamVentsTest::manaName).distinct().sorted().collect(Collectors.toList())));
        entered.addProperty("land_plays", player.getLandsPlayed());
        entered.addProperty("stack_size", game.getStack().size());
        entered.addProperty("library_size", player.getLibrary().size());
        result.add("entered", entered);
        if (!window.has("mana") || land.isTapped()) return false;
        String wanted = window.get("mana").getAsString();
        ActivatedManaAbilityImpl chosen = usable.stream()
                .filter(a -> a.getNetMana(game).stream().anyMatch(m -> wanted.equals(manaName(m))))
                .findFirst().orElseThrow(AssertionError::new);
        assertTrue(player.activateAbility(chosen.copy(), game));
        assertTrue(land.isTapped() && game.getStack().isEmpty());
        result.addProperty("mana_made", manaName(player.getManaPool().getMana()));
        return true;
    }

    private static boolean zeroDraws(long seed, int size) {
        Random random = new Random(seed);
        for (int remaining = size; remaining > 1; remaining--) {
            if (random.nextInt(remaining) != 0) return false;
        }
        return true;
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new ScriptedPlayer(name, range, this);
    }

    private static final class ScriptedPlayer extends TestPlayer {
        private final MagicAiSteamVentsTest trace;

        ScriptedPlayer(String name, RangeOfInfluence range, MagicAiSteamVentsTest trace) {
            super(new TestComputerPlayer(name, range));
            this.trace = trace;
        }

        private ScriptedPlayer(ScriptedPlayer other) {
            super(other);
            trace = other.trace;
        }

        @Override public TestPlayer copy() { return new ScriptedPlayer(this); }

        @Override public boolean priority(Game game) {
            trace.captureActivation(game);
            if (trace.captureEntry(game, this)) return true;
            return super.priority(game);
        }

        @Override public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target,
                                               Ability source, Game game) {
            if (!(target.getOriginalTarget() instanceof TargetCardInLibrary)) {
                return super.chooseTarget(outcome, cards, target, source, game);
            }
            assertEquals(trace.actor, getId());
            assertFalse(trace.result.get("activation").isJsonNull());
            assertTrue(trace.result.get("search").isJsonNull());
            List<Card> candidates = target.possibleTargets(getId(), source, game, cards).stream()
                    .map(game::getCard).collect(Collectors.toList());
            assertTrue(candidates.stream().allMatch(c -> getId().equals(c.getOwnerId())));
            Card selected = candidates.stream().filter(c -> trace.landName.equals(c.getName()))
                    .findFirst().orElseThrow(AssertionError::new);
            trace.sourceId = selected.getId();
            trace.sourceCounter = game.getState().getZoneChangeCounter(trace.sourceId);
            target.addTarget(trace.sourceId, source, game);
            JsonObject search = new JsonObject();
            search.add("candidates", JSON.toJsonTree(candidates.stream().map(Card::getName).sorted()
                    .collect(Collectors.toList())));
            search.addProperty("selected", selected.getName());
            trace.result.add("search", search);
            return true;
        }

        @Override public boolean chooseUse(Outcome outcome, String message, Ability source, Game game) {
            if (message != null && message.contains("otherwise " + trace.landName + " becomes tapped")) {
                assertEquals(trace.actor, getId());
                assertTrue(message, message.startsWith("pay 2 life?"));
                assertTrue(trace.result.get("choice").isJsonNull());
                JsonObject choice = new JsonObject();
                choice.addProperty("amount", 2);
                choice.addProperty("life_before", getLife());
                trace.result.add("choice", choice);
                return trace.window.has("pay") && trace.window.get("pay").getAsBoolean();
            }
            return super.chooseUse(outcome, message, source, game);
        }

        @Override public void shuffleLibrary(Ability source, Game game) {
            assertEquals(trace.actor, getId());
            assertFalse(trace.result.get("search").isJsonNull());
            assertFalse(trace.shuffled);
            List<String> before = library(this, game);
            List<String> expected = new ArrayList<>(trace.library);
            expected.remove(trace.landName);
            assertEquals(expected, before);
            long seed = 0;
            while (!zeroDraws(seed, before.size())) seed++;
            RandomUtil.setSeed(seed);
            super.shuffleLibrary(source, game);
            trace.shuffled = true;
        }
    }
}
