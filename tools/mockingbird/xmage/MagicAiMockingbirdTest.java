package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.keyword.FlyingAbility;
import mage.abilities.keyword.ShadowAbility;
import mage.cards.Card;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.target.Target;
import mage.util.CardUtil;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.io.Serializable;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiMockingbirdTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String BIRD = "Mockingbird";
    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject entry = new JsonObject();
    private JsonObject cast;
    private TestPlayer a;
    private UUID handId;
    private int handStamp;
    private int stackStamp;

    public MagicAiMockingbirdTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty("magicai.mockingbird.input"))),
                java.nio.charset.StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<Object[]>();
        JsonParser.parseString(input).getAsJsonArray().forEach(row -> {
            JsonObject window = row.getAsJsonObject();
            for (boolean mirrored : new boolean[]{false, true}) {
                rows.add(new Object[]{window.get("name").getAsString(), window, mirrored});
            }
        });
        return rows;
    }

    private String selected() {
        return window.get("copy").isJsonNull() ? null : window.get("copy").getAsString();
    }

    private boolean enteringBird(Ability source, Game game) {
        return handId != null && handId.equals(source.getSourceId())
                && game.getPermanentEntering(handId) != null;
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

        @Override public boolean chooseUse(Outcome outcome, String message, Ability source, Game game) {
            if (enteringBird(source, game)) {
                assertEquals(a.getId(), getId());
                entry.addProperty("optional", true);
                return selected() != null;
            }
            return super.chooseUse(outcome, message, source, game);
        }

        @Override public boolean choose(Outcome outcome, Target target, Ability source, Game game,
                                        Map<String, Serializable> options) {
            if (outcome != Outcome.Copy || !enteringBird(source, game)) {
                return super.choose(outcome, target, source, game, options);
            }
            assertEquals(a.getId(), getId());
            List<Permanent> choices = target.possibleTargets(getId(), source, game).stream()
                    .map(game::getPermanent).collect(Collectors.toList());
            List<String> names = choices.stream().map(Permanent::getName).sorted().collect(Collectors.toList());
            assertEquals(window.get("candidates"), JSON.toJsonTree(names));
            entry.add("candidates", JSON.toJsonTree(names));
            Permanent chosen = choices.stream().filter(p -> p.getName().equals(selected())).findFirst().orElseThrow(AssertionError::new);
            target.add(chosen.getId(), game);
            entry.addProperty("chosen", chosen.getName());
            return true;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private void capture(Game game) {
        if (a == null || game.getTurnNum() != 1 || game.getTurnStepType() != MAIN || cast != null) return;
        if (handId == null) {
            Card hand = game.getPlayer(a.getId()).getHand().getCards(game).stream().filter(c -> BIRD.equals(c.getName()))
                    .findFirst().orElseThrow(AssertionError::new);
            handId = hand.getId();
            handStamp = hand.getZoneChangeCounter(game);
            assertEquals(1, hand.getManaValue());
        }
        if (!(game.getStack().getFirstOrNull() instanceof Spell)) return;
        Spell top = (Spell) game.getStack().getFirstOrNull();
        assertEquals(BIRD, top.getName());
        assertEquals(handId, top.getSourceId());
        assertEquals(a.getId(), top.getControllerId());
        stackStamp = game.getState().getZoneChangeCounter(handId);
        assertNotEquals(handStamp, stackStamp);
        cast = new JsonObject();
        cast.addProperty("x", CardUtil.getSourceCostsTag(game, top.getSpellAbility(), "X", 0));
        int paid = top.getSpellAbility().getManaCostsToPay().getPayment().count();
        assertEquals(window.get("paid").getAsInt(), paid);
        cast.addProperty("mana_paid", paid);
        cast.addProperty("mana_value", top.getManaValue());
        cast.addProperty("targets", top.getSpellAbility().getTargets().size());
        cast.addProperty("stack_size", game.getStack().size());
    }

    private JsonObject state(Game game, Permanent card) {
        JsonObject result = new JsonObject();
        result.addProperty("name", card.getName());
        result.addProperty("mana_value", card.getManaValue());
        result.addProperty("actor_owns", card.getOwnerId().equals(a.getId()));
        result.addProperty("actor_controls", card.getControllerId().equals(a.getId()));
        result.addProperty("tapped", card.isTapped());
        result.addProperty("token", card.isToken());
        result.addProperty("artifact", card.isArtifact(game));
        result.add("stats", JSON.toJsonTree(Arrays.asList(card.getPower().getValue(), card.getToughness().getValue())));
        result.add("subtypes", JSON.toJsonTree(card.getSubtype(game).stream().map(Object::toString).sorted()
                .collect(Collectors.toList())));
        result.addProperty("flying", card.hasAbility(FlyingAbility.getInstance(), game));
        result.addProperty("shadow", card.hasAbility(ShadowAbility.getInstance(), game));
        result.addProperty("plus_counters", card.getCounters(game).getCount(CounterType.P1P1));
        return result;
    }

    @Test public void mockingbird() throws Exception {
        a = mirrored ? playerB : playerA;
        TestPlayer b = mirrored ? playerA : playerB;
        activePlayer = a;
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Mountain", 2);
        addCard(Zone.LIBRARY, b, "Forest", 2);
        addCard(Zone.HAND, a, BIRD);
        addCard(Zone.HAND, b, "Ponder");
        addCard(Zone.BATTLEFIELD, a, "Island", window.get("paid").getAsInt());
        addCard(Zone.BATTLEFIELD, a, "Ornithopter");
        addCard(Zone.BATTLEFIELD, a, "Stitcher's Supplier");
        addCard(Zone.BATTLEFIELD, b, "Delver of Secrets");
        addCard(Zone.BATTLEFIELD, b, "Dauthi Voidwalker");
        if (window.has("modifier")) addCard(Zone.BATTLEFIELD, a, window.get("modifier").getAsString());
        entry.add("chosen", JsonNull.INSTANCE);
        entry.add("candidates", JsonNull.INSTANCE);
        castSpell(1, MAIN, a, BIRD);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertNotNull(cast);
        assertTrue(entry.get("optional").getAsBoolean());
        Permanent entered = currentGame.getPermanent(handId);
        assertNotNull(entered);
        assertNotEquals(stackStamp, entered.getZoneChangeCounter(currentGame));
        assertEquals(selected() == null ? BIRD : selected(), entered.getName());
        assertTrue(currentGame.getStack().isEmpty());
        entry.add("permanent", state(currentGame, entered));
        entry.addProperty("stack_size", currentGame.getStack().size());
        JsonObject result = new JsonObject();
        result.add("cast", cast);
        result.add("entry", entry);
        String file = window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty("magicai.mockingbird.output"), file),
                JSON.toJson(result).getBytes(java.nio.charset.StandardCharsets.UTF_8));
    }
}
