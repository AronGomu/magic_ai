package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackAbility;
import mage.game.stack.StackObject;
import mage.players.Player;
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
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiDreadOfNightTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.dread.";
    private static final String DREAD = "Dread of Night";
    private static final String PAINTER = "Painter's Servant";
    private static final String ZULAPORT = "Zulaport Cutthroat";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final JsonObject window;
    private final int seat;
    private final JsonObject projection = new JsonObject();
    private final JsonArray casts = new JsonArray();
    private List<TestPlayer> players;
    private JsonObject pendingTriggers;
    private int triggerCount;
    private UUID triggerController;

    public MagicAiDreadOfNightTest(JsonObject window, int seat) {
        this.window = window;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{index}, seat={1}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))), StandardCharsets.UTF_8);
        JsonParser.parseString(input).getAsJsonArray().forEach(window -> {
            for (int seat : new int[]{0, 1}) rows.add(new Object[]{window.getAsJsonObject(), seat});
        });
        return rows;
    }

    private static int number(JsonObject row, String field) {
        return row.has(field) ? row.get(field).getAsInt() : 0;
    }

    private static String white(Card card, Game game) {
        return card.getColor(game).isWhite() ? "white" : "nonwhite";
    }

    private JsonObject board(Game game) {
        List<List<String>> creatures = new ArrayList<>();
        List<List<String>> noncreatures = new ArrayList<>();
        List<List<String>> graveyards = new ArrayList<>();
        List<Integer> life = new ArrayList<>();
        for (TestPlayer seat : players) {
            Player player = game.getPlayer(seat.getId());
            List<Permanent> battlefield = game.getBattlefield().getAllActivePermanents(seat.getId());
            creatures.add(battlefield.stream().filter(card -> card.getCardType(game).contains(CardType.CREATURE))
                    .map(card -> (card.isToken() ? "Soldier" : card.getName()) + ":" + card.getPower().getValue()
                            + "/" + card.getToughness().getValue() + ":" + white(card, game))
                    .sorted().collect(Collectors.toList()));
            noncreatures.add(battlefield.stream().filter(card -> !card.getCardType(game).contains(CardType.CREATURE)
                            && !card.getCardType(game).contains(CardType.LAND))
                    .map(card -> card.getName() + ":" + white(card, game)).sorted().collect(Collectors.toList()));
            graveyards.add(player.getGraveyard().getCards(game).stream().map(Card::getName)
                    .sorted().collect(Collectors.toList()));
            life.add(player.getLife());
        }
        JsonObject row = new JsonObject();
        row.add("creatures", JSON.toJsonTree(creatures));
        row.add("noncreatures", JSON.toJsonTree(noncreatures));
        row.add("graveyards", JSON.toJsonTree(graveyards));
        row.add("life", JSON.toJsonTree(life));
        row.addProperty("stack_size", game.getStack().size());
        return row;
    }

    private final class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override public boolean priority(Game game) {
            if (pendingTriggers != null && game.getStack().getFirstOrNull() instanceof StackAbility) {
                assertEquals(triggerCount, game.getStack().size());
                for (StackObject trigger : game.getStack()) {
                    assertTrue(trigger instanceof StackAbility && ((StackAbility) trigger).isTriggeredAbility());
                    assertEquals(triggerController, trigger.getControllerId());
                    assertEquals(ZULAPORT, game.getCard(trigger.getSourceId()).getName());
                }
                pendingTriggers.add("after_spell", board(game));
                pendingTriggers = null;
            }
            return super.priority(game);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private static String manaAbility(String land) {
        switch (land) {
            case "Swamp": return "{T}: Add {B}";
            case "Plains": return "{T}: Add {W}";
            case "Island": return "{T}: Add {U}";
            default: throw new AssertionError("unexpected land " + land);
        }
    }

    private void script(JsonObject step) {
        TestPlayer actor = players.get(number(step, "player"));
        String name = step.get("spell").getAsString();
        JsonObject target = step.getAsJsonObject("target");
        Map<UUID, Integer> handStamps = new HashMap<>();
        runCode("record " + name + " hand identity", 1, MAIN, actor, (info, player, game) -> {
            for (Card card : player.getHand().getCards(game)) {
                if (name.equals(card.getName())) {
                    handStamps.put(card.getId(), card.getZoneChangeCounter(game));
                    if (DREAD.equals(name)) {
                        assertTrue(card.getColor(game).isBlack() && !card.getColor(game).isWhite());
                        assertTrue(card.getCardType(game).contains(CardType.ENCHANTMENT));
                        assertEquals(1, card.getManaValue());
                    }
                }
            }
            assertFalse(handStamps.isEmpty());
        });

        JsonArray mana = step.getAsJsonArray("mana");
        mana.forEach(land -> activateManaAbility(1, MAIN, actor, manaAbility(land.getAsString())));
        int triggers = number(step, "triggers");
        if (PAINTER.equals(name)) setChoice(actor, "White");
        if (triggers > 1) setChoice(actor, "Whenever {this}", triggers - 1);
        if (target == null) {
            castSpell(1, MAIN, actor, name);
        } else if (target.has("zone")) {
            String targetName = target.get("card").getAsString();
            castSpell(1, MAIN, actor, name, targetName, targetName);
        } else {
            castSpell(1, MAIN, actor, name, target.get("card").getAsString());
        }

        JsonObject row = new JsonObject();
        UUID[] source = new UUID[1];
        int[] timestamp = new int[1];
        casts.add(row);
        runCode("observe " + name + " on the stack", 1, MAIN, actor, (info, player, game) -> {
            Spell spell = (Spell) game.getStack().getFirstOrNull();
            assertNotNull(spell);
            assertEquals(name, spell.getName());
            assertEquals(player.getId(), spell.getControllerId());
            assertTrue(handStamps.containsKey(spell.getSourceId()));
            source[0] = spell.getSourceId();
            timestamp[0] = game.getState().getZoneChangeCounter(source[0]);
            assertNotEquals(handStamps.get(source[0]).intValue(), timestamp[0]);
            assertEquals(mana.size(), spell.getStackAbility().getManaCostsToPay().getPayment().count());
            assertEquals(target == null ? 0 : 1, spell.getSpellAbility().getTargets().size());

            JsonObject announcement = new JsonObject();
            announcement.addProperty("mana_value", spell.getManaValue());
            announcement.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
            announcement.addProperty("targets", spell.getSpellAbility().getTargets().size());
            announcement.addProperty("white", spell.getColor(game).isWhite());
            announcement.addProperty("enchantment", spell.getCardType(game).contains(CardType.ENCHANTMENT));
            announcement.add("stats", JSON.toJsonTree(spell.getCardType(game).contains(CardType.CREATURE)
                    ? Arrays.asList(spell.getPower().getValue(), spell.getToughness().getValue()) : null));
            row.add("spell", announcement);
            row.add("on_stack", board(game));
            if (triggers > 0) {
                pendingTriggers = row;
                triggerCount = triggers;
                triggerController = player.getId();
            }
        });
        if (step.has("hold") && step.get("hold").getAsBoolean()) return;

        waitStackResolved(1, MAIN, actor);
        runCode("observe " + name + " resolved", 1, MAIN, actor, (info, player, game) -> {
            assertNotNull(source[0]);
            assertNotEquals(timestamp[0], game.getState().getZoneChangeCounter(source[0]));
            assertTrue(game.getStack().isEmpty());
            if (DREAD.equals(name)) assertNotNull(game.getPermanent(source[0]));
            if (triggers > 0) assertTrue(row.has("after_spell"));
            row.add("resolved", board(game));
        });
    }

    @Test public void dreadOfNight() throws Exception {
        TestPlayer first = seat == 0 ? playerA : playerB;
        TestPlayer other = seat == 0 ? playerB : playerA;
        players = Arrays.asList(first, other);
        activePlayer = first;
        skipInitShuffling();
        for (int index = 0; index < players.size(); index++) {
            TestPlayer actor = players.get(index);
            removeAllCardsFromLibrary(actor);
            addCard(Zone.LIBRARY, actor, "Forest", 2);
            window.getAsJsonArray("battlefield").get(index).getAsJsonArray()
                    .forEach(card -> addCard(Zone.BATTLEFIELD, actor, card.getAsString()));
            window.getAsJsonArray("hands").get(index).getAsJsonArray()
                    .forEach(card -> addCard(Zone.HAND, actor, card.getAsString()));
        }
        addCard(Zone.HAND, other, "Ponder");
        runCode("observe starting battlefield", 1, MAIN, first,
                (info, player, game) -> projection.add("initial", board(game)));
        window.getAsJsonArray("casts").forEach(step -> script(step.getAsJsonObject()));
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertTrue(projection.has("initial"));
        assertTrue(currentGame.getStack().isEmpty());
        casts.forEach(row -> assertTrue(row.getAsJsonObject().has("on_stack")));
        projection.add("casts", casts);
        Files.write(Paths.get(System.getProperty(IO + "output"), window.get("name").getAsString()
                + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(projection).getBytes(StandardCharsets.UTF_8));
    }
}
