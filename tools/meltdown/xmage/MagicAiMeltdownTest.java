package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.stack.Spell;
import mage.players.Player;
import mage.util.CardUtil;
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
public class MagicAiMeltdownTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String MELTDOWN = "Meltdown";
    private static final String SERVO = "Servo Exhibition";
    private static final String TWINCAST = "Twincast";

    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private TestPlayer a;
    private TestPlayer b;
    private UUID handId;
    private int handStamp;
    private int stackStamp;

    public MagicAiMeltdownTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        JsonArray windows = JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.meltdown.input"))), StandardCharsets.UTF_8)).getAsJsonArray();
        List<Object[]> rows = new ArrayList<>();
        windows.forEach(entry -> {
            JsonObject row = entry.getAsJsonObject();
            for (boolean mirrored : new boolean[] {false, true}) {
                rows.add(new Object[] {row.get("name").getAsString(), row, mirrored});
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

        @Override public int announceX(int min, int max, String message, Game game, Ability source, boolean isManaPay) {
            if (handId != null && handId.equals(source.getSourceId())) {
                int x = window.get("x").getAsInt();
                assertTrue(x >= min && x <= max);
                return x;
            }
            return super.announceX(min, max, message, game, source, isManaPay);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private boolean flag(String key) {
        return window.has(key) && window.get(key).getAsBoolean();
    }

    private JsonObject zones(Game game) {
        List<List<String>> battlefield = new ArrayList<>();
        List<List<String>> graveyard = new ArrayList<>();
        List<List<String>> exile = new ArrayList<>();
        for (Player p : Arrays.asList(a, b)) {
            battlefield.add(game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getOwnerId().equals(p.getId()))
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            graveyard.add(game.getPlayer(p.getId()).getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            exile.add(game.getExile().getAllCards(game).stream()
                    .filter(card -> card.getOwnerId().equals(p.getId()))
                    .map(Card::getName).sorted().collect(Collectors.toList()));
        }
        JsonObject result = new JsonObject();
        result.add("battlefield", JSON.toJsonTree(battlefield));
        result.add("graveyard", JSON.toJsonTree(graveyard));
        result.add("exile", JSON.toJsonTree(exile));
        return result;
    }

    private JsonObject stack(Game game, Spell spell) {
        JsonObject result = new JsonObject();
        result.addProperty("x", CardUtil.getSourceCostsTag(game, spell.getSpellAbility(), "X", 0));
        result.addProperty("targets", spell.getSpellAbility().getTargets().size());
        result.addProperty("mana_value", spell.getManaValue());
        return result;
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        if (handId == null) {
            Card hand = game.getPlayer(a.getId()).getHand().getCards(game).stream()
                    .filter(c -> c.getName().equals(MELTDOWN)).findFirst().orElseThrow(AssertionError::new);
            handId = hand.getId();
            handStamp = hand.getZoneChangeCounter(game);
            assertEquals(1, hand.getManaValue());
        }
        if (!(game.getStack().getFirstOrNull() instanceof Spell)) return;
        Spell top = (Spell) game.getStack().getFirstOrNull();
        if (!MELTDOWN.equals(top.getName())) return;
        if (!result.has("cast")) {
            assertEquals(1, game.getStack().size());
            assertEquals(handId, top.getSourceId());
            assertEquals(a.getId(), top.getControllerId());
            stackStamp = game.getState().getZoneChangeCounter(handId);
            assertNotEquals(handStamp, stackStamp);
            JsonObject cast = stack(game, top);
            cast.addProperty("mana_paid", top.getStackAbility().getManaCostsToPay().getPayment().count());
            cast.add("zones", zones(game));
            result.add("cast", cast);
        } else if (flag("twincast") && top.isCopy()) {
            assertEquals(2, game.getStack().size());
            assertEquals(b.getId(), top.getControllerId());
            assertNotEquals(handId, top.getSourceId());
            JsonObject copy = stack(game, top);
            copy.addProperty("controller", "Opponent");
            result.add("copy", copy);
        } else if (flag("twincast") && result.has("copy") && !result.has("after_copy")) {
            assertEquals(1, game.getStack().size());
            assertEquals(handId, top.getSourceId());
            result.add("after_copy", zones(game));
        }
    }

    @Test public void meltdown() throws Exception {
        a = mirrored ? playerB : playerA;
        b = mirrored ? playerA : playerB;
        activePlayer = a;
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Swamp");
        addCard(Zone.LIBRARY, b, "Plains");
        addCard(Zone.HAND, a, MELTDOWN);
        addCard(Zone.HAND, b, "Lightning Bolt");
        addCard(Zone.BATTLEFIELD, a, "Mountain", window.get("mountains").getAsInt());
        addCard(Zone.BATTLEFIELD, b, "Forest");
        window.getAsJsonArray("caster_battlefield").forEach(card -> addCard(Zone.BATTLEFIELD, a, card.getAsString()));
        window.getAsJsonArray("opponent_battlefield").forEach(card -> addCard(Zone.BATTLEFIELD, b, card.getAsString()));
        if (flag("servo_exhibition")) {
            addCard(Zone.HAND, a, SERVO);
            addCard(Zone.BATTLEFIELD, a, "Plains", 2);
            activateManaAbility(1, MAIN, a, "{T}: Add {W}", 2);
            checkManaPool("Servo Exhibition funding", 1, MAIN, a, "W", 2);
            castSpell(1, MAIN, a, SERVO);
            waitStackResolved(1, MAIN, a);
        }
        if (flag("twincast")) {
            addCard(Zone.HAND, b, TWINCAST);
            addCard(Zone.BATTLEFIELD, b, "Island", 2);
        }
        castSpell(1, MAIN, a, MELTDOWN);
        if (flag("twincast")) castSpell(1, MAIN, b, TWINCAST, MELTDOWN, MELTDOWN);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        assertTrue(result.has("cast"));
        assertEquals(flag("twincast"), result.has("copy"));
        assertEquals(flag("twincast"), result.has("after_copy"));
        assertTrue(game.getStack().isEmpty());
        assertEquals(Zone.GRAVEYARD, game.getState().getZone(handId));
        assertNotEquals(stackStamp, game.getState().getZoneChangeCounter(handId));
        assertEquals(1, game.getCard(handId).getManaValue());
        result.add("final", zones(game));
        String name = window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty("magicai.meltdown.output"), name),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
