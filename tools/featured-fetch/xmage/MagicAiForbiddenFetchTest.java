package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.SpellAbility;
import mage.abilities.common.SimpleStaticAbility;
import mage.abilities.costs.mana.GenericManaCost;
import mage.abilities.effects.ContinuousRuleModifyingEffectImpl;
import mage.abilities.effects.common.DestroyTargetEffect;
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
import mage.target.TargetPermanent;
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
import java.util.Collections;
import java.util.List;
import java.util.Random;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiForbiddenFetchTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().setPrettyPrinting().create();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private final JsonObject input;
    private final String gate;
    private final String remover;
    private final String choice;
    private final String fetch;
    private final String ticket;
    private final boolean reopen;
    private final JsonObject result = new JsonObject();
    private int searchCallbacks;
    private int shuffles;

    public MagicAiForbiddenFetchTest(JsonObject input, JsonObject prohibition, JsonObject row, boolean reopen) {
        this.input = input;
        this.gate = prohibition.get("gate").getAsString();
        this.remover = prohibition.get("remover").getAsString();
        this.choice = prohibition.get("choose").getAsString();
        this.fetch = row.get("name").getAsString();
        this.ticket = row.get("ticket").getAsString();
        this.reopen = reopen;
        this.opponentLibrary = strings(prohibition, "opponent_library");
    }

    private final List<String> opponentLibrary;

    private static JsonObject read(String property) throws Exception {
        return JsonParser.parseString(new String(Files.readAllBytes(Paths.get(System.getProperty(property))),
                StandardCharsets.UTF_8)).getAsJsonObject();
    }

    @Parameterized.Parameters(name = "{index}")
    public static List<Object[]> cases() throws Exception {
        JsonObject input = read("magicai.fixture"), prohibition = read("magicai.prohibition");
        List<Object[]> cases = new ArrayList<>();
        input.getAsJsonArray("fetches").forEach(element -> {
            JsonObject row = element.getAsJsonObject();
            cases.add(new Object[] {input, prohibition, row, false});
            if (row.get("ticket").equals(prohibition.get("reopen"))) {
                cases.add(new Object[] {input, prohibition, row, true});
            }
        });
        return cases;
    }

    // A test-only printed ability on Silt Archive Gate, registered through XMage's custom-card harness.
    private static final class GateEffect extends ContinuousRuleModifyingEffectImpl {
        GateEffect() {
            super(Duration.WhileOnBattlefield, Outcome.Benefit, true, false);
            staticText = "Your opponents can't search libraries";
        }

        private GateEffect(GateEffect other) { super(other); }
        @Override public GateEffect copy() { return new GateEffect(this); }

        @Override public boolean checksEventType(GameEvent event, Game game) {
            return event.getType() == GameEvent.EventType.SEARCH_LIBRARY;
        }

        @Override public boolean applies(GameEvent event, Ability source, Game game) {
            return game.getPlayer(source.getControllerId()).hasOpponent(event.getPlayerId(), game);
        }
    }

    private class TracePlayer extends TestPlayer {
        TracePlayer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        TracePlayer(TracePlayer other) { super(other); }
        @Override public TestPlayer copy() { return new TracePlayer(this); }

        @Override public boolean priority(Game game) {
            capture(game);
            boolean answer = super.priority(game);
            capture(game);
            return answer;
        }

        @Override public boolean searchLibrary(TargetCardInLibrary target, Ability source, Game game) {
            assertEquals(playerA.getId(), getId());
            assertTrue(result.has("activation"));
            assertFalse(result.has("gate_on_battlefield_before_fetch"));
            result.addProperty("gate_on_battlefield_before_fetch", hasGate(game));
            return super.searchLibrary(target, source, game);
        }

        @Override public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target,
                Ability source, Game game) {
            if (!(target.getOriginalTarget() instanceof TargetCardInLibrary)) {
                return super.chooseTarget(outcome, cards, target, source, game);
            }
            assertEquals(playerA.getId(), getId());
            searchCallbacks++;
            result.add("candidates", JSON.toJsonTree(target.possibleTargets(getId(), source, game, cards)
                    .stream().map(id -> game.getCard(id).getName()).sorted().collect(Collectors.toList())));
            assertTrue(super.chooseTarget(outcome, cards, target, source, game));
            result.addProperty("selected", game.getCard(target.getFirstTarget()).getName());
            return true;
        }

        @Override public void shuffleLibrary(Ability source, Game game) {
            assertEquals(playerA.getId(), getId());
            List<String> expected = new ArrayList<>(strings(input, "library"));
            if (reopen) expected.remove(choice);
            assertEquals(expected, library(this, game));
            long seed = 0;
            while (!allZero(seed, expected.size())) seed++;
            RandomUtil.setSeed(seed);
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

    private boolean hasGate(Game game) {
        return game.getBattlefield().getAllActivePermanents(playerB.getId()).stream()
                .anyMatch(card -> card.getName().equals(gate));
    }

    private List<String> battlefield(Game game) {
        return game.getBattlefield().getAllActivePermanents(playerA.getId()).stream()
                .map(card -> card.getName() + "|" + card.isTapped()).sorted().collect(Collectors.toList());
    }

    private void capture(Game game) {
        Player one = game.getPlayer(playerA.getId()), two = game.getPlayer(playerB.getId());
        if (!result.has("activation") && one.getLife() == 19 && game.getStack().size() == 1) {
            assertTrue(hasGate(game));
            assertTrue(battlefield(game).isEmpty());
            result.add("activation", JSON.toJsonTree(Arrays.asList(one.getLife(), two.getLife(),
                    game.getStack().size(), graveyard(one, game), one.getLibrary().size())));
        }
        if (result.has("activation") && game.getStack().size() == 2) {
            assertTrue(hasGate(game));
            result.addProperty("response_stack", game.getStack().size());
        }
    }

    private void setupLibrary(TestPlayer player, List<String> cards) {
        removeAllCardsFromLibrary(player);
        for (int i = cards.size() - 1; i >= 0; i--) addCard(Zone.LIBRARY, player, cards.get(i));
    }

    @Test public void search() throws Exception {
        skipInitShuffling();
        setupLibrary(playerA, strings(input, "library"));
        setupLibrary(playerB, opponentLibrary);
        addCard(Zone.BATTLEFIELD, playerA, fetch);
        addCustomCardWithAbility(gate, playerB, new SimpleStaticAbility(new GateEffect()), null,
                CardType.ENCHANTMENT, "{0}", Zone.BATTLEFIELD);
        SpellAbility destroy = new SpellAbility(new GenericManaCost(0), remover);
        destroy.addEffect(new DestroyTargetEffect());
        destroy.addTarget(new TargetPermanent());
        addCustomCardWithSpell(remover, playerA, destroy, null, CardType.INSTANT);

        activateAbility(1, MAIN, playerA, "{T}, Pay 1 life");
        if (reopen) {
            castSpell(1, MAIN, playerA, remover, gate);
            addTarget(playerA, choice);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        Player one = game.getPlayer(playerA.getId()), two = game.getPlayer(playerB.getId());
        result.add("response_stack", result.has("response_stack") ? result.get("response_stack") : JSON.toJsonTree(null));
        if (!result.has("candidates")) result.add("candidates", JSON.toJsonTree(Collections.emptyList()));
        if (!result.has("selected")) result.add("selected", JSON.toJsonTree(null));
        result.addProperty("search_callbacks", searchCallbacks);
        result.addProperty("private_search_offer", searchCallbacks > 0);
        result.addProperty("shuffle_calls", shuffles);
        result.addProperty("entry_stack", game.getStack().size());
        result.add("battlefield", JSON.toJsonTree(battlefield(game)));
        result.add("library", JSON.toJsonTree(library(one, game)));
        result.add("opponent_library", JSON.toJsonTree(library(two, game)));
        result.add("life", JSON.toJsonTree(Arrays.asList(one.getLife(), two.getLife())));
        result.add("graveyard", JSON.toJsonTree(Arrays.asList(graveyard(one, game), graveyard(two, game))));
        Files.write(Paths.get(System.getProperty("magicai.output"), ticket + (reopen ? "-reopen" : "-blocked") + ".json"),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
        assertTrue(result.has("activation"));
        assertNotEquals(reopen, result.get("gate_on_battlefield_before_fetch").getAsBoolean());
        assertEquals(reopen ? 1 : 0, searchCallbacks);
        assertEquals(1, shuffles);
        assertTrue(game.getStack().isEmpty());
    }
}
