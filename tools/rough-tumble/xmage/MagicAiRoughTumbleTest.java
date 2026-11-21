package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.ObjectColor;
import mage.abilities.keyword.FlyingAbility;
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
import java.util.Collections;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiRoughTumbleTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String CARD = "Rough // Tumble";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final String name;
    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID handId;
    private int handStamp;
    private int stackStamp;
    private boolean responseStacked;

    public MagicAiRoughTumbleTest(String name, JsonObject window, boolean mirrored) {
        this.name = name;
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(
                System.getProperty("magicai.rough-tumble.input"))), StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(input).getAsJsonArray().forEach(entry -> {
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
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private JsonObject publicState(Game game) {
        List<List<String>> battlefield = new ArrayList<>();
        List<List<String>> graveyard = new ArrayList<>();
        List<List<String>> exile = new ArrayList<>();
        List<Map<String, Integer>> marked = new ArrayList<>();
        List<Integer> life = new ArrayList<>();
        for (TestPlayer seat : Arrays.asList(caster, opponent)) {
            Player player = game.getPlayer(seat.getId());
            List<Permanent> permanents = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getOwnerId().equals(player.getId())).collect(Collectors.toList());
            battlefield.add(permanents.stream().map(Card::getName).sorted().collect(Collectors.toList()));
            graveyard.add(player.getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            exile.add(game.getExile().getAllCards(game).stream()
                    .filter(card -> card.getOwnerId().equals(player.getId()))
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            Map<String, Integer> damage = new TreeMap<>();
            for (Permanent permanent : permanents) {
                if (permanent.getDamage() > 0) damage.put(permanent.getName(), permanent.getDamage());
            }
            marked.add(damage);
            life.add(player.getLife());
        }
        JsonObject state = new JsonObject();
        state.add("battlefield", JSON.toJsonTree(battlefield));
        state.add("graveyard", JSON.toJsonTree(graveyard));
        state.add("exile", JSON.toJsonTree(exile));
        state.add("marked", JSON.toJsonTree(marked));
        state.add("life", JSON.toJsonTree(life));
        return state;
    }

    private JsonObject identity(Card card, Game game) {
        assertEquals(Collections.singleton(CardType.SORCERY), new HashSet<>(card.getCardType(game)));
        ObjectColor color = card.getColor(game);
        assertTrue(color.isRed());
        assertFalse(color.isBlue() || color.isWhite() || color.isBlack() || color.isGreen());
        JsonObject state = new JsonObject();
        state.addProperty("name", card.getName());
        state.addProperty("mana_value", card.getManaValue());
        return state;
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        List<Card> casterHand = game.getPlayer(caster.getId()).getHand().getCards(game).stream()
                .collect(Collectors.toList());
        if (handId == null) {
            Card hand = casterHand.stream().filter(c -> c.getName().equals(CARD)).findFirst().orElseThrow(AssertionError::new);
            handId = hand.getId();
            handStamp = hand.getZoneChangeCounter(game);
            JsonObject before = identity(hand, game);
            before.addProperty("count", casterHand.size());
            result.add("hand", before);
        }
        StackObject top = game.getStack().getFirstOrNull();
        if (name.equals("rough-simultaneous") && result.has("cast") && !result.has("after_damage")
                && top instanceof StackAbility) {
            JsonObject damage = new JsonObject();
            damage.addProperty("death_triggers", game.getStack().size());
            for (StackObject entry : game.getStack()) {
                assertTrue(entry instanceof StackAbility && ((StackAbility) entry).isTriggeredAbility());
                assertEquals(opponent.getId(), entry.getControllerId());
                assertEquals("Zulaport Cutthroat", game.getCard(entry.getSourceId()).getName());
            }
            damage.add("public", publicState(game));
            result.add("after_damage", damage);
        }
        JsonObject reply = window.getAsJsonObject("response");
        if (!(top instanceof Spell)) return;
        Spell spell = (Spell) top;
        if (reply != null && spell.getName().equals(reply.get("card").getAsString())) {
            responseStacked = true;
            return;
        }
        if (!spell.getName().equals(window.get("half").getAsString())) return;
        if (!result.has("cast")) {
            assertEquals(1, game.getStack().size());
            assertEquals(handId, spell.getMainCard().getId());
            assertEquals(caster.getId(), spell.getControllerId());
            assertTrue(casterHand.isEmpty());
            stackStamp = game.getState().getZoneChangeCounter(handId);
            assertNotEquals(handStamp, stackStamp);
            JsonObject cast = identity(spell.getCard(), game);
            // Use the actual stack spell and its locked cost rather than the
            // combined parent card or a test guess about which half cast.
            cast.addProperty("name", spell.getName());
            cast.addProperty("mana_value", spell.getManaValue());
            cast.addProperty("targets", spell.getSpellAbility().getTargets().size());
            cast.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
            result.add("cast", cast);
        } else if (responseStacked && !result.has("after_response_flying")) {
            assertEquals(1, game.getStack().size());
            String targetName = reply.get("target").getAsString();
            Permanent target = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getName().equals(targetName)).findFirst().orElseThrow(AssertionError::new);
            result.addProperty("after_response_flying", target.hasAbility(FlyingAbility.getInstance(), game));
        }
    }

    @Test public void splitSweep() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = caster;
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, caster, "Swamp");
        addCard(Zone.LIBRARY, opponent, "Plains");
        addCard(Zone.HAND, caster, CARD);
        addCard(Zone.HAND, opponent, "Lightning Bolt");
        addCard(Zone.BATTLEFIELD, caster, "Mountain");
        String half = window.get("half").getAsString();
        addCard(Zone.BATTLEFIELD, caster, "Island", half.equals("Rough") ? 1 : 5);
        window.getAsJsonArray("caster_battlefield").forEach(card -> addCard(Zone.BATTLEFIELD, caster, card.getAsString()));
        window.getAsJsonArray("opponent_battlefield").forEach(card -> addCard(Zone.BATTLEFIELD, opponent, card.getAsString()));
        castSpell(1, MAIN, caster, half);
        JsonObject reply = window.getAsJsonObject("response");
        if (reply != null) {
            String response = reply.get("card").getAsString();
            addCard(Zone.HAND, opponent, response);
            addCard(Zone.BATTLEFIELD, opponent, "Island", reply.get("mana").getAsInt());
            castSpell(1, MAIN, opponent, response, reply.get("target").getAsString(), half);
        }
        if (name.equals("rough-simultaneous")) setChoice(opponent, "Whenever {this}");
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        assertTrue(result.has("cast"));
        assertEquals(reply != null, responseStacked);
        assertEquals(reply != null && !name.equals("tumble-countered"), result.has("after_response_flying"));
        assertEquals(name.equals("rough-simultaneous"), result.has("after_damage"));
        assertTrue(game.getStack().isEmpty());
        assertEquals(name.equals("tumble-exiled") ? Zone.EXILED : Zone.GRAVEYARD, game.getState().getZone(handId));
        assertNotEquals(stackStamp, game.getState().getZoneChangeCounter(handId));
        result.add("departed", identity(game.getCard(handId), game));
        result.add("final", publicState(game));
        Files.write(Paths.get(System.getProperty("magicai.rough-tumble.output"),
                name + (mirrored ? "-Two.json" : "-One.json")), JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
