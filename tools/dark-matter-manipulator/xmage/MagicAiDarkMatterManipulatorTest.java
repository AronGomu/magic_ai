package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.counters.CounterType;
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
import java.util.Comparator;
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiDarkMatterManipulatorTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.manipulator.";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String CARD = "Dark Matter Manipulator";
    private static final String CRYPT = "Tormod's Crypt";
    private static final String INVOKE = "Invoke the Winds";

    private final JsonObject window;
    private final int seat;
    private final JsonObject result = new JsonObject();
    private TestPlayer a;
    private TestPlayer b;
    private UUID id;
    private int handStamp;
    private int stackStamp;
    private int battlefieldStamp;

    public MagicAiDarkMatterManipulatorTest(String name, JsonObject window, int seat) {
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
            for (int seat : new int[]{0, 1}) rows.add(new Object[]{row.get("name").getAsString(), row, seat});
        });
        return rows;
    }

    private JsonObject state(Game game, Card card, UUID controller) {
        JsonObject row = new JsonObject();
        row.add("stats", JSON.toJsonTree(Arrays.asList(card.getPower().getValue(), card.getToughness().getValue())));
        row.addProperty("controller", a.getId().equals(controller) ? "caster" : "opponent");
        row.addProperty("stack_size", game.getStack().size());
        List<Player> players = Arrays.asList(game.getPlayer(a.getId()), game.getPlayer(b.getId()));
        row.add("library_sizes", JSON.toJsonTree(players.stream().map(p -> p.getLibrary().size()).collect(Collectors.toList())));
        row.add("graveyards", JSON.toJsonTree(players.stream().map(p -> p.getGraveyard().getCards(game)
                .stream().map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        row.add("exile", JSON.toJsonTree(players.stream().map(p -> game.getExile().getCardsOwned(game, p.getId())
                .stream().sorted(Comparator.comparing(Card::getName))
                .map(c -> Arrays.asList(c.getName(), c.getCounters(game).getCount(CounterType.VOID)))
                .collect(Collectors.toList())).collect(Collectors.toList())));
        return row;
    }

    private static void printed(Card card, Game game) {
        assertEquals(CARD, card.getName());
        assertTrue(card.getCardType(game).contains(CardType.CREATURE));
        assertTrue(card.getColor(game).isBlack());
        assertEquals(1, card.getColor(game).getColorCount());
        assertTrue(card.getSubtype(game).contains(SubType.HUMAN));
        assertTrue(card.getSubtype(game).contains(SubType.WARLOCK));
        assertEquals(1, card.getManaValue());
        assertEquals(1, card.getPower().getValue());
        assertEquals(2, card.getToughness().getValue());
    }

    private Permanent permanent(Game game, TestPlayer controller) {
        Permanent card = game.getPermanent(id);
        assertNotNull(card);
        assertEquals(a.getId(), card.getOwnerId());
        assertEquals(controller.getId(), card.getControllerId());
        return card;
    }

    private void castAndMill() {
        runCode("observe the creature in hand", 1, MAIN, a, (info, player, game) -> {
            Card hand = player.getHand().getCards(game).stream().filter(c -> CARD.equals(c.getName()))
                    .findFirst().orElseThrow(AssertionError::new);
            printed(hand, game);
            id = hand.getId();
            handStamp = hand.getZoneChangeCounter(game);
        });
        activateManaAbility(1, MAIN, a, "{T}: Add {B}");
        castSpell(1, MAIN, a, CARD);
        runCode("observe the paid creature spell", 1, MAIN, a, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            Spell spell = (Spell) game.getStack().peek();
            assertEquals(id, spell.getSourceId());
            assertEquals(a.getId(), spell.getControllerId());
            assertTrue(spell.getStackAbility().getTargets().isEmpty());
            assertEquals(1, spell.getStackAbility().getManaCostsToPay().getPayment().getBlack());
            assertEquals(1, spell.getStackAbility().getManaCostsToPay().getPayment().count());
            assertFalse(player.getHand().contains(id));
            stackStamp = game.getState().getZoneChangeCounter(id);
            assertNotEquals(handStamp, stackStamp);
            printed(spell.getCard(), game);
            result.add("cast", state(game, spell.getCard(), spell.getControllerId()));
        });
        waitStackResolved(1, MAIN, a, true);
        runCode("observe the creature and its pending mill", 1, MAIN, a, (info, player, game) -> {
            Permanent card = permanent(game, a);
            battlefieldStamp = card.getZoneChangeCounter(game);
            assertNotEquals(stackStamp, battlefieldStamp);
            assertEquals(1, game.getStack().size());
            StackAbility trigger = (StackAbility) game.getStack().peek();
            assertTrue(trigger.isTriggeredAbility());
            assertEquals(id, trigger.getSourceId());
            assertEquals(a.getId(), trigger.getControllerId());
            assertTrue(trigger.getTargets().isEmpty());
            result.add("entry", state(game, card, card.getControllerId()));
        });
        waitStackResolved(1, MAIN, a);
        runCode("observe the mill resolution", 1, MAIN, a, (info, player, game) -> {
            assertTrue(game.getStack().isEmpty());
            assertEquals(20, player.getLife());
            Permanent card = permanent(game, a);
            result.add("mill", state(game, card, card.getControllerId()));
        });
    }

    @Test
    public void manipulator() throws Exception {
        a = seat == 0 ? playerA : playerB;
        b = seat == 0 ? playerB : playerA;
        activePlayer = a;
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.HAND, a, CARD);
        addCard(Zone.HAND, b, "Brainstorm");
        addCard(Zone.BATTLEFIELD, a, "Swamp");
        addCard(Zone.BATTLEFIELD, a, "Island");
        addCard(Zone.LIBRARY, b, "Swamp");
        JsonArray library = window.getAsJsonArray("library");
        for (int i = library.size() - 1; i >= 0; i--) addCard(Zone.LIBRARY, a, library.get(i).getAsString());
        for (int i = 0; i < window.get("graveyard").getAsInt(); i++) addCard(Zone.GRAVEYARD, a, "Forest");
        for (int i = 0; i < window.get("opponent_graveyard").getAsInt(); i++) addCard(Zone.GRAVEYARD, b, "Forest");
        if (window.has("voidwalker")) addCard(Zone.BATTLEFIELD, b, "Dauthi Voidwalker");
        if (window.has("crypt")) addCard(Zone.BATTLEFIELD, b, CRYPT);
        if (window.has("change_controller")) {
            addCard(Zone.HAND, b, INVOKE);
            addCard(Zone.BATTLEFIELD, b, "Island", 5);
        }
        castAndMill();
        if (window.has("crypt")) {
            waitStackResolved(1, MAIN, b);
            activateAbility(1, MAIN, b, "{T}, Sacrifice", a);
            runCode("observe the Crypt activation", 1, MAIN, b, (info, player, game) -> {
                assertEquals(1, game.getStack().size());
                StackAbility ability = (StackAbility) game.getStack().peek();
                assertEquals(b.getId(), ability.getControllerId());
                assertEquals(a.getId(), ability.getFirstTarget());
                Permanent card = permanent(game, a);
                result.add("crypt_pending", state(game, card, card.getControllerId()));
            });
            waitStackResolved(1, MAIN, b);
            runCode("observe the exiled graveyard", 1, MAIN, b, (info, player, game) -> {
                Permanent card = permanent(game, a);
                result.add("crypt_resolved", state(game, card, card.getControllerId()));
            });
        }
        if (window.has("change_controller")) {
            castSpell(2, MAIN, b, INVOKE, CARD);
            waitStackResolved(2, MAIN, b);
            runCode("observe power after control changes", 2, MAIN, b, (info, player, game) -> {
                Permanent card = permanent(game, b);
                assertEquals(battlefieldStamp, card.getZoneChangeCounter(game));
                result.add("control_resolved", state(game, card, card.getControllerId()));
            });
        }
        setStrictChooseMode(true);
        setStopAt(window.has("change_controller") ? 2 : 1, PhaseStep.BEGIN_COMBAT);
        execute();

        String file = window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.write(Paths.get(System.getProperty(IO + "output"), file), JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
