package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.MageObject;
import mage.Mana;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.cards.ModalDoubleFacedCard;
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
import mage.target.Target;
import mage.target.common.TargetCardInYourGraveyard;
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
import java.util.List;
import java.util.Set;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiBloodMoonTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.blood-moon.";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String MOON = "Blood Moon";
    private static final String PONDER = "Ponder";
    private static final String SANCTUARY = "Mystic Sanctuary";

    private final JsonObject window;
    private final int seat;
    private final JsonObject result = new JsonObject();
    private final Integer[] lifePayments = new Integer[2];
    private final String[] returned = new String[2];
    private TestPlayer a;
    private TestPlayer b;
    private UUID moonId;
    private int moonHandStamp;
    private int moonStackStamp;
    private int moonBattlefieldStamp;
    private final UUID[] entrantIds = new UUID[2];
    private final int[] handStamps = new int[2];
    private int firstBattlefieldStamp;
    private boolean firstTapped;

    public MagicAiBloodMoonTest(JsonObject window, int seat) {
        this.window = window;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{index}, seat={1}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<Object[]>();
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))),
                StandardCharsets.UTF_8);
        JsonParser.parseString(input).getAsJsonArray().forEach(window -> {
            for (int seat : new int[]{0, 1}) rows.add(new Object[]{window.getAsJsonObject(), seat});
        });
        return rows;
    }

    private static Card hand(Player owner, String name, Game game) {
        return owner.getHand().getCards(game).stream().filter(c -> c.getName().equals(name))
                .findFirst().orElseThrow(AssertionError::new);
    }

    private static Permanent permanent(Player owner, String name, Game game) {
        return game.getBattlefield().getAllActivePermanents(owner.getId()).stream()
                .filter(c -> c.getName().equals(name)).findFirst().orElseThrow(AssertionError::new);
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

    private JsonObject watched(Game game) {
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
        if (mana.getGreen() == 1) return "Green";
        assertEquals(1, mana.getColorless());
        return "Colorless";
    }

    private static List<String> manaChoices(Permanent land, Game game) {
        if (land.isTapped()) return Collections.emptyList();
        return land.getAbilities(game).getAvailableActivatedManaAbilities(Zone.BATTLEFIELD, land.getControllerId(), game)
                .stream().flatMap(ability -> ability.getNetMana(game).stream())
                .map(MagicAiBloodMoonTest::manaName).distinct().sorted().collect(Collectors.toList());
    }

    private void scriptEntry(TestPlayer owner, int turn, String handName, String landName) {
        int index = turn - 1;
        runCode("record hand identity", turn, MAIN, owner, (info, player, game) -> {
            Card card = hand(player, handName, game);
            if (!handName.equals(landName)) {
                // XMage uses the separately registered face ID for the land permanent.
                card = ((ModalDoubleFacedCard) card).getRightHalfCard();
            }
            assertEquals(landName, card.getName());
            entrantIds[index] = card.getId();
            handStamps[index] = card.getZoneChangeCounter(game);
        });
        playLand(turn, MAIN, owner, landName);
        waitStackResolved(turn, MAIN, owner);
        runCode("record entry", turn, MAIN, owner, (info, player, game) -> {
            Permanent land = permanent(player, landName, game);
            assertEquals(entrantIds[index], land.getId());
            assertNotEquals(handStamps[index], land.getZoneChangeCounter(game));
            assertEquals(player.getId(), land.getOwnerId());
            assertEquals(player.getId(), land.getControllerId());
            assertEquals(0, land.getManaValue());
            assertEquals(1, player.getLandsPlayed());
            assertTrue(game.getStack().isEmpty());
            if (index == 0) {
                firstBattlefieldStamp = land.getZoneChangeCounter(game);
                firstTapped = land.isTapped();
            }
            if (returned[index] != null) {
                assertEquals(returned[index], player.getLibrary().getFromTop(game).getName());
                assertFalse(player.getGraveyard().getCards(game).stream().anyMatch(card -> card.getName().equals(PONDER)));
            }
            JsonObject row = new JsonObject();
            row.add("land", landState(land, game));
            row.addProperty("life_payment", lifePayments[index]);
            row.addProperty("life", player.getLife());
            row.addProperty("tapped", land.isTapped());
            row.add("mana_choices", JSON.toJsonTree(manaChoices(land, game)));
            row.addProperty("lands_played", player.getLandsPlayed());
            row.addProperty("returned_to_library", returned[index]);
            result.add(index == 0 ? "entry" : "next_entry", row);
        });
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private final class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            MageObject origin = source.getSourceObject(game);
            if (!(target.getOriginalTarget() instanceof TargetCardInYourGraveyard)
                    || origin == null || !SANCTUARY.equals(origin.getName())) {
                return super.chooseTarget(outcome, target, source, game);
            }
            assertEquals(game.getActivePlayerId(), getId());
            assertEquals(1, target.getMinNumberOfTargets());
            assertEquals(1, target.getMaxNumberOfTargets());
            Set<UUID> eligible = target.possibleTargets(getId(), source, game);
            assertEquals(1, eligible.size());
            Card chosen = game.getCard(eligible.iterator().next());
            assertEquals(getId(), chosen.getOwnerId());
            assertEquals(PONDER, chosen.getName());
            target.addTarget(chosen.getId(), source, game);
            return true;
        }

        @Override public boolean chooseUse(Outcome outcome, String message, Ability source, Game game) {
            int index = game.getTurnNum() - 1;
            if (message != null && message.contains("otherwise " + window.get("land").getAsString() + " becomes tapped")) {
                assertEquals(game.getActivePlayerId(), getId());
                assertNull(lifePayments[index]);
                int amount = window.get("entry_life").getAsInt();
                assertTrue(message, message.startsWith("pay " + amount + " life?"));
                lifePayments[index] = amount;
                return index == 1;
            }
            MageObject origin = source.getSourceObject(game);
            if (origin != null && SANCTUARY.equals(origin.getName())) {
                assertEquals(game.getActivePlayerId(), getId());
                assertNull(returned[index]);
                returned[index] = game.getCard(source.getFirstTarget()).getName();
                assertEquals(PONDER, returned[index]);
                return true;
            }
            return super.chooseUse(outcome, message, source, game);
        }
    }

    @Test
    public void moon() throws Exception {
        a = seat == 0 ? playerA : playerB;
        b = seat == 0 ? playerB : playerA;
        activePlayer = a;
        skipInitShuffling();
        addCard(Zone.HAND, a, MOON);
        addCard(Zone.HAND, a, "Disenchant");
        addCard(Zone.BATTLEFIELD, a, "Mountain");
        addCard(Zone.BATTLEFIELD, a, "Forest@green1");
        addCard(Zone.BATTLEFIELD, a, "Forest@green2");
        addCard(Zone.BATTLEFIELD, a, "Plains");
        addCard(Zone.BATTLEFIELD, a, "Tropical Island@dual");
        addCard(Zone.BATTLEFIELD, b, "Wasteland");
        String handName = window.get("hand").getAsString();
        String landName = window.get("land").getAsString();
        for (TestPlayer player : Arrays.asList(a, b)) {
            removeAllCardsFromLibrary(player);
            addCard(Zone.LIBRARY, player, "Forest", 2);
            addCard(Zone.HAND, player, handName);
            addCard(Zone.GRAVEYARD, player, PONDER);
            addCard(Zone.GRAVEYARD, player, "Grizzly Bears");
            int islands = window.get("islands").getAsInt();
            if (islands != 0) addCard(Zone.BATTLEFIELD, player, "Island", islands);
        }
        runCode("record Moon's hand identity", 1, MAIN, a, (info, player, game) -> {
            Card moon = hand(player, MOON, game);
            moonId = moon.getId();
            moonHandStamp = moon.getZoneChangeCounter(game);
        });
        activateManaAbility(1, MAIN, a, "{T}: Add {R}");
        activateManaAbility(1, MAIN, a, "@green1 {T}: Add {G}");
        activateManaAbility(1, MAIN, a, "@green2 {T}: Add {G}");
        castSpell(1, MAIN, a, MOON);
        runCode("observe ordinary spell on the stack", 1, MAIN, a, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            Spell spell = (Spell) game.getStack().peek();
            assertEquals(moonId, spell.getSourceId());
            assertEquals(player.getId(), spell.getControllerId());
            assertTrue(spell.getColor(game).isRed());
            moonStackStamp = game.getState().getZoneChangeCounter(moonId);
            assertNotEquals(moonHandStamp, moonStackStamp);
            JsonObject row = new JsonObject();
            row.addProperty("mana_value", spell.getManaValue());
            row.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
            row.add("lands", watched(game));
            result.add("cast", row);
        });
        waitStackResolved(1, MAIN, a);
        runCode("observe Moon's layer", 1, MAIN, a, (info, player, game) -> {
            Permanent moon = game.getPermanent(moonId);
            assertNotNull(moon);
            moonBattlefieldStamp = moon.getZoneChangeCounter(game);
            assertNotEquals(moonStackStamp, moonBattlefieldStamp);
            assertEquals(Collections.singletonList("Red"), manaChoices(permanent(player, "Tropical Island", game), game));
            result.add("resolved", watched(game));
        });
        scriptEntry(a, 1, handName, landName);

        activateManaAbility(1, MAIN, a, "{T}: Add {W}");
        activateManaAbility(1, MAIN, a, "@dual {T}: Add {R}");
        runCode("observe Moon-made mana", 1, MAIN, a, (info, player, game) ->
                assertEquals(1, player.getManaPool().getMana().getRed()));
        castSpell(1, MAIN, a, "Disenchant", MOON);
        runCode("Moon still active with Disenchant pending", 1, MAIN, a, (info, player, game) ->
                assertEquals(result.get("resolved"), watched(game)));
        waitStackResolved(1, MAIN, a);
        runCode("observe restored characteristics", 1, MAIN, a, (info, player, game) -> {
            assertTrue(player.getGraveyard().getCards(game).stream().anyMatch(card -> card.getId().equals(moonId)));
            assertNotEquals(moonBattlefieldStamp, game.getState().getZoneChangeCounter(moonId));
            Permanent first = permanent(player, landName, game);
            assertEquals(entrantIds[0], first.getId());
            assertEquals(firstBattlefieldStamp, first.getZoneChangeCounter(game));
            if (!first.isTapped()) {
                assertEquals(Arrays.asList(JSON.fromJson(window.get("mana"), String[].class)), manaChoices(first, game));
            }
            JsonObject row = new JsonObject();
            row.add("lands", watched(game));
            row.add("first_land", landState(first, game));
            row.addProperty("first_tap_preserved", firstTapped == first.isTapped());
            row.addProperty("stack_size", game.getStack().size());
            row.addProperty("moon_in_graveyard", true);
            result.add("restored", row);
        });

        runCode("Wasteland's original mana", 2, MAIN, b, (info, player, game) ->
                assertEquals(Collections.singletonList("Colorless"), manaChoices(permanent(player, "Wasteland", game), game)));
        scriptEntry(b, 2, handName, landName);
        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.BEGIN_COMBAT);
        execute();
        assertTrue(result.has("next_entry"));
        Files.write(Paths.get(System.getProperty(IO + "output"),
                        window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
