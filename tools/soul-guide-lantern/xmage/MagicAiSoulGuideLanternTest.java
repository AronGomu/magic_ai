package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.ActivatedAbility;
import mage.abilities.TriggeredAbility;
import mage.abilities.common.EntersBattlefieldTriggeredAbility;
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
public class MagicAiSoulGuideLanternTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String CARD = "Soul-Guide Lantern";
    private static final String ENTRY = "exile target card from a graveyard";
    private static final String DRAW = "{1}, {T}, Sacrifice";
    private static final String SWEEP = "{T}, Sacrifice";

    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private final Map<UUID, Integer> swept = new LinkedHashMap<>();
    private TestPlayer a;
    private TestPlayer b;
    private String targetName;
    private String response;
    private boolean draw;
    private UUID sourceId;
    private int stackStamp;
    private int battlefieldStamp;
    private UUID targetId;
    private int targetStamp;
    private int vacuumStamp;
    private boolean responseOnStack;

    public MagicAiSoulGuideLanternTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.lantern.input"))), StandardCharsets.UTF_8))
                .getAsJsonArray().forEach(entry -> {
                    JsonObject row = entry.getAsJsonObject();
                    for (boolean seat : new boolean[]{false, true}) {
                        rows.add(new Object[]{row.get("name").getAsString(), row, seat});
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

    private static final class TapTrace extends Watcher {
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
        List<Integer> handSizes = new ArrayList<>();
        List<Integer> librarySizes = new ArrayList<>();
        List<Integer> life = new ArrayList<>();
        for (Player p : Arrays.asList(game.getPlayer(a.getId()), game.getPlayer(b.getId()))) {
            graveyards.add(p.getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            exile.add(game.getExile().getAllCards(game).stream()
                    .filter(card -> card.getOwnerId().equals(p.getId()))
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            handSizes.add(p.getHand().size());
            librarySizes.add(p.getLibrary().size());
            life.add(p.getLife());
        }
        JsonObject zones = new JsonObject();
        zones.add("graveyards", JSON.toJsonTree(graveyards));
        zones.add("exile", JSON.toJsonTree(exile));
        zones.add("hand_sizes", JSON.toJsonTree(handSizes));
        zones.add("library_sizes", JSON.toJsonTree(librarySizes));
        zones.add("life", JSON.toJsonTree(life));
        return zones;
    }

    private List<String> legalTargets(Game game, TriggeredAbility ability) {
        assertEquals(1, ability.getTargets().size());
        Target target = ability.getTargets().get(0);
        assertEquals(1, target.getMinNumberOfTargets());
        assertEquals(1, target.getMaxNumberOfTargets());
        return target.possibleTargets(a.getId(), ability, game).stream()
                .map(game::getCard).map(Card::getName).sorted().collect(Collectors.toList());
    }

    private void capture(Game game) {
        if (sourceId == null || game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        StackObject top = game.getStack().getFirstOrNull();
        boolean fromLantern = top instanceof StackAbility && sourceId.equals(top.getSourceId());
        if (!result.has("entry") && fromLantern && top.getStackAbility() instanceof TriggeredAbility) {
            assertNotNull(targetName);
            assertEquals(a.getId(), top.getControllerId());
            assertNotEquals(sourceId, top.getId());
            TriggeredAbility trigger = (TriggeredAbility) top.getStackAbility();
            assertTrue(trigger instanceof EntersBattlefieldTriggeredAbility);
            targetId = trigger.getFirstTarget();
            Card target = game.getCard(targetId);
            assertEquals(targetName, target.getName());
            targetStamp = target.getZoneChangeCounter(game);
            JsonObject entry = zones(game);
            TriggeredAbility unchosen = (TriggeredAbility) trigger.copy();
            unchosen.getTargets().clearChosen();
            entry.add("legal_targets", JSON.toJsonTree(legalTargets(game, unchosen)));
            entry.addProperty("target", target.getName());
            result.add("entry", entry);
        }
        if (response.equals("vacuum") && fromLantern && targetId != null
                && game.getState().getZone(targetId) == Zone.EXILED) {
            vacuumStamp = game.getState().getZoneChangeCounter(targetId);
            assertNotEquals(targetStamp, vacuumStamp);
        }
        if (!result.has("activation") && fromLantern && top.getStackAbility() instanceof ActivatedAbility) {
            assertEquals(1, game.getStack().size());
            assertEquals(a.getId(), top.getControllerId());
            assertNotEquals(sourceId, top.getId());
            assertNull(game.getPermanent(sourceId));
            assertEquals(flag("leyline") ? Zone.EXILED : Zone.GRAVEYARD, game.getState().getZone(sourceId));
            assertNotEquals(battlefieldStamp, game.getState().getZoneChangeCounter(sourceId));
            JsonObject activation = zones(game);
            activation.addProperty("mana_paid", top.getStackAbility().getManaCostsToPay().getPayment().count());
            activation.addProperty("targets", top.getStackAbility().getTargets().size());
            activation.addProperty("stack_size", game.getStack().size());
            result.add("activation", activation);
        }
        if (result.has("activation") && top instanceof Spell
                && (top.getName().equals("Stifle") || top.getName().equals("Lightning Bolt"))) {
            assertEquals(2, game.getStack().size());
            responseOnStack = true;
        }
        if (result.has("activation") && !result.has("before_resolution") && fromLantern
                && (!response.equals("bolt") || responseOnStack) && !response.equals("stifle")) {
            result.add("before_resolution", zones(game));
            if (!draw) {
                game.getPlayer(b.getId()).getGraveyard().getCards(game).forEach(
                        c -> swept.put(c.getId(), c.getZoneChangeCounter(game)));
            }
        }
    }

    @Test public void lantern() throws Exception {
        a = mirrored ? playerB : playerA;
        b = mirrored ? playerA : playerB;
        activePlayer = a;
        draw = flag("draw");
        response = window.has("response") ? window.get("response").getAsString() : "";
        targetName = window.has("target") ? window.get("target").getAsString() : null;
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Swamp");
        addCard(Zone.LIBRARY, b, "Plains");
        addCard(Zone.HAND, a, CARD);
        addCard(Zone.HAND, a, "Counterspell");
        addCard(Zone.HAND, b, "Forest");
        addCard(Zone.BATTLEFIELD, a, "Island", 2);
        addCard(Zone.BATTLEFIELD, b, "Island");
        addCard(Zone.BATTLEFIELD, b, "Mountain");
        window.getAsJsonArray("own").forEach(c -> addCard(Zone.GRAVEYARD, a, c.getAsString()));
        window.getAsJsonArray("opponent").forEach(c -> addCard(Zone.GRAVEYARD, b, c.getAsString()));
        if (flag("leyline")) addCard(Zone.BATTLEFIELD, b, "Leyline of the Void");
        if (flag("thrull")) addCard(Zone.BATTLEFIELD, b, "Doorkeeper Thrull");
        if (targetName != null) addTarget(a, targetName);
        switch (response) {
            case "vacuum":
                addCard(Zone.BATTLEFIELD, b, "Ghost Vacuum");
                activateAbility(1, MAIN, b, "{T}: Exile", targetName, ENTRY);
                break;
            case "stifle":
                addCard(Zone.HAND, b, "Stifle");
                castSpell(1, MAIN, b, "Stifle", "stack ability (" + DRAW, DRAW);
                break;
            case "bolt":
                addCard(Zone.HAND, b, "Lightning Bolt");
                castSpell(1, MAIN, b, "Lightning Bolt", "targetPlayer=" + a.getName(), SWEEP);
                break;
            default: break;
        }

        runCode("before cast", 1, MAIN, a, (info, player, game) -> {
            Card card = player.getHand().getCards(game).stream()
                    .filter(c -> c.getName().equals(CARD)).findFirst().orElseThrow(AssertionError::new);
            sourceId = card.getId();
            stackStamp = card.getZoneChangeCounter(game);
        });
        activateManaAbility(1, MAIN, a, "{T}: Add {U}");
        castSpell(1, MAIN, a, CARD);
        runCode("on the stack", 1, MAIN, a, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            Spell spell = (Spell) game.getStack().peek();
            assertEquals(sourceId, spell.getSourceId());
            assertEquals(a.getId(), spell.getControllerId());
            int fresh = game.getState().getZoneChangeCounter(sourceId);
            assertNotEquals(stackStamp, fresh);
            stackStamp = fresh;
            JsonObject cast = new JsonObject();
            cast.addProperty("mana_paid", spell.getSpellAbility().getManaCostsToPay().getPayment().count());
            cast.addProperty("mana_value", spell.getManaValue());
            result.add("cast", cast);
        });
        waitStackResolved(1, MAIN, a);
        runCode("after entry", 1, MAIN, a, (info, player, game) -> {
            Permanent source = game.getPermanent(sourceId);
            assertNotNull(source);
            assertFalse(source.isTapped());
            assertEquals(a.getId(), source.getControllerId());
            battlefieldStamp = source.getZoneChangeCounter(game);
            assertNotEquals(stackStamp, battlefieldStamp);
            assertEquals(targetName != null, result.has("entry"));
            if (targetName == null) {
                JsonObject entry = zones(game);
                List<String> legal = Collections.emptyList();
                if (!flag("thrull")) {
                    TriggeredAbility trigger = source.getAbilities(game).stream()
                            .filter(EntersBattlefieldTriggeredAbility.class::isInstance)
                            .map(TriggeredAbility.class::cast).findFirst().orElseThrow(AssertionError::new);
                    legal = legalTargets(game, trigger);
                    assertTrue(legal.isEmpty());
                }
                entry.add("legal_targets", JSON.toJsonTree(legal));
                result.add("entry", entry);
            } else {
                assertEquals(Zone.EXILED, game.getState().getZone(targetId));
                int fresh = game.getState().getZoneChangeCounter(targetId);
                assertNotEquals(targetStamp, fresh);
                if (response.equals("vacuum")) assertEquals(vacuumStamp, fresh);
            }
            List<Integer> costs = source.getAbilities(game).getActivatedAbilities(Zone.BATTLEFIELD).stream()
                    .map(ability -> ability.getManaCosts().manaValue()).sorted().collect(Collectors.toList());
            assertEquals(Arrays.asList(0, 1), costs);
            result.getAsJsonObject("entry").add("activation_costs", JSON.toJsonTree(costs));
            result.add("entry_final", zones(game));
            game.getState().addWatcher(new TapTrace(sourceId));
        });

        if (draw) activateManaAbility(1, MAIN, a, "{T}: Add {U}");
        activateAbility(1, MAIN, a, draw ? DRAW : SWEEP);
        waitStackResolved(1, MAIN, a);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(currentGame.getStack().isEmpty());
        assertTrue(result.has("activation"));
        TapTrace taps = currentGame.getState().getWatcher(TapTrace.class);
        assertEquals(Collections.singletonList(a.getId()), taps.controllers);
        if (response.equals("stifle") || response.equals("bolt")) assertTrue(responseOnStack);
        if (response.equals("stifle")) result.add("before_resolution", zones(currentGame));
        assertTrue(result.has("before_resolution"));
        swept.forEach((id, stamp) -> {
            assertEquals(Zone.EXILED, currentGame.getState().getZone(id));
            assertNotEquals((int) stamp, currentGame.getState().getZoneChangeCounter(id));
        });
        result.add("final", zones(currentGame));

        String name = window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty("magicai.lantern.output"), name),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
