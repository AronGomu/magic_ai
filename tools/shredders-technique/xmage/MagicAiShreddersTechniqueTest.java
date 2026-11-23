package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.SpellAbility;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SpellAbilityType;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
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
import java.util.Locale;
import java.util.Set;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiShreddersTechniqueTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.shredders.";
    private static final String CARD = "Shredder's Technique";
    private static final String ATTACKER = "Ornithopter";

    private final JsonObject input;
    private final int seat;

    public MagicAiShreddersTechniqueTest(String name, JsonObject input, int seat) {
        this.input = input;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{0}, seat={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))), StandardCharsets.UTF_8))
                .getAsJsonArray().forEach(entry -> {
                    JsonObject row = entry.getAsJsonObject();
                    for (int seat : new int[]{0, 1}) rows.add(new Object[]{row.get("name").getAsString(), row, seat});
                });
        return rows;
    }

    private String field(String key) {
        return input.get(key).getAsString();
    }

    private boolean enabled(String key) {
        return input.has(key) && input.get(key).getAsBoolean();
    }

    private static Zone zone(String name) {
        return name.equals("Exile") ? Zone.EXILED : Zone.valueOf(name.toUpperCase(Locale.ROOT));
    }

    private static List<String> names(Iterable<? extends Card> cards) {
        List<String> result = new ArrayList<>();
        cards.forEach(card -> result.add(card.getName()));
        result.sort(String::compareTo);
        return result;
    }

    private static JsonObject board(Game game, TestPlayer a, TestPlayer b) {
        List<Player> players = Arrays.asList(game.getPlayer(a.getId()), game.getPlayer(b.getId()));
        JsonObject result = new JsonObject();
        result.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).collect(Collectors.toList())));
        result.add("hands", JSON.toJsonTree(players.stream().map(p -> names(p.getHand().getCards(game))).collect(Collectors.toList())));
        result.add("graveyards", JSON.toJsonTree(players.stream().map(p -> names(p.getGraveyard().getCards(game))).collect(Collectors.toList())));
        result.add("exile", JSON.toJsonTree(players.stream().map(p -> names(game.getExile().getCardsOwned(game, p.getId()))).collect(Collectors.toList())));
        result.addProperty("swamps_tapped", game.getBattlefield().getAllActivePermanents().stream()
                .filter(p -> a.getId().equals(p.getControllerId()) && p.isTapped() && p.getName().equals("Swamp")).count());
        result.addProperty("stack_size", game.getStack().size());
        return result;
    }

    @Test
    public void technique() throws Exception {
        TestPlayer a = seat == 0 ? playerA : playerB;
        TestPlayer b = seat == 0 ? playerB : playerA;
        activePlayer = a;
        boolean sneak = enabled("sneak");
        PhaseStep step = sneak ? PhaseStep.DECLARE_BLOCKERS : PhaseStep.PRECOMBAT_MAIN;
        int paid = sneak ? (enabled("tax") ? 2 : 1) : 3;
        addCard(Zone.HAND, a, CARD);
        addCard(Zone.HAND, b, "Brainstorm");
        addCard(Zone.BATTLEFIELD, a, ATTACKER);
        addCard(Zone.BATTLEFIELD, a, "Swamp", paid);
        if (!enabled("own_target")) addCard(Zone.BATTLEFIELD, b, field("target"));
        if (enabled("rest_in_peace")) addCard(Zone.BATTLEFIELD, b, "Rest in Peace");
        if (enabled("tax")) {
            addCard(Zone.BATTLEFIELD, b, "Damping Sphere");
            addCard(Zone.HAND, a, "Lotus Petal");
            castSpell(1, PhaseStep.PRECOMBAT_MAIN, a, "Lotus Petal");
            waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, a);
        }
        if (input.has("response")) {
            addCard(Zone.HAND, b, field("response"));
            addCard(Zone.BATTLEFIELD, b, field("response").equals("Counterspell") ? "Island" : "Plains", 2);
        }
        if (sneak) attack(1, a, ATTACKER, b);
        JsonObject trace = new JsonObject();
        UUID[] ids = new UUID[3];
        int[] versions = new int[3];
        runCode("record casting candidates and battlefield identity", 1, step, a, (info, player, game) -> {
            assertTrue(game.getStack().isEmpty());
            Card hand = game.getPlayer(a.getId()).getHand().getCards(game).stream()
                    .filter(card -> CARD.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
            ids[0] = hand.getId();
            versions[0] = hand.getZoneChangeCounter(game);
            Permanent target = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(p -> field("target").equals(p.getName())).findFirst().orElseThrow(AssertionError::new);
            ids[1] = target.getId();
            versions[1] = target.getZoneChangeCounter(game);
            Permanent attacker = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(p -> ATTACKER.equals(p.getName())).findFirst().orElseThrow(AssertionError::new);
            ids[2] = attacker.getId();
            versions[2] = attacker.getZoneChangeCounter(game);
            SpellAbility ability = hand.getSpellAbility().copy();
            ability.setControllerId(a.getId());
            Set<UUID> candidates = ability.getTargets().get(0).possibleTargets(a.getId(), ability, game);
            JsonObject before = new JsonObject();
            before.add("targets", JSON.toJsonTree(candidates.stream()
                    .map(id -> game.getPermanent(id).getName()).sorted().collect(Collectors.toList())));
            before.addProperty("sneak", sneak);
            before.add("board", board(game, a, b));
            trace.add("before", before);
        });
        castSpell(1, step, a, sneak ? CARD + " with Sneak" : CARD, field("target"));
        if (sneak) setChoice(a, ATTACKER);
        runCode("record the paid spell and returned object", 1, step, a, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            Spell spell = (Spell) game.getStack().peek();
            assertEquals(ids[0], spell.getSourceId());
            assertEquals(a.getId(), spell.getControllerId());
            int stackVersion = game.getState().getZoneChangeCounter(ids[0]);
            assertNotEquals(versions[0], stackVersion);
            versions[0] = stackVersion;
            assertTrue(spell.getCardType(game).contains(CardType.SORCERY));
            assertTrue(spell.getColor(game).isBlack() && spell.getColor(game).getColorCount() == 1);
            assertEquals(ids[1], spell.getSpellAbility().getTargets().get(0).getFirstTarget());
            if (sneak) {
                assertEquals(Zone.HAND, game.getState().getZone(ids[2]));
                assertNotEquals(versions[2], game.getState().getZoneChangeCounter(ids[2]));
            }
            JsonObject cast = new JsonObject();
            cast.addProperty("target", field("target"));
            cast.addProperty("mana_value", spell.getManaValue());
            cast.addProperty("sneak", spell.getSpellAbility().getSpellAbilityType() == SpellAbilityType.BASE_ALTERNATE);
            cast.add("board", board(game, a, b));
            trace.add("cast", cast);
        });
        if (input.has("response")) {
            if (field("response").equals("Counterspell")) castSpell(1, step, b, field("response"), CARD, CARD);
            else castSpell(1, step, b, field("response"), field("target"), CARD);
        }
        setStrictChooseMode(true);
        setStopAt(1, sneak ? PhaseStep.END_COMBAT : PhaseStep.BEGIN_COMBAT);
        execute();
        assertTrue(trace.has("cast"));
        assertTrue(currentGame.getStack().isEmpty());
        Zone finalZone = currentGame.getState().getZone(ids[1]);
        assertEquals(zone(field("end_zone")), finalZone);
        assertEquals(finalZone == Zone.BATTLEFIELD, versions[1] == currentGame.getState().getZoneChangeCounter(ids[1]));
        assertNotEquals(versions[0], currentGame.getState().getZoneChangeCounter(ids[0]));
        trace.add("after", board(currentGame, a, b));
        String file = field("name") + (seat == 0 ? "-One.json" : "-Two.json");
        Files.write(Paths.get(System.getProperty(IO + "output"), file), trace.toString().getBytes(StandardCharsets.UTF_8));
    }
}
