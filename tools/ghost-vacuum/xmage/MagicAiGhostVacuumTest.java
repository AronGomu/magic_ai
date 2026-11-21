package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.keyword.FlyingAbility;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.StackAbility;
import mage.game.stack.StackObject;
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
import java.util.Comparator;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiGhostVacuumTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String VACUUM = "Ghost Vacuum";
    private static final String EXILE = "{T}: Exile";
    private static final String RETURN = "{6}, {T}, Sacrifice";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private final JsonObject window;
    private final boolean mirrored;
    private final JsonArray exiles = new JsonArray();
    private final Set<UUID> seen = new HashSet<>();
    private TestPlayer a;
    private TestPlayer b;
    private JsonObject returnActivation;
    private int sourceZoneCounter;

    public MagicAiGhostVacuumTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty("magicai.ghost-vacuum.input"))),
                StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(input).getAsJsonArray().forEach(row -> {
            JsonObject window = row.getAsJsonObject();
            for (boolean mirrored : new boolean[]{false, true}) {
                rows.add(new Object[]{window.get("name").getAsString(), window, mirrored});
            }
        });
        return rows;
    }

    private String role(UUID id) {
        return a.getId().equals(id) ? "activator" : "opponent";
    }

    private int turn(JsonObject row, String key) {
        return row.has(key) ? row.get(key).getAsInt() : 0;
    }

    private void capture(Game game) {
        if (game.getTurnStepType() != MAIN) return;
        StackObject top = game.getStack().getFirstOrNull();
        if (!(top instanceof StackAbility) || !top.getControllerId().equals(a.getId())) return;
        Card card = game.getCard(top.getSourceId());
        if (card == null || !card.getName().equals(VACUUM) || !seen.add(top.getId())) return;
        Ability ability = top.getStackAbility();
        JsonObject check = new JsonObject();
        check.addProperty("turn", game.getTurnNum());
        check.addProperty("stack_size", game.getStack().size());
        assertEquals(1, game.getStack().size());
        if (!ability.getTargets().isEmpty()) {
            Permanent permanent = game.getPermanent(card.getId());
            UUID targetId = ability.getFirstTarget();
            Card target = game.getCard(targetId);
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(targetId));
            assertNotNull(permanent);
            assertTrue(permanent.isTapped());
            int generation = permanent.getZoneChangeCounter(game);
            if (exiles.size() == 0) sourceZoneCounter = generation;
            if (game.getTurnNum() == turn(window, "recast_turn")) {
                assertNotEquals(sourceZoneCounter, generation);
            }
            check.addProperty("source_tapped", permanent.isTapped());
            check.addProperty("target", target.getName());
            check.addProperty("owner", role(target.getOwnerId()));
            exiles.add(check);
        } else {
            assertNull(returnActivation);
            assertNull(game.getPermanent(card.getId()));
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(card.getId()));
            assertEquals(6, ability.getManaCostsToPay().getPayment().count());
            check.addProperty("mana_paid", ability.getManaCostsToPay().getPayment().count());
            check.addProperty("lands_tapped", game.getBattlefield().getAllActivePermanents().stream()
                    .filter(p -> p.getControllerId().equals(a.getId()) && p.isLand(game) && p.isTapped()).count());
            check.addProperty("targets", ability.getTargets().size());
            check.addProperty("source_in_graveyard", game.getState().getZone(card.getId()) == Zone.GRAVEYARD);
            returnActivation = check;
        }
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

    private JsonObject state(Game game) {
        JsonObject result = new JsonObject();
        List<List<String>> graveyards = new ArrayList<>();
        List<List<String>> exile = new ArrayList<>();
        for (TestPlayer p : Arrays.asList(a, b)) {
            graveyards.add(game.getPlayer(p.getId()).getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            exile.add(game.getExile().getAllCards(game).stream()
                    .filter(card -> card.getOwnerId().equals(p.getId()))
                    .map(Card::getName).sorted().collect(Collectors.toList()));
        }
        result.add("graveyard", JSON.toJsonTree(graveyards));
        result.add("exile", JSON.toJsonTree(exile));
        JsonArray creatures = new JsonArray();
        game.getBattlefield().getAllActivePermanents().stream().filter(p -> p.isCreature(game))
                .sorted(Comparator.comparing(Card::getName)).forEach(p -> {
                    JsonObject value = new JsonObject();
                    value.addProperty("card", p.getName());
                    value.addProperty("owner", role(p.getOwnerId()));
                    value.addProperty("controller", role(p.getControllerId()));
                    value.addProperty("tapped", p.isTapped());
                    value.addProperty("artifact", p.isArtifact(game));
                    value.add("stats", JSON.toJsonTree(Arrays.asList(p.getPower().getValue(), p.getToughness().getValue())));
                    value.add("subtypes", JSON.toJsonTree(p.getSubtype(game).stream()
                            .map(Object::toString).sorted().collect(Collectors.toList())));
                    value.addProperty("flying", p.hasAbility(FlyingAbility.getInstance(), game));
                    value.addProperty("flying_counters", p.getCounters(game).getCount(CounterType.FLYING));
                    creatures.add(value);
                });
        result.add("returned", creatures);
        result.addProperty("stack_size", game.getStack().size());
        return result;
    }

    @Test public void ghostVacuum() throws Exception {
        a = mirrored ? playerB : playerA;
        b = mirrored ? playerA : playerB;
        activePlayer = a;
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Mountain", 4);
        addCard(Zone.LIBRARY, b, "Forest", 4);
        String response = window.has("response") ? window.get("response").getAsString() : "";
        int recast = turn(window, "recast_turn");
        addCard(Zone.BATTLEFIELD, a, VACUUM);
        addCard(Zone.BATTLEFIELD, a, "Island", recast == 0 ? 6 : 7);
        addCard(Zone.BATTLEFIELD, b, "Island");
        addCard(Zone.BATTLEFIELD, b, "Plains", 2);
        addCard(Zone.GRAVEYARD, a, "Delver of Secrets");
        addCard(Zone.GRAVEYARD, b, "Ornithopter");
        addCard(Zone.GRAVEYARD, b, "Ponder");
        if (window.has("cage")) addCard(Zone.BATTLEFIELD, b, "Grafdigger's Cage");
        switch (response) {
            case "crypt":
                addCard(Zone.BATTLEFIELD, b, "Tormod's Crypt");
                activateAbility(1, MAIN, b, "{T}, Sacrifice", b);
                break;
            case "destroy":
                addCard(Zone.HAND, b, "Disenchant");
                castSpell(1, MAIN, b, "Disenchant", VACUUM);
                break;
            case "bounce":
                addCard(Zone.HAND, b, "Boomerang Basics");
                castSpell(2, MAIN, b, "Boomerang Basics", VACUUM);
                castSpell(recast, MAIN, a, VACUUM);
                waitStackResolved(recast, MAIN, a);
                break;
            case "stifle":
                addCard(Zone.HAND, b, "Stifle");
                castSpell(3, MAIN, b, "Stifle", "stack ability (" + RETURN);
                break;
            default: break;
        }
        int last = 1;
        for (JsonElement item : window.getAsJsonArray("exiles")) {
            JsonObject exile = item.getAsJsonObject();
            last = turn(exile, "turn");
            activateAbility(last, MAIN, a, EXILE, exile.get("target").getAsString());
        }
        int returnTurn = turn(window, "return_turn");
        if (returnTurn > 0) {
            activateAbility(returnTurn, MAIN, a, RETURN);
            last = returnTurn;
        }
        setStrictChooseMode(true);
        setStopAt(last, PhaseStep.BEGIN_COMBAT);
        execute();
        assertEquals(window.getAsJsonArray("exiles").size(), exiles.size());
        assertEquals(returnTurn > 0, returnActivation != null);
        JsonObject finalState = state(currentGame);
        assertEquals(window.getAsJsonArray("returned").size(), finalState.getAsJsonArray("returned").size());
        assertTrue(currentGame.getStack().isEmpty());
        JsonObject trace = new JsonObject();
        trace.add("exiles", exiles);
        trace.add("return_activation", returnActivation == null ? JsonNull.INSTANCE : returnActivation);
        trace.add("final", finalState);
        Files.write(Paths.get(System.getProperty("magicai.ghost-vacuum.output"),
                window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json")),
                trace.toString().getBytes(StandardCharsets.UTF_8));
    }
}
