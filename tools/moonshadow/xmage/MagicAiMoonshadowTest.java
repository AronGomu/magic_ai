package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.MageObject;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.abilities.keyword.MenaceAbility;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackAbility;
import mage.players.Player;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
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

/** Headless comparison through the native strict priority and choice loop. */
@RunWith(Parameterized.class)
public class MagicAiMoonshadowTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String MOON = "Moonshadow";
    private static final String IO = "magicai.moonshadow.";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final JsonObject window;
    private final int seat;
    private final JsonObject result = new JsonObject();
    private TestPlayer a;
    private TestPlayer b;
    private UUID moonId;
    private int handStamp;
    private int stackStamp;

    public MagicAiMoonshadowTest(String name, JsonObject window, int seat) {
        this.window = window;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{0}, seat={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))),
                StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(input).getAsJsonArray().forEach(window -> {
            JsonObject row = window.getAsJsonObject();
            for (int i = 0; i < 2; i++) rows.add(new Object[]{row.get("name").getAsString(), row, i});
        });
        return rows;
    }

    private Permanent moon(Game game) {
        Permanent moon = game.getPermanent(moonId);
        assertNotNull(moon);
        assertEquals(MOON, moon.getName());
        assertEquals(a.getId(), moon.getControllerId());
        return moon;
    }

    private static int counters(Permanent moon, Game game) {
        return moon.getCounters(game).getCount(CounterType.M1M1);
    }

    private JsonObject state(Game game) {
        assertTrue(game.getStack().isEmpty());
        Permanent moon = moon(game);
        List<Player> players = Arrays.asList(game.getPlayer(a.getId()), game.getPlayer(b.getId()));
        JsonObject row = new JsonObject();
        row.addProperty("counters", counters(moon, game));
        row.add("stats", JSON.toJsonTree(Arrays.asList(moon.getPower().getValue(), moon.getToughness().getValue())));
        row.addProperty("menace", moon.getAbilities(game).containsClass(MenaceAbility.class));
        row.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).collect(Collectors.toList())));
        row.add("library_sizes", JSON.toJsonTree(players.stream().map(p -> p.getLibrary().size()).collect(Collectors.toList())));
        row.add("graveyards", JSON.toJsonTree(players.stream().map(p -> p.getGraveyard().getCards(game)
                .stream().map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        row.add("exile", JSON.toJsonTree(players.stream().map(p -> game.getExile().getCardsOwned(game, p.getId())
                .stream().map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        return row;
    }

    private void tap(String land) {
        String mana;
        switch (land) {
            case "Swamp": mana = "B"; break;
            case "Mountain": mana = "R"; break;
            default: throw new AssertionError("unexpected funding land " + land);
        }
        activateManaAbility(1, MAIN, a, "{T}: Add {" + mana + "}");
    }

    private void castMoon() {
        runCode("record Moonshadow's hand identity", 1, MAIN, a, (info, player, game) -> {
            Card hand = player.getHand().getCards(game).stream().filter(c -> MOON.equals(c.getName()))
                    .findFirst().orElseThrow(AssertionError::new);
            moonId = hand.getId();
            handStamp = hand.getZoneChangeCounter(game);
        });
        tap("Swamp");
        castSpell(1, MAIN, a, MOON);
        runCode("observe Moonshadow's paid spell", 1, MAIN, a, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            Spell spell = (Spell) game.getStack().peek();
            assertEquals(moonId, spell.getSourceId());
            assertEquals(a.getId(), spell.getControllerId());
            stackStamp = game.getState().getZoneChangeCounter(moonId);
            assertNotEquals(handStamp, stackStamp);
            assertTrue(spell.getColor(game).isBlack());
            assertEquals(1, spell.getColor(game).getColorCount());
            assertTrue(spell.getCardType(game).contains(CardType.CREATURE));
            assertTrue(spell.getSubtype(game).contains(SubType.ELEMENTAL));
            JsonObject row = new JsonObject();
            row.add("types", JSON.toJsonTree(spell.getCardType(game).stream().map(CardType::toString)
                    .sorted().collect(Collectors.toList())));
            row.add("subtypes", JSON.toJsonTree(spell.getSubtype(game).stream().map(SubType::getDescription)
                    .sorted().collect(Collectors.toList())));
            row.add("colors", JSON.toJsonTree(Arrays.asList("Black")));
            row.add("stats", JSON.toJsonTree(Arrays.asList(spell.getPower().getValue(), spell.getToughness().getValue())));
            row.addProperty("mana_value", spell.getManaValue());
            row.addProperty("targets", spell.getStackAbility().getTargets().size());
            row.addProperty("black_paid", spell.getStackAbility().getManaCostsToPay().getPayment().getBlack());
            result.add("cast", row);
        });
        waitStackResolved(1, MAIN, a, true);
        runCode("observe Moonshadow just after entry", 1, MAIN, a, (info, player, game) -> {
            Permanent moon = moon(game);
            assertNotEquals(stackStamp, moon.getZoneChangeCounter(game));
            assertEquals(6, counters(moon, game));
            result.add("entered", state(game));
        });
    }

    private void probe(JsonObject event, JsonObject eventResults) {
        String name = event.get("name").getAsString();
        String spell = event.get("spell").getAsString();
        event.getAsJsonArray("lands").forEach(land -> tap(land.getAsString()));
        if (event.has("target")) {
            castSpell(1, MAIN, a, spell, event.get("target").getAsString());
        } else if (event.has("target_self")) {
            castSpell(1, MAIN, a, spell, a);
        } else {
            castSpell(1, MAIN, a, spell);
        }
        if (event.has("discard")) setChoice(a, event.get("discard").getAsString());
        waitStackResolved(1, MAIN, a, true);
        JsonArray waves = new JsonArray();
        for (JsonElement expected : event.getAsJsonArray("waves")) {
            runCode("observe trigger wave for " + name, 1, MAIN, a, (info, player, game) -> {
                List<String> sources = new ArrayList<>();
                game.getStack().forEach(item -> {
                    assertTrue(item instanceof StackAbility);
                    StackAbility trigger = (StackAbility) item;
                    assertTrue(trigger.isTriggeredAbility());
                    assertEquals(a.getId(), trigger.getControllerId());
                    assertTrue(trigger.getTargets().isEmpty());
                    MageObject source = trigger.getSourcePermanentOrLKI(game);
                    assertNotNull(source);
                    sources.add(source.getName());
                });
                assertEquals(name, expected, JSON.toJsonTree(sources));
                JsonObject wave = new JsonObject();
                wave.add("sources", JSON.toJsonTree(sources));
                wave.addProperty("counters", counters(moon(game), game));
                waves.add(wave);
            });
            for (JsonElement ignored : expected.getAsJsonArray()) waitStackResolved(1, MAIN, a, true);
        }
        runCode("observe settled state for " + name, 1, MAIN, a, (info, player, game) -> {
            assertEquals(name, event.get("remaining").getAsInt(), counters(moon(game), game));
            JsonObject row = new JsonObject();
            row.add("waves", waves);
            row.add("settled", state(game));
            eventResults.add(name, row);
        });
    }

    @Test
    public void moonshadow() throws Exception {
        a = seat == 0 ? playerA : playerB;
        b = seat == 0 ? playerB : playerA;
        activePlayer = a;
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        // XMage's prepared library helper inserts each card on top.
        addCard(Zone.LIBRARY, a, "Island");
        JsonArray library = window.getAsJsonArray("library");
        for (int index = library.size() - 1; index >= 0; index--) addCard(Zone.LIBRARY, a, library.get(index).getAsString());
        addCard(Zone.LIBRARY, b, "Forest");
        addCard(Zone.HAND, b, "Ponder");
        addCard(Zone.HAND, a, MOON);
        window.getAsJsonArray("caster_battlefield").forEach(card -> addCard(Zone.BATTLEFIELD, a, card.getAsString()));
        window.getAsJsonArray("opponent_battlefield").forEach(card -> addCard(Zone.BATTLEFIELD, b, card.getAsString()));
        JsonArray events = window.getAsJsonArray("events");
        events.forEach(step -> {
            JsonObject event = step.getAsJsonObject();
            addCard(Zone.HAND, a, event.get("spell").getAsString());
            if (event.has("discard")) addCard(Zone.HAND, a, event.get("discard").getAsString());
        });
        castMoon();
        JsonObject eventResults = new JsonObject();
        result.add("events", eventResults);
        events.forEach(event -> probe(event.getAsJsonObject(), eventResults));
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertEquals(events.size(), eventResults.size());
        String file = window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.write(Paths.get(System.getProperty(IO + "output"), file), JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
