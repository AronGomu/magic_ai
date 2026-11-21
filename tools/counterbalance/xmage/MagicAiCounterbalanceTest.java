package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.TriggeredAbility;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackObject;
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
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.UUID;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiCounterbalanceTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String BALANCE = "Counterbalance";
    private static final String BOLT = "Lightning Bolt";
    private static final String VEIL = "Veil of Summer";
    private static final String PETAL = "Lotus Petal";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final JsonObject window;
    private final boolean mirrored;
    private final JsonArray traceChoices = new JsonArray();
    private UUID caster;
    private UUID watcher;
    private UUID hand;
    private UUID top;
    private int handStamp;
    private int stackStamp;
    private Spell spell;
    private JsonObject castState;
    private boolean veilDeclined;

    public MagicAiCounterbalanceTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        Path path = Paths.get(System.getProperty("magicai.counterbalance.input"));
        List<Object[]> rows = new ArrayList<>();
        for (JsonElement element : JsonParser.parseString(new String(Files.readAllBytes(path),
                StandardCharsets.UTF_8)).getAsJsonArray()) {
            JsonObject row = element.getAsJsonObject();
            for (boolean mirrored : new boolean[]{false, true}) {
                rows.add(new Object[]{row.get("name").getAsString(), row, mirrored});
            }
        }
        return rows;
    }

    private String card() {
        return window.get("card").getAsString();
    }

    private String castingName() {
        return window.has("half") ? window.get("half").getAsString() : card();
    }

    private int copies() {
        return window.has("copies") ? window.get("copies").getAsInt() : 1;
    }

    private boolean balance(Ability ability, Game game) {
        Permanent source = game.getPermanentOrLKIBattlefield(ability.getSourceId());
        return source != null && BALANCE.equals(source.getName());
    }

    private void capture(Game game) {
        if (caster == null || game.getTurnNum() != 1 || game.getTurnStepType() != MAIN || spell != null) return;
        Player player = game.getPlayer(caster);
        if (top == null && !window.get("top").isJsonNull()) {
            Card topCard = game.getPlayer(watcher).getLibrary().getFromTop(game);
            assertEquals(window.get("top").getAsString(), topCard.getName());
            top = topCard.getId();
        }
        if (hand == null) {
            Card inHand = player.getHand().getCards(game).stream()
                    .filter(card -> card.getName().equals(card())).findFirst().orElseThrow(AssertionError::new);
            hand = inHand.getId();
            handStamp = inHand.getZoneChangeCounter(game);
        }
        Spell watched = game.getStack().stream().filter(Spell.class::isInstance).map(Spell.class::cast)
                .filter(candidate -> candidate.getName().equals(castingName()))
                .findFirst().orElse(null);
        if (watched == null || game.getStack().size() < copies() + 1) return;
        assertEquals(caster, watched.getControllerId());
        assertEquals(hand, watched.getCard().getMainCard().getId());
        assertEquals(game.getStack().size(), copies() + 1);
        Set<UUID> sources = new HashSet<>();
        for (StackObject item : game.getStack()) {
            if (item == watched) continue;
            assertTrue(balance(item.getStackAbility(), game));
            assertEquals(watcher, item.getControllerId());
            assertTrue(item.getStackAbility().getTargets().isEmpty());
            assertTrue(sources.add(item.getSourceId()));
        }
        spell = watched;
        stackStamp = game.getState().getZoneChangeCounter(hand);
        assertNotEquals(handStamp, stackStamp);
        castState = new JsonObject();
        castState.addProperty("name", spell.getName());
        castState.addProperty("mana_value", spell.getManaValue());
        if (window.has("x")) castState.addProperty("x",
                CardUtil.getSourceCostsTag(game, spell.getSpellAbility(), "X", 0));
        else castState.add("x", JsonNull.INSTANCE);
        castState.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
        castState.addProperty("triggers", sources.size());
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private final class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override public boolean priority(Game game) {
            capture(game);
            boolean acted = super.priority(game);
            capture(game);
            return acted;
        }

        @Override public TriggeredAbility chooseTriggeredAbility(List<TriggeredAbility> abilities, Game game) {
            if (!abilities.isEmpty() && abilities.stream().allMatch(ability -> balance(ability, game))) {
                assertEquals(watcher, getId());
                assertEquals(copies(), abilities.size());
                assertNotEquals(abilities.get(0).getSourceId(), abilities.get(1).getSourceId());
                return abilities.get(0);
            }
            return super.chooseTriggeredAbility(abilities, game);
        }

        @Override public boolean chooseUse(Outcome outcome, String message, Ability ability, Game game) {
            if (!balance(ability, game)) return super.chooseUse(outcome, message, ability, game);
            assertEquals(watcher, getId());
            assertTrue(ability.getTargets().isEmpty());
            capture(game);
            if (spell == null) {
                assertTrue(window.has("veil"));
                assertFalse(veilDeclined);
                veilDeclined = true;
                return false;
            }
            int index = traceChoices.size();
            JsonArray answers = window.getAsJsonArray("choices");
            boolean reveal = top == null ? window.get("mana").getAsInt() == 0 : answers.get(index).getAsBoolean();
            JsonObject row = new JsonObject();
            row.addProperty("spell_on_stack", game.getStack().getSpell(spell.getId()) != null);
            row.addProperty("reveal", reveal);
            row.add("revealed", new JsonArray());
            traceChoices.add(row);
            return reveal;
        }

        @Override public void revealCards(String name, Cards cards, Game game) {
            if (BALANCE.equals(name)) {
                assertEquals(watcher, getId());
                JsonObject row = traceChoices.get(traceChoices.size() - 1).getAsJsonObject();
                assertTrue(row.get("reveal").getAsBoolean());
                Set<Card> revealed = cards.getCards(game);
                assertEquals(1, revealed.size());
                Card card = revealed.iterator().next();
                assertEquals(top, card.getId());
                row.getAsJsonArray("revealed").add(card.getName());
            }
            super.revealCards(name, cards, game);
        }
    }

    @Test public void counterbalance() throws Exception {
        TestPlayer a = mirrored ? playerB : playerA;
        TestPlayer b = mirrored ? playerA : playerB;
        activePlayer = a;
        caster = a.getId();
        watcher = b.getId();
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Island");
        if (!window.get("top").isJsonNull()) addCard(Zone.LIBRARY, b, window.get("top").getAsString());
        addCard(Zone.HAND, a, card());
        int mana = window.get("mana").getAsInt();
        if (mana > 0) addCard(Zone.BATTLEFIELD, a, "Mountain", mana);
        addCard(Zone.BATTLEFIELD, b, BALANCE, copies());
        if (window.has("x")) addCard(Zone.BATTLEFIELD, b, PETAL);
        if (window.has("veil")) {
            addCard(Zone.HAND, a, VEIL);
            addCard(Zone.BATTLEFIELD, a, "Forest");
            castSpell(1, MAIN, a, VEIL);
            waitStackResolved(1, MAIN, a);
        }
        if (card().equals(BOLT)) castSpell(1, MAIN, a, BOLT, b);
        else castSpell(1, MAIN, a, castingName());
        if (window.has("x")) setChoice(a, "X=" + window.get("x").getAsInt());
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        assertEquals(window.has("veil"), veilDeclined);
        assertNotNull(castState);
        assertTrue(game.getStack().isEmpty());
        Player aEnd = game.getPlayer(caster);
        Player bEnd = game.getPlayer(watcher);
        Card topCard = bEnd.getLibrary().getFromTop(game);
        assertEquals(top, topCard == null ? null : topCard.getId());
        assertEquals(caster, game.getCard(hand).getOwnerId());
        assertNotEquals(stackStamp, game.getState().getZoneChangeCounter(hand));
        JsonObject settled = new JsonObject();
        settled.addProperty("countered", spell.isCountered());
        settled.add("life", JSON.toJsonTree(Arrays.asList(aEnd.getLife(), bEnd.getLife())));
        String zone = game.getState().getZone(hand).name();
        settled.addProperty("spell_zone", zone.substring(0, 1) + zone.substring(1).toLowerCase(Locale.ROOT));
        settled.addProperty("library_size", bEnd.getLibrary().size());
        settled.addProperty("petal_on_board", game.getBattlefield().getAllActivePermanents(watcher).stream()
                .filter(permanent -> permanent.getName().equals(PETAL)).count());
        JsonObject result = new JsonObject();
        result.add("cast", castState);
        result.add("choices", traceChoices);
        result.add("settled", settled);
        Files.write(Paths.get(System.getProperty("magicai.counterbalance.output"),
                window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json")),
                result.toString().getBytes(StandardCharsets.UTF_8));
    }
}
