package org.mage.test.magicai;

import com.google.gson.Gson;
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
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiPyroclasmTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String PYROCLASM = "Pyroclasm";
    private static final String TWINCAST = "Twincast";
    private static final String ZULAPORT = "Zulaport Cutthroat";

    private final JsonObject window;
    private final String name;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID handId;
    private int handStamp;
    private int stackStamp;

    public MagicAiPyroclasmTest(String name, JsonObject window, boolean mirrored) {
        this.name = name;
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(
                System.getProperty("magicai.pyroclasm.input"))), StandardCharsets.UTF_8);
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

    private boolean twincast() {
        return window.has("twincast") && window.get("twincast").getAsBoolean();
    }

    private JsonObject publicState(Game game) {
        List<List<String>> battlefield = new ArrayList<>();
        List<List<String>> graveyard = new ArrayList<>();
        List<List<String>> exile = new ArrayList<>();
        List<Map<String, Integer>> markedByOwner = new ArrayList<>();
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
            Map<String, Integer> marked = new TreeMap<>();
            for (Permanent permanent : permanents) {
                if (permanent.getDamage() > 0) marked.put(permanent.getName(), permanent.getDamage());
            }
            markedByOwner.add(marked);
            life.add(player.getLife());
        }
        JsonObject state = new JsonObject();
        state.add("battlefield", JSON.toJsonTree(battlefield));
        state.add("graveyard", JSON.toJsonTree(graveyard));
        state.add("exile", JSON.toJsonTree(exile));
        state.add("marked", JSON.toJsonTree(markedByOwner));
        state.add("life", JSON.toJsonTree(life));
        return state;
    }

    private static JsonObject spellState(Spell spell) {
        JsonObject state = new JsonObject();
        state.addProperty("targets", spell.getSpellAbility().getTargets().size());
        state.addProperty("mana_value", spell.getManaValue());
        return state;
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        if (handId == null) {
            Card hand = game.getPlayer(caster.getId()).getHand().getCards(game).stream()
                    .filter(c -> c.getName().equals(PYROCLASM)).findFirst().orElseThrow(AssertionError::new);
            handId = hand.getId();
            handStamp = hand.getZoneChangeCounter(game);
            assertTrue(hand.getCardType(game).contains(CardType.SORCERY));
            assertEquals(2, hand.getManaValue());
        }
        StackObject top = game.getStack().getFirstOrNull();
        if (name.equals("simultaneous") && result.has("cast") && !result.has("after_damage")
                && top instanceof StackAbility) {
            assertEquals(2, game.getStack().size());
            for (StackObject object : game.getStack()) {
                assertTrue(object instanceof StackAbility && ((StackAbility) object).isTriggeredAbility());
                assertEquals(opponent.getId(), object.getControllerId());
                assertEquals(ZULAPORT, game.getCard(object.getSourceId()).getName());
            }
            JsonObject damage = new JsonObject();
            damage.addProperty("death_triggers", game.getStack().size());
            damage.add("public", publicState(game));
            result.add("after_damage", damage);
        }
        if (!(top instanceof Spell) || !PYROCLASM.equals(top.getName())) return;
        Spell spell = (Spell) top;
        if (!result.has("cast")) {
            assertEquals(1, game.getStack().size());
            assertEquals(handId, spell.getSourceId());
            assertEquals(caster.getId(), spell.getControllerId());
            stackStamp = game.getState().getZoneChangeCounter(handId);
            assertNotEquals(handStamp, stackStamp);
            JsonObject cast = spellState(spell);
            cast.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
            cast.add("public", publicState(game));
            result.add("cast", cast);
        } else if (twincast() && spell.isCopy()) {
            assertEquals(2, game.getStack().size());
            assertEquals(opponent.getId(), spell.getControllerId());
            assertNotEquals(handId, spell.getSourceId());
            JsonObject copy = spellState(spell);
            copy.addProperty("controller", "Opponent");
            result.add("copy", copy);
        } else if (twincast() && result.has("copy") && !result.has("after_copy")) {
            assertEquals(1, game.getStack().size());
            assertEquals(handId, spell.getSourceId());
            result.add("after_copy", publicState(game));
        }
    }

    @Test public void pyroclasm() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = caster;
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, caster, "Swamp");
        addCard(Zone.LIBRARY, opponent, "Plains");
        addCard(Zone.HAND, caster, PYROCLASM);
        addCard(Zone.HAND, opponent, "Lightning Bolt");
        addCard(Zone.BATTLEFIELD, caster, "Island");
        addCard(Zone.BATTLEFIELD, caster, "Mountain");
        window.getAsJsonArray("caster_battlefield").forEach(card -> addCard(Zone.BATTLEFIELD, caster, card.getAsString()));
        window.getAsJsonArray("opponent_battlefield").forEach(card -> addCard(Zone.BATTLEFIELD, opponent, card.getAsString()));
        if (twincast()) {
            addCard(Zone.HAND, opponent, TWINCAST);
            addCard(Zone.BATTLEFIELD, opponent, "Island", 2);
        }
        castSpell(1, MAIN, caster, PYROCLASM);
        if (twincast()) castSpell(1, MAIN, opponent, TWINCAST, PYROCLASM, PYROCLASM);
        if (name.equals("simultaneous")) setChoice(opponent, "Whenever {this}");
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        assertTrue(result.has("cast"));
        assertEquals(twincast(), result.has("copy"));
        assertEquals(twincast(), result.has("after_copy"));
        assertEquals(name.equals("simultaneous"), result.has("after_damage"));
        assertTrue(game.getStack().isEmpty());
        assertEquals(name.equals("exile") ? Zone.EXILED : Zone.GRAVEYARD, game.getState().getZone(handId));
        assertNotEquals(stackStamp, game.getState().getZoneChangeCounter(handId));
        assertEquals(2, game.getCard(handId).getManaValue());
        result.add("final", publicState(game));
        Files.write(Paths.get(System.getProperty("magicai.pyroclasm.output"),
                name + (mirrored ? "-Two.json" : "-One.json")),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
