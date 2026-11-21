package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Mode;
import mage.abilities.Modes;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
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
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiFireMagicTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String FIRE_MAGIC = "Fire Magic";
    private static final String TWINCAST = "Twincast";

    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID handId;
    private int handStamp;
    private int stackStamp;

    public MagicAiFireMagicTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(
                System.getProperty("magicai.fire-magic.input"))), StandardCharsets.UTF_8);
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
        for (Player seat : Arrays.asList(caster, opponent)) {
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
        JsonObject result = new JsonObject();
        result.add("battlefield", JSON.toJsonTree(battlefield));
        result.add("graveyard", JSON.toJsonTree(graveyard));
        result.add("exile", JSON.toJsonTree(exile));
        result.add("marked", JSON.toJsonTree(markedByOwner));
        result.add("life", JSON.toJsonTree(life));
        return result;
    }

    private static JsonObject spellState(Spell spell) {
        Modes modes = spell.getSpellAbility().getModes();
        assertEquals(1, modes.getSelectedModes().size());
        Mode mode = modes.get(modes.getSelectedModes().get(0));
        JsonObject result = new JsonObject();
        result.addProperty("mode", mode.getFlavorWord());
        result.addProperty("targets", mode.getTargets().stream()
                .mapToInt(target -> target.getTargets().size()).sum());
        result.addProperty("mana_value", spell.getManaValue());
        return result;
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        if (handId == null) {
            Card hand = game.getPlayer(caster.getId()).getHand().getCards(game).stream()
                    .filter(c -> c.getName().equals(FIRE_MAGIC)).findFirst().orElseThrow(AssertionError::new);
            handId = hand.getId();
            handStamp = hand.getZoneChangeCounter(game);
            assertEquals(1, hand.getManaValue());
        }
        if (!(game.getStack().getFirstOrNull() instanceof Spell)) return;
        Spell top = (Spell) game.getStack().getFirstOrNull();
        if (!FIRE_MAGIC.equals(top.getName())) return;
        if (!result.has("cast")) {
            assertEquals(1, game.getStack().size());
            assertEquals(handId, top.getSourceId());
            assertEquals(caster.getId(), top.getControllerId());
            stackStamp = game.getState().getZoneChangeCounter(handId);
            assertNotEquals(handStamp, stackStamp);
            JsonObject cast = spellState(top);
            cast.addProperty("mana_paid", top.getStackAbility().getManaCostsToPay().getPayment().count());
            cast.add("public", publicState(game));
            result.add("cast", cast);
        } else if (twincast() && top.isCopy()) {
            assertEquals(2, game.getStack().size());
            assertEquals(opponent.getId(), top.getControllerId());
            assertNotEquals(handId, top.getSourceId());
            JsonObject copy = spellState(top);
            copy.addProperty("controller", "Opponent");
            result.add("copy", copy);
        } else if (twincast() && result.has("copy") && !result.has("after_copy")) {
            assertEquals(1, game.getStack().size());
            assertEquals(handId, top.getSourceId());
            result.add("after_copy", publicState(game));
        }
    }

    @Test public void fireMagic() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = caster;
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, caster, "Swamp");
        addCard(Zone.LIBRARY, opponent, "Plains");
        addCard(Zone.HAND, caster, FIRE_MAGIC);
        addCard(Zone.HAND, opponent, "Lightning Bolt");
        addCard(Zone.BATTLEFIELD, caster, "Mountain", window.get("mountains").getAsInt());
        addCard(Zone.BATTLEFIELD, opponent, "Forest");
        window.getAsJsonArray("caster_battlefield").forEach(card -> addCard(Zone.BATTLEFIELD, caster, card.getAsString()));
        window.getAsJsonArray("opponent_battlefield").forEach(card -> addCard(Zone.BATTLEFIELD, opponent, card.getAsString()));
        if (twincast()) {
            addCard(Zone.HAND, opponent, TWINCAST);
            addCard(Zone.BATTLEFIELD, opponent, "Island", 2);
        }
        setModeChoice(caster, Integer.toString(1 + window.get("mode").getAsInt()));
        castSpell(1, MAIN, caster, FIRE_MAGIC);
        if (twincast()) castSpell(1, MAIN, opponent, TWINCAST, FIRE_MAGIC, FIRE_MAGIC);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        assertTrue(result.has("cast"));
        assertEquals(twincast(), result.has("copy"));
        assertEquals(twincast(), result.has("after_copy"));
        assertTrue(game.getStack().isEmpty());
        Zone destination = game.getState().getZone(handId);
        assertTrue(destination == Zone.GRAVEYARD || destination == Zone.EXILED);
        assertNotEquals(stackStamp, game.getState().getZoneChangeCounter(handId));
        assertEquals(1, game.getCard(handId).getManaValue());
        result.add("final", publicState(game));
        String name = window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty("magicai.fire-magic.output"), name),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
