package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.Mana;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.SuperType;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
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
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiHarbingerOfTheSeasTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.harbinger.";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String HARBINGER = "Harbinger of the Seas";
    private static final String MOON = "Blood Moon";
    private static final String VENTS = "Steam Vents";

    private final JsonObject window;
    private final int seat;
    private final Map<String, UUID> sources = new HashMap<>();
    private final Map<String, Integer> sourceBattlefieldStamps = new HashMap<>();
    private final Integer[] lifeOffers = new Integer[2];
    private final UUID[] entrants = new UUID[2];
    private final int[] entryStamps = new int[2];
    private boolean firstTapped;
    private final JsonObject result = new JsonObject();
    private TestPlayer a;
    private TestPlayer b;

    public MagicAiHarbingerOfTheSeasTest(JsonObject window, int seat) {
        this.window = window;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{index}, seat={1}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))),
                StandardCharsets.UTF_8);
        JsonParser.parseString(input).getAsJsonArray().forEach(window -> {
            for (int seat : new int[]{0, 1}) rows.add(new Object[]{window.getAsJsonObject(), seat});
        });
        return rows;
    }

    private static Card hand(Player owner, String name, Game game) {
        return owner.getHand().getCards(game).stream().filter(card -> card.getName().equals(name))
                .findFirst().orElseThrow(AssertionError::new);
    }

    private static Permanent permanent(Player owner, String name, Game game) {
        return game.getBattlefield().getAllActivePermanents(owner.getId()).stream()
                .filter(card -> card.getName().equals(name)).findFirst().orElseThrow(AssertionError::new);
    }

    private static JsonObject landState(Permanent land, Game game) {
        assertTrue(land.getCardType(game).contains(CardType.LAND));
        assertTrue(land.getColor(game).isColorless());
        JsonObject state = new JsonObject();
        state.add("subtypes", JSON.toJsonTree(land.getSubtype(game).stream().map(SubType::getDescription)
                .sorted().collect(Collectors.toList())));
        state.addProperty("basic", land.getSuperType(game).contains(SuperType.BASIC));
        return state;
    }

    private JsonObject lands(Game game) {
        Permanent forest = permanent(a, "Forest", game);
        Permanent dual = permanent(a, "Tropical Island", game);
        Permanent waste = permanent(b, "Wasteland", game);
        JsonObject row = new JsonObject();
        row.add("forest", landState(forest, game));
        row.add("dual", landState(dual, game));
        row.add("wasteland", landState(waste, game));
        row.addProperty("wasteland_destroy", waste.getAbilities(game).stream()
                .anyMatch(ability -> !ability.isManaAbility() && !ability.getTargets().isEmpty()));
        return row;
    }

    private static String manaName(Mana mana) {
        assertEquals(1, mana.count());
        if (mana.getBlue() == 1) return "Blue";
        if (mana.getRed() == 1) return "Red";
        assertEquals(1, mana.getColorless());
        return "Colorless";
    }

    private static List<String> manaChoices(Permanent land, Game game) {
        if (land.isTapped()) return Collections.emptyList();
        return land.getAbilities(game).getAvailableActivatedManaAbilities(Zone.BATTLEFIELD, land.getControllerId(), game)
                .stream().flatMap(ability -> ability.getNetMana(game).stream())
                .map(MagicAiHarbingerOfTheSeasTest::manaName).distinct().sorted().collect(Collectors.toList());
    }

    private static void checkCreature(Card card, Game game) {
        assertTrue(card.getCardType(game).contains(CardType.CREATURE));
        assertTrue(card.getColor(game).isBlue());
        assertTrue(card.getSubtype(game).contains(SubType.MERFOLK));
        assertTrue(card.getSubtype(game).contains(SubType.WIZARD));
        assertEquals(2, card.getPower().getValue());
        assertEquals(2, card.getToughness().getValue());
        assertEquals(3, card.getManaValue());
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private final class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override public boolean chooseUse(Outcome outcome, String message, Ability source, Game game) {
            if (message != null && message.contains("otherwise Steam Vents becomes tapped")) {
                int index = game.getTurnNum() - 1;
                assertEquals(game.getActivePlayerId(), getId());
                assertNull(lifeOffers[index]);
                assertTrue(message, message.startsWith("pay 2 life?"));
                lifeOffers[index] = 2;
                return index == 1;
            }
            return super.chooseUse(outcome, message, source, game);
        }
    }

    private void scriptCast(String name, JsonArray casts) {
        int[] handStamp = new int[1];
        int[] stackStamp = new int[1];
        JsonObject row = new JsonObject();
        runCode("observe " + name + " in hand", 1, MAIN, a, (info, player, game) -> {
            Card hand = hand(player, name, game);
            sources.put(name, hand.getId());
            handStamp[0] = hand.getZoneChangeCounter(game);
            if (name.equals(HARBINGER)) checkCreature(hand, game);
        });
        if (name.equals(HARBINGER)) {
            activateManaAbility(1, MAIN, a, "@island1 {T}: Add {U}");
            activateManaAbility(1, MAIN, a, "@island2 {T}: Add {U}");
            activateManaAbility(1, MAIN, a, "@green1 {T}: Add {G}");
        } else {
            assertEquals(MOON, name);
            activateManaAbility(1, MAIN, a, "@moonRed {T}: Add {R}");
            activateManaAbility(1, MAIN, a, "@green2 {T}: Add {G}");
            activateManaAbility(1, MAIN, a, "@green3 {T}: Add {G}");
        }
        castSpell(1, MAIN, a, name);
        runCode("observe " + name + " on the stack", 1, MAIN, a, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            Spell spell = (Spell) game.getStack().peek();
            assertEquals(sources.get(name), spell.getSourceId());
            assertEquals(player.getId(), spell.getControllerId());
            assertTrue(spell.getStackAbility().getTargets().isEmpty());
            stackStamp[0] = game.getState().getZoneChangeCounter(spell.getSourceId());
            assertNotEquals(handStamp[0], stackStamp[0]);
            if (name.equals(HARBINGER)) checkCreature(spell.getCard(), game);
            row.addProperty("spell", spell.getName());
            row.addProperty("mana_value", spell.getManaValue());
            row.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
            row.add("on_stack", lands(game));
        });
        waitStackResolved(1, MAIN, a);
        runCode("observe " + name + " on the battlefield", 1, MAIN, a, (info, player, game) -> {
            Permanent source = permanent(player, name, game);
            assertEquals(sources.get(name), source.getId());
            int stamp = source.getZoneChangeCounter(game);
            assertNotEquals(stackStamp[0], stamp);
            sourceBattlefieldStamps.put(name, stamp);
            if (name.equals(HARBINGER)) checkCreature(source, game);
            row.add("resolved", lands(game));
            casts.add(row);
        });
    }

    private void scriptEntry(TestPlayer owner, int turn) {
        int index = turn - 1;
        int[] handStamp = new int[1];
        runCode("observe Steam Vents in hand", turn, MAIN, owner, (info, player, game) -> {
            Card hand = hand(player, VENTS, game);
            entrants[index] = hand.getId();
            handStamp[0] = hand.getZoneChangeCounter(game);
        });
        playLand(turn, MAIN, owner, VENTS);
        waitStackResolved(turn, MAIN, owner);
        runCode("observe Steam Vents' entry", turn, MAIN, owner, (info, player, game) -> {
            Permanent land = permanent(player, VENTS, game);
            assertEquals(entrants[index], land.getId());
            entryStamps[index] = land.getZoneChangeCounter(game);
            assertNotEquals(handStamp[0], entryStamps[index]);
            assertEquals(player.getId(), land.getControllerId());
            assertEquals(0, land.getManaValue());
            assertEquals(1, player.getLandsPlayed());
            assertTrue(game.getStack().isEmpty());
            if (index == 0) firstTapped = land.isTapped();
            JsonObject row = new JsonObject();
            row.addProperty("life_offer", lifeOffers[index]);
            row.addProperty("life", player.getLife());
            row.addProperty("tapped", land.isTapped());
            row.add("land", landState(land, game));
            row.add("mana_choices", JSON.toJsonTree(manaChoices(land, game)));
            result.add(index == 0 ? "first_entry" : "restored_entry", row);
        });
    }

    private void scriptRemoval(String name, JsonArray removals) {
        String removal;
        if (name.equals(HARBINGER)) {
            removal = "Lightning Bolt";
            activateManaAbility(1, MAIN, a, "@boltRed {T}: Add {R}");
        } else {
            removal = "Disenchant";
            activateManaAbility(1, MAIN, a, "{T}: Add {W}");
            activateManaAbility(1, MAIN, a, "@dual {T}: Add {R}");
            runCode("observe mana produced by the converted dual", 1, MAIN, a, (info, player, game) ->
                    assertEquals(1, player.getManaPool().getMana().getRed()));
        }
        JsonObject row = new JsonObject();
        int[] life = new int[1];
        castSpell(1, MAIN, a, removal, name);
        runCode("observe pending " + removal, 1, MAIN, a, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            assertEquals(sources.get(name), permanent(player, name, game).getId());
            life[0] = player.getLife();
            row.addProperty("source", name);
            row.addProperty("removed_by", removal);
            row.add("on_stack", lands(game));
        });
        waitStackResolved(1, MAIN, a);
        runCode("observe " + name + " removed", 1, MAIN, a, (info, player, game) -> {
            UUID id = sources.get(name);
            assertTrue(player.getGraveyard().getCards(game).stream().anyMatch(card -> card.getId().equals(id)));
            assertNotEquals(sourceBattlefieldStamps.get(name).intValue(), game.getState().getZoneChangeCounter(id));
            Permanent entrant = permanent(player, VENTS, game);
            assertEquals(entrants[0], entrant.getId());
            assertEquals(entryStamps[0], entrant.getZoneChangeCounter(game));
            assertEquals(life[0], player.getLife());
            row.add("resolved", lands(game));
            row.add("entrant", landState(entrant, game));
            row.add("entrant_mana_choices", JSON.toJsonTree(manaChoices(entrant, game)));
            row.addProperty("entrant_tap_preserved", firstTapped == entrant.isTapped());
            row.addProperty("source_in_graveyard", true);
            removals.add(row);
        });
    }

    @Test
    public void harbinger() throws Exception {
        a = seat == 0 ? playerA : playerB;
        b = seat == 0 ? playerB : playerA;
        activePlayer = a;
        skipInitShuffling();
        List<String> ordered = new ArrayList<>();
        window.getAsJsonArray("sources").forEach(source -> {
            ordered.add(source.getAsString());
            addCard(Zone.HAND, a, source.getAsString());
        });
        addCard(Zone.HAND, a, "Lightning Bolt");
        addCard(Zone.HAND, a, "Disenchant");
        addCard(Zone.BATTLEFIELD, a, "Island@island1");
        addCard(Zone.BATTLEFIELD, a, "Island@island2");
        addCard(Zone.BATTLEFIELD, a, "Forest@green1");
        addCard(Zone.BATTLEFIELD, a, "Forest@green2");
        addCard(Zone.BATTLEFIELD, a, "Forest@green3");
        addCard(Zone.BATTLEFIELD, a, "Mountain@moonRed");
        addCard(Zone.BATTLEFIELD, a, "Mountain@boltRed");
        addCard(Zone.BATTLEFIELD, a, "Plains");
        addCard(Zone.BATTLEFIELD, a, "Tropical Island@dual");
        addCard(Zone.BATTLEFIELD, b, "Wasteland");
        for (TestPlayer player : Arrays.asList(a, b)) {
            removeAllCardsFromLibrary(player);
            addCard(Zone.LIBRARY, player, "Island", 2);
            addCard(Zone.HAND, player, VENTS);
        }
        runCode("observe original land types", 1, MAIN, a, (info, player, game) -> result.add("before", lands(game)));
        JsonArray casts = new JsonArray();
        result.add("casts", casts);
        ordered.forEach(name -> scriptCast(name, casts));
        scriptEntry(a, 1);

        JsonArray removals = new JsonArray();
        result.add("removals", removals);
        Collections.reverse(ordered);
        ordered.forEach(name -> scriptRemoval(name, removals));
        scriptEntry(b, 2);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.BEGIN_COMBAT);
        execute();
        assertTrue(result.has("restored_entry"));
        Files.write(Paths.get(System.getProperty(IO + "output"),
                        window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
