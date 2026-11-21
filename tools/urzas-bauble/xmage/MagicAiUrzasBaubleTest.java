package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.ActivatedAbility;
import mage.abilities.DelayedTriggeredAbility;
import mage.abilities.TriggeredAbility;
import mage.abilities.effects.common.DrawCardSourceControllerEffect;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.WatcherScope;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.events.GameEvent;
import mage.game.events.PlayerQueryEvent;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackAbility;
import mage.game.stack.StackObject;
import mage.players.Player;
import mage.target.Target;
import mage.watchers.Watcher;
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
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiUrzasBaubleTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String BAUBLE = "Urza's Bauble";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final String name;
    private final JsonObject spec;
    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private final List<String> looked = new ArrayList<>();
    private final List<String> notified = new ArrayList<>();
    private TestPlayer a;
    private TestPlayer b;
    private TestPlayer target;
    private UUID source;
    private int handCounter;
    private int castCounter;
    private int battlefieldCounter;
    private boolean cast;
    private boolean entered;
    private List<List<UUID>> before;

    public MagicAiUrzasBaubleTest(String name, JsonObject spec, JsonObject window, boolean mirrored) {
        this.name = name;
        this.spec = spec;
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={3}")
    public static List<Object[]> windows() throws Exception {
        JsonObject spec = JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.urzas.input"))), StandardCharsets.UTF_8)).getAsJsonObject();
        List<Object[]> rows = new ArrayList<Object[]>();
        spec.getAsJsonArray("windows").forEach(entry -> {
            JsonObject window = entry.getAsJsonObject();
            for (boolean mirrored : new boolean[] {false, true}) {
                rows.add(new Object[] {window.get("name").getAsString(), spec, window, mirrored});
            }
        });
        return rows;
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override public boolean priority(Game game) {
            capture(game);
            boolean acted = super.priority(game);
            capture(game);
            return acted;
        }

        @Override public void lookAtCards(String message, Cards cards, Game game) {
            assertTrue(message.contains(BAUBLE));
            assertTrue(result.has("activation"));
            assertEquals(a.getId(), getId());
            assertEquals(1, cards.size());
            assertTrue(looked.isEmpty());
            Card card = cards.getCards(game).iterator().next();
            assertEquals(Zone.HAND, game.getState().getZone(card.getId()));
            assertTrue(game.getPlayer(target.getId()).getHand().contains(card.getId()));
            looked.add(card.getName());
            super.lookAtCards(message, cards, game);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    public static final class TapTrace extends Watcher {
        private final UUID card;
        private final List<UUID> controllers = new ArrayList<>();

        TapTrace(UUID card) { super(WatcherScope.GAME); this.card = card; }

        @Override public void watch(GameEvent event, Game game) {
            if (event.getType() == GameEvent.EventType.TAPPED && card.equals(event.getTargetId())) {
                controllers.add(game.getPermanent(card).getControllerId());
            }
        }
    }

    private List<Integer> handSizes(Game game) {
        return Arrays.asList(game.getPlayer(a.getId()).getHand().size(), game.getPlayer(b.getId()).getHand().size());
    }

    private List<UUID> handIds(Game game, TestPlayer p) {
        return game.getPlayer(p.getId()).getHand().stream().sorted().collect(Collectors.toList());
    }

    private void captureMain(Game game) {
        Player one = game.getPlayer(a.getId());
        if (source == null) {
            Card hand = one.getHand().getCards(game).stream().filter(c -> c.getName().equals(BAUBLE))
                    .findFirst().orElseThrow(AssertionError::new);
            source = hand.getId();
            handCounter = hand.getZoneChangeCounter(game);
        }
        StackObject top = game.getStack().getFirstOrNull();
        if (!cast && top instanceof Spell && source.equals(top.getSourceId())) {
            assertEquals(0, top.getStackAbility().getManaCostsToPay().getPayment().count());
            castCounter = game.getState().getZoneChangeCounter(source);
            assertNotEquals(handCounter, castCounter);
            cast = true;
        }
        Permanent permanent = game.getPermanent(source);
        if (!entered && permanent != null) {
            assertTrue(cast);
            assertFalse(permanent.isTapped());
            assertEquals(a.getId(), permanent.getControllerId());
            battlefieldCounter = permanent.getZoneChangeCounter(game);
            assertNotEquals(castCounter, battlefieldCounter);
            Ability ability = permanent.getAbilities(game).getActivatedAbilities(Zone.BATTLEFIELD).stream()
                    .filter(sa -> sa.getTargets().size() == 1).findFirst().orElseThrow(AssertionError::new).copy();
            ability.setControllerId(a.getId());
            Target player = ability.getTargets().get(0);
            List<String> legal = new ArrayList<String>();
            if (player.canTarget(a.getId(), ability, game)) legal.add("Activator");
            if (player.canTarget(b.getId(), ability, game)) legal.add("Opponent");
            result.add("legal_targets", JSON.toJsonTree(legal));
            before = Arrays.asList(handIds(game, a), handIds(game, b));
            game.getState().addWatcher(new TapTrace(source));
            entered = true;
        }
        if (!result.has("activation") && top instanceof StackAbility && source.equals(top.getSourceId())) {
            assertTrue(entered);
            assertTrue(top.getStackAbility() instanceof ActivatedAbility);
            assertEquals(1, game.getStack().size());
            assertNotEquals(source, top.getId());
            assertEquals(a.getId(), top.getControllerId());
            assertEquals(target.getId(), top.getStackAbility().getFirstTarget());
            assertNull(permanent);
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(source));
            assertNotEquals(battlefieldCounter, game.getState().getZoneChangeCounter(source));
            assertTrue(looked.isEmpty() && notified.isEmpty());
            int spent = top.getStackAbility().getManaCostsToPay().getPayment().count();
            assertEquals(0, spent);
            JsonObject activation = new JsonObject();
            activation.addProperty("target", target.getId().equals(a.getId()) ? "Activator" : "Opponent");
            activation.addProperty("mana_paid", spent);
            activation.addProperty("source_zone", "Graveyard");
            activation.add("hand_sizes", JSON.toJsonTree(handSizes(game)));
            result.add("activation", activation);
        }
        if (result.has("activation") && !result.has("after_look") && game.getStack().isEmpty()) {
            assertEquals(before, Arrays.asList(handIds(game, a), handIds(game, b)));
            assertEquals(1, game.getState().getDelayed().size());
            DelayedTriggeredAbility delayed = game.getState().getDelayed().iterator().next();
            assertEquals(source, delayed.getSourceId());
            assertEquals(a.getId(), delayed.getControllerId());
            JsonObject after = new JsonObject();
            after.add("hand_sizes", JSON.toJsonTree(handSizes(game)));
            result.add("after_look", after);
        }
    }

    private void capture(Game game) {
        if (game.getTurnNum() == 1 && game.getTurnStepType() == MAIN) captureMain(game);
        if (game.getTurnNum() != 2 || game.getTurnStepType() != PhaseStep.UPKEEP) return;
        StackObject top = game.getStack().getFirstOrNull();
        if (!result.has("upkeep") && top != null) {
            assertTrue(result.has("after_look"));
            assertEquals(b.getId(), game.getActivePlayerId());
            assertEquals(1, game.getStack().size());
            assertTrue(top instanceof StackAbility && top.getStackAbility() instanceof TriggeredAbility);
            assertEquals(source, top.getSourceId());
            assertEquals(a.getId(), top.getControllerId());
            assertTrue(top.getStackAbility().getTargets().isEmpty());
            assertTrue(top.getStackAbility().getEffects().get(0) instanceof DrawCardSourceControllerEffect);
            JsonObject upkeep = new JsonObject();
            upkeep.addProperty("turn", game.getTurnNum());
            upkeep.addProperty("active", "Opponent");
            upkeep.addProperty("controller", "Activator");
            upkeep.add("hand_sizes_before", JSON.toJsonTree(handSizes(game)));
            result.add("upkeep", upkeep);
        }
        if (result.has("upkeep") && top == null) {
            JsonObject upkeep = result.getAsJsonObject("upkeep");
            if (upkeep.has("drawn")) return;
            List<String> newCards = game.getPlayer(a.getId()).getHand().getCards(game).stream()
                    .filter(card -> !before.get(0).contains(card.getId())).map(Card::getName).collect(Collectors.toList());
            assertEquals(Arrays.asList(spec.get("upkeep_draw").getAsString()), newCards);
            upkeep.add("hand_sizes_after", JSON.toJsonTree(handSizes(game)));
            upkeep.addProperty("drawn", newCards.get(0));
        }
    }

    @Test public void bauble() throws Exception {
        a = mirrored ? playerB : playerA;
        b = mirrored ? playerA : playerB;
        activePlayer = a;
        target = window.get("target").getAsString().equals("Activator") ? a : b;
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        skipInitShuffling();
        addCard(Zone.HAND, a, BAUBLE);
        addCard(Zone.LIBRARY, a, spec.get("upkeep_draw").getAsString());
        addCard(Zone.LIBRARY, b, spec.get("opponent_draw").getAsString());
        spec.getAsJsonArray("activator_hand").forEach(c -> addCard(Zone.HAND, a, c.getAsString()));
        if (!window.has("empty_opponent")) {
            spec.getAsJsonArray("opponent_hand").forEach(c -> addCard(Zone.HAND, b, c.getAsString()));
        }
        currentGame.addPlayerQueryEventListener(event -> {
            if (event.getQueryType() != PlayerQueryEvent.QueryType.PERSONAL_MESSAGE
                    || !event.getMessage().startsWith("The random card from your hand shown to ")) return;
            assertEquals(target.getId(), event.getPlayerId());
            assertEquals(1, looked.size());
            assertTrue(event.getMessage().endsWith(" is " + looked.get(0)));
            notified.add(target.getId().equals(a.getId()) ? "Activator" : "Opponent");
        });
        castSpell(1, MAIN, a, BAUBLE);
        waitStackResolved(1, MAIN, a);
        activateAbility(1, MAIN, a, "{T}, Sacrifice", target);
        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.UPKEEP);
        execute();

        assertFalse(currentGame.hasEnded());
        assertTrue(result.has("after_look"));
        assertTrue(result.getAsJsonObject("upkeep").has("drawn"));
        assertEquals(Arrays.asList(a.getId()), currentGame.getState().getWatcher(TapTrace.class).controllers);
        assertTurn(3);
        result.addProperty("next_upkeep_stack", currentGame.getStack().size());
        JsonObject delivery = new JsonObject();
        delivery.add("Activator", JSON.toJsonTree(looked));
        delivery.add("Opponent", JSON.toJsonTree(new ArrayList<String>()));
        result.add("delivery", delivery);
        result.add("owner_notifications", JSON.toJsonTree(notified));
        Files.write(Paths.get(System.getProperty("magicai.urzas.output"), name + (mirrored ? "-Two.json" : "-One.json")),
                (result + "\n").getBytes(StandardCharsets.UTF_8));
    }
}
