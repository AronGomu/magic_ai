package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.keyword.ChannelAbility;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.AbilityWord;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.StackAbility;
import mage.players.Player;
import mage.target.TargetCard;
import mage.target.common.TargetCardInLibrary;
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
import java.util.Collections;
import java.util.List;
import java.util.Optional;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiBoseijuTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().setPrettyPrinting().create();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String BOSEIJU = "Boseiju, Who Endures";
    private static final String ISAMARU = "Isamaru, Hound of Konda";
    private static final String LEYLINE = "Leyline of the Void";
    private final JsonObject spec;
    private final JsonObject window;
    private final String targetName;
    private final JsonObject result = new JsonObject();
    private final JsonObject search = new JsonObject();
    private UUID sourceId;
    private int sourceCounter;
    private UUID targetId;
    private int shuffles;

    public MagicAiBoseijuTest(String name, JsonObject spec, JsonObject window) {
        this.spec = spec;
        this.window = window;
        this.targetName = window.get("target").getAsString();
    }

    @Parameterized.Parameters(name = "{0}")
    public static List<Object[]> windows() throws Exception {
        JsonObject spec = JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.boseiju.input"))), StandardCharsets.UTF_8)).getAsJsonObject();
        List<Object[]> rows = new ArrayList<>();
        spec.getAsJsonArray("windows").forEach(entry -> {
            JsonObject row = entry.getAsJsonObject();
            rows.add(new Object[]{row.get("name").getAsString(), spec, row});
        });
        return rows;
    }

    private class TracePlayer extends TestPlayer {
        TracePlayer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        TracePlayer(TracePlayer other) { super(other); }
        @Override public TestPlayer copy() { return new TracePlayer(this); }

        @Override public boolean priority(Game game) {
            capture(game);
            boolean acted = super.priority(game);
            capture(game);
            return acted;
        }

        @Override public boolean chooseUse(Outcome outcome, String message, Ability source, Game game) {
            if (!message.startsWith("Search your library for a land card with a basic land type")) {
                return super.chooseUse(outcome, message, source, game);
            }
            assertEquals(playerB.getId(), getId());
            assertEquals(sourceId, source.getSourceId());
            assertTrue(result.has("activation"));
            assertFalse(search.get("offered").getAsBoolean());
            assertNull(game.getPermanent(targetId));
            boolean answer = super.chooseUse(outcome, message, source, game);
            search.addProperty("offered", true);
            search.addProperty("accepted", answer);
            return answer;
        }

        @Override public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target, Ability source, Game game) {
            if (!(target.getOriginalTarget() instanceof TargetCardInLibrary) || !sourceId.equals(source.getSourceId())) {
                return super.chooseTarget(outcome, cards, target, source, game);
            }
            assertEquals(playerB.getId(), getId());
            assertTrue(search.get("accepted").getAsBoolean());
            assertEquals(0, shuffles);
            search.add("seen", JSON.toJsonTree(cards.getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList())));
            search.add("candidates", JSON.toJsonTree(target.possibleTargets(getId(), source, game, cards)
                    .stream().map(id -> game.getCard(id).getName()).sorted().collect(Collectors.toList())));
            return !window.get("find").isJsonNull() && super.chooseTarget(outcome, cards, target, source, game);
        }

        @Override public void shuffleLibrary(Ability source, Game game) {
            assertEquals(playerB.getId(), getId());
            assertEquals(sourceId, source.getSourceId());
            shuffles++;
            super.shuffleLibrary(source, game);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new TracePlayer(name, range);
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getStep().getType() != MAIN) return;
        Player a = game.getPlayer(playerA.getId()), b = game.getPlayer(playerB.getId());
        if (sourceId == null) {
            Card hand = a.getHand().getCards(game).stream().filter(c -> c.getName().equals(BOSEIJU))
                    .findFirst().orElseThrow(AssertionError::new);
            sourceId = hand.getId();
            sourceCounter = game.getState().getZoneChangeCounter(sourceId);
            targetId = game.getBattlefield().getAllActivePermanents(b.getId()).stream()
                    .filter(p -> p.getName().equals(targetName)).findFirst().orElseThrow(AssertionError::new).getId();
            ChannelAbility ability = hand.getAbilities().stream()
                    .filter(ChannelAbility.class::isInstance).map(ChannelAbility.class::cast)
                    .findFirst().orElseThrow(AssertionError::new);
            ability.setControllerId(a.getId());
            result.add("legal_targets", JSON.toJsonTree(ability.getTargets().get(0).possibleTargets(a.getId(), ability, game)
                    .stream().map(id -> game.getPermanent(id).getName()).sorted().collect(Collectors.toList())));
        }
        if (result.has("activation") || game.getStack().isEmpty()) return;
        assertEquals(1, game.getStack().size());
        assertTrue(game.getStack().getFirstOrNull() instanceof StackAbility);
        StackAbility stack = (StackAbility) game.getStack().getFirstOrNull();
        assertTrue(stack.getStackAbility() instanceof ChannelAbility);
        assertEquals(sourceId, stack.getSourceId());
        assertEquals(targetId, stack.getFirstTarget());
        assertNotNull(game.getPermanent(targetId));
        assertTrue(game.getState().getZoneChangeCounter(sourceId) > sourceCounter);
        assertEquals(0, a.getHand().size());
        Zone discard = targetName.equals(LEYLINE) ? Zone.EXILED : Zone.GRAVEYARD;
        assertEquals(discard, game.getState().getZone(sourceId));
        int paid = stack.getManaCostsToPay().getPayment().getGreen();
        assertEquals(window.getAsJsonArray("legends").size() == 0 ? 2 : 1, paid);
        assertFalse(search.get("offered").getAsBoolean());
        JsonObject activation = new JsonObject();
        activation.addProperty("paid_green", paid);
        activation.addProperty("source_zone", discard == Zone.EXILED ? "Exile" : "Graveyard");
        activation.addProperty("target_on_battlefield", true);
        activation.addProperty("ability_on_stack", true);
        result.add("activation", activation);
    }

    @Test public void channel() throws Exception {
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        spec.getAsJsonArray("activator_library").forEach(name -> addCard(Zone.LIBRARY, playerA, name.getAsString()));
        spec.getAsJsonArray("opponent_library").forEach(name -> addCard(Zone.LIBRARY, playerB, name.getAsString()));
        addCard(Zone.HAND, playerA, BOSEIJU);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Karakas");
        addCard(Zone.BATTLEFIELD, playerB, "Forest");
        addCard(Zone.BATTLEFIELD, playerB, ISAMARU);
        addCard(Zone.BATTLEFIELD, playerB, "Wasteland");
        addCard(Zone.BATTLEFIELD, playerB, "Torpor Orb");
        if (targetName.equals(LEYLINE)) addCard(Zone.BATTLEFIELD, playerB, LEYLINE);
        JsonArray legends = window.getAsJsonArray("legends");
        legends.forEach(name -> addCard(Zone.BATTLEFIELD, playerA, name.getAsString()));
        search.addProperty("offered", false);
        search.addProperty("accepted", false);
        search.add("candidates", JSON.toJsonTree(Collections.emptyList()));
        search.add("seen", JSON.toJsonTree(Collections.emptyList()));

        activateManaAbility(1, MAIN, playerA, "{T}: Add {G}", legends.size() == 0 ? 2 : 1);
        activateAbility(1, MAIN, playerA, AbilityWord.CHANNEL.formatWord(), targetName);
        setChoice(playerB, window.get("search").getAsBoolean());
        if (!window.get("find").isJsonNull()) addTarget(playerB, window.get("find").getAsString());
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(result.has("activation"));
        Game game = currentGame;
        Player a = game.getPlayer(playerA.getId()), b = game.getPlayer(playerB.getId());
        assertTrue(game.getStack().isEmpty());
        assertEquals(Zone.GRAVEYARD, game.getState().getZone(targetId));
        search.addProperty("shuffles", shuffles);
        result.add("search", search);
        JsonObject end = new JsonObject();
        end.addProperty("target_zone", "Graveyard");
        Optional<Permanent> found = game.getBattlefield().getAllActivePermanents(b.getId()).stream()
                .filter(p -> p.getName().equals("Volcanic Island")).findFirst();
        found.ifPresent(land -> {
            assertEquals(b.getId(), land.getControllerId());
            assertFalse(land.isTapped());
        });
        end.add("found", JSON.toJsonTree(found.map(Card::getName).orElse(null)));
        end.add("library_sizes", JSON.toJsonTree(Arrays.asList(a.getLibrary().size(), b.getLibrary().size())));
        result.add("final", end);
        Files.write(Paths.get(System.getProperty("magicai.boseiju.output"), window.get("name").getAsString() + ".json"),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
