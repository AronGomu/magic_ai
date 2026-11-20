package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.ActivatedAbility;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.WatcherScope;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.events.GameEvent;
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
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiTormodsCryptTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String CRYPT = "Tormod's Crypt";
    private static final String PLATING = "Lazotep Plating";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private final JsonObject spec;
    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private final Map<UUID, Integer> affected = new LinkedHashMap<>();
    private TestPlayer a;
    private TestPlayer b;
    private TestPlayer target;
    private String plating;
    private UUID sourceId;
    private int handCounter;
    private int castCounter;
    private int battlefieldCounter;
    private boolean onStack;
    private boolean entered;
    private boolean responseOnStack;

    public MagicAiTormodsCryptTest(String name, JsonObject spec, JsonObject window, boolean mirrored) {
        this.spec = spec;
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={3}")
    public static List<Object[]> windows() throws Exception {
        JsonObject spec = JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.crypt.input"))), StandardCharsets.UTF_8)).getAsJsonObject();
        List<Object[]> rows = new ArrayList<>();
        spec.getAsJsonArray("windows").forEach(entry -> {
            JsonObject row = entry.getAsJsonObject();
            for (boolean mirrored : new boolean[] {false, true}) {
                rows.add(new Object[] {row.get("name").getAsString(), spec, row, mirrored});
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

    private boolean flag(String key) {
        return window.has(key) && window.get(key).getAsBoolean();
    }

    private JsonObject zones(Game game) {
        List<List<String>> graveyards = new ArrayList<>();
        List<List<String>> exile = new ArrayList<>();
        for (Player p : Arrays.asList(a, b)) {
            graveyards.add(game.getPlayer(p.getId()).getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            exile.add(game.getExile().getAllCards(game).stream()
                    .filter(card -> card.getOwnerId().equals(p.getId()))
                    .map(Card::getName).sorted().collect(Collectors.toList()));
        }
        JsonObject zones = new JsonObject();
        zones.add("graveyards", JSON.toJsonTree(graveyards));
        zones.add("exile", JSON.toJsonTree(exile));
        return zones;
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        if (sourceId == null) {
            Card hand = game.getPlayer(a.getId()).getHand().getCards(game).stream()
                    .filter(c -> c.getName().equals(CRYPT)).findFirst().orElseThrow(AssertionError::new);
            sourceId = hand.getId();
            handCounter = hand.getZoneChangeCounter(game);
        }
        StackObject top = game.getStack().getFirstOrNull();
        if (plating.equals("Response") && top instanceof Spell && top.getName().equals(PLATING)) {
            assertTrue(result.has("activation"));
            assertEquals(2, game.getStack().size());
            responseOnStack = true;
        }
        if (!onStack && top instanceof Spell && sourceId.equals(top.getSourceId())) {
            assertEquals(0, top.getStackAbility().getManaCostsToPay().getPayment().count());
            castCounter = game.getState().getZoneChangeCounter(sourceId);
            assertNotEquals(handCounter, castCounter);
            onStack = true;
        }
        Permanent source = game.getPermanent(sourceId);
        if (!entered && source != null) {
            assertTrue(onStack);
            assertFalse(source.isTapped());
            assertEquals(a.getId(), source.getControllerId());
            battlefieldCounter = source.getZoneChangeCounter(game);
            assertNotEquals(castCounter, battlefieldCounter);
            Ability ability = source.getAbilities(game).getActivatedAbilities(Zone.BATTLEFIELD).stream()
                    .filter(activated -> activated.getTargets().size() == 1)
                    .findFirst().orElseThrow(AssertionError::new).copy();
            ability.setControllerId(a.getId());
            Target player = ability.getTargets().get(0);
            List<String> legal = new ArrayList<>();
            if (player.canTarget(a.getId(), ability, game)) legal.add("Activator");
            if (player.canTarget(b.getId(), ability, game)) legal.add("Opponent");
            assertEquals(plating.equals("Before") ? Collections.singletonList("Activator")
                    : Arrays.asList("Activator", "Opponent"), legal);
            result.add("legal_targets", JSON.toJsonTree(legal));
            game.getState().addWatcher(new TapTrace(sourceId));
            entered = true;
        }
        if (!result.has("activation") && top instanceof StackAbility && sourceId.equals(top.getSourceId())) {
            assertTrue(entered);
            assertEquals(1, game.getStack().size());
            assertTrue(top.getStackAbility() instanceof ActivatedAbility);
            assertNotEquals(sourceId, top.getId());
            assertEquals(a.getId(), top.getControllerId());
            assertEquals(target.getId(), top.getStackAbility().getFirstTarget());
            assertNull(source);
            Zone paidTo = flag("leyline") ? Zone.EXILED : Zone.GRAVEYARD;
            assertEquals(paidTo, game.getState().getZone(sourceId));
            assertNotEquals(battlefieldCounter, game.getState().getZoneChangeCounter(sourceId));
            int spent = top.getStackAbility().getManaCostsToPay().getPayment().count();
            assertEquals(0, spent);
            JsonObject activation = zones(game);
            activation.addProperty("source_zone", paidTo == Zone.EXILED ? "Exile" : "Graveyard");
            activation.addProperty("mana_paid", spent);
            activation.addProperty("target", target == a ? "Activator" : "Opponent");
            result.add("activation", activation);
            game.getPlayer(target.getId()).getGraveyard().getCards(game).forEach(c ->
                    affected.put(c.getId(), c.getZoneChangeCounter(game)));
            assertEquals(flag("empty_opponent"), affected.isEmpty());
        }
    }

    @Test public void crypt() throws Exception {
        a = mirrored ? playerB : playerA;
        b = mirrored ? playerA : playerB;
        activePlayer = a;
        target = window.get("target").getAsString().equals("Activator") ? a : b;
        plating = window.has("plating") ? window.get("plating").getAsString() : "";
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Island");
        addCard(Zone.LIBRARY, b, "Swamp");
        addCard(Zone.HAND, a, CRYPT);
        addCard(Zone.HAND, a, "Mountain");
        addCard(Zone.HAND, b, "Forest");
        spec.getAsJsonArray("activator_graveyard").forEach(card -> addCard(Zone.GRAVEYARD, a, card.getAsString()));
        if (!flag("empty_opponent")) {
            spec.getAsJsonArray("opponent_graveyard").forEach(card -> addCard(Zone.GRAVEYARD, b, card.getAsString()));
        }
        if (!plating.isEmpty()) {
            addCard(Zone.HAND, b, PLATING);
            addCard(Zone.BATTLEFIELD, b, "Island", 2);
        }
        if (flag("leyline")) addCard(Zone.BATTLEFIELD, b, "Leyline of the Void");
        if (plating.equals("Before")) castSpell(1, PhaseStep.UPKEEP, b, PLATING);
        castSpell(1, MAIN, a, CRYPT);
        waitStackResolved(1, MAIN, a);
        activateAbility(1, MAIN, a, "{T}, Sacrifice", target);
        if (plating.equals("Response")) {
            castSpell(1, MAIN, b, PLATING, TestPlayer.NO_TARGET, "Exile target player's graveyard.");
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        assertTrue(result.has("activation"));
        assertEquals(plating.equals("Response"), responseOnStack);
        assertTrue(game.getStack().isEmpty());
        assertEquals(Collections.singletonList(a.getId()), game.getState().getWatcher(TapTrace.class).controllers);
        for (Map.Entry<UUID, Integer> old : affected.entrySet()) {
            UUID card = old.getKey();
            int counter = game.getState().getZoneChangeCounter(card);
            if (plating.equals("Response")) {
                assertEquals(Zone.GRAVEYARD, game.getState().getZone(card));
                assertEquals(old.getValue().intValue(), counter);
            } else {
                assertEquals(Zone.EXILED, game.getState().getZone(card));
                assertNotEquals(old.getValue().intValue(), counter);
            }
        }
        result.add("final", zones(game));
        String name = window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty("magicai.crypt.output"), name),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
