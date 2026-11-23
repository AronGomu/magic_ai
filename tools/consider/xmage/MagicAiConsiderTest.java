package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.stack.Spell;
import mage.players.Player;
import mage.target.TargetCard;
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
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiConsiderTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String CARD = "Consider";
    private final JsonObject input;
    private final boolean mirrored;
    private final JsonObject cast = new JsonObject();
    private final JsonObject surveil = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID spellCardId;
    private JsonObject beforeLoss;

    public MagicAiConsiderTest(String name, JsonObject input, boolean mirrored) {
        this.input = input;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        byte[] fixture = Files.readAllBytes(Paths.get(System.getProperty("magicai.consider.input")));
        JsonParser.parseString(new String(fixture, StandardCharsets.UTF_8)).getAsJsonArray().forEach(entry -> {
            JsonObject input = entry.getAsJsonObject();
            for (boolean mirrored : new boolean[] {false, true}) {
                rows.add(new Object[] {input.get("name").getAsString(), input, mirrored});
            }
        });
        return rows;
    }

    private static List<String> names(Iterable<Card> cards) {
        List<String> result = new ArrayList<>();
        for (Card card : cards) result.add(card.getName());
        return result;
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

        @Override public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target, Ability source, Game game) {
            if (source == null || spellCardId == null || !spellCardId.equals(source.getSourceId())) {
                return super.chooseTarget(outcome, cards, target, source, game);
            }
            assertEquals(caster.getId(), getId());
            assertTrue("surveil must precede the draw", getHand().isEmpty());
            assertFalse(surveil.has("looked"));
            assertEquals(1, cards.size());
            assertEquals(0, target.getMinNumberOfTargets());
            assertEquals(1, target.getMaxNumberOfTargets());
            Card top = getLibrary().getTopCards(game, 1).iterator().next();
            assertTrue(cards.contains(top.getId()));
            boolean bury = input.get("to_graveyard").getAsBoolean();
            if (bury) target.add(top.getId(), game);
            List<String> looked = Collections.singletonList(top.getName());
            surveil.add("looked", JSON.toJsonTree(looked));
            surveil.add("top", JSON.toJsonTree(bury ? Collections.emptyList() : looked));
            surveil.add("graveyard", JSON.toJsonTree(bury ? looked : Collections.emptyList()));
            return true;
        }

        @Override public boolean lost(Game game) {
            assertEquals(caster.getId(), getId());
            assertTrue(getLibrary().isEmptyDraw());
            assertTrue(getGraveyard().contains(spellCardId));
            assertTrue(game.getStack().isEmpty());
            assertNull(beforeLoss);
            beforeLoss = new JsonObject();
            beforeLoss.addProperty("empty_draw", getLibrary().isEmptyDraw());
            beforeLoss.add("graveyard_before_loss", JSON.toJsonTree(names(getGraveyard().getCards(game))));
            beforeLoss.addProperty("stack_size_before_loss", game.getStack().size());
            return super.lost(game);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private void capture(Game game) {
        if (cast.has("mana_paid") || !(game.getStack().getFirstOrNull() instanceof Spell)) return;
        Spell spell = (Spell) game.getStack().getFirstOrNull();
        if (!CARD.equals(spell.getName())) return;
        assertEquals(caster.getId(), spell.getControllerId());
        spellCardId = spell.getSourceId();
        cast.addProperty("mana_value", game.getCard(spellCardId).getManaValue());
        cast.addProperty("targets", spell.getSpellAbility().getTargets().size());
        cast.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
    }

    @Test public void consider() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = caster;
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        JsonArray library = input.getAsJsonArray("library");
        for (int i = library.size() - 1; i >= 0; i--) addCard(Zone.LIBRARY, caster, library.get(i).getAsString());
        for (String card : Arrays.asList("Plains", "Swamp")) addCard(Zone.LIBRARY, opponent, card);
        addCard(Zone.HAND, caster, CARD);
        addCard(Zone.HAND, opponent, "Lightning Bolt");
        addCard(Zone.BATTLEFIELD, caster, "Island");
        if (input.has("replacement")) addCard(Zone.BATTLEFIELD, opponent, input.get("replacement").getAsString());
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, caster, CARD);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(cast.has("mana_paid"));
        assertEquals(library.size() > 0, surveil.has("looked"));
        List<Player> seats = Arrays.asList(caster, opponent).stream()
                .map(p -> currentGame.getPlayer(p.getId())).collect(Collectors.toList());
        JsonObject after = new JsonObject();
        after.add("hands", JSON.toJsonTree(seats.stream().map(p -> names(p.getHand().getCards(currentGame))
                .stream().sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        after.add("libraries", JSON.toJsonTree(seats.stream()
                .map(p -> names(p.getLibrary().getCards(currentGame))).collect(Collectors.toList())));
        after.add("graveyards", JSON.toJsonTree(seats.stream()
                .map(p -> names(p.getGraveyard().getCards(currentGame))).collect(Collectors.toList())));
        JsonObject exile = new JsonObject();
        for (Card card : currentGame.getExile().getCardsOwned(currentGame, caster.getId())) {
            exile.addProperty(card.getName(), card.getCounters(currentGame).getCount(CounterType.VOID));
        }
        after.add("caster_exile", exile);
        after.addProperty("stack_size", currentGame.getStack().size());
        after.addProperty("opponent_won", currentGame.getState().isGameOver() && !seats.get(1).hasLost() && seats.get(0).hasLost());
        JsonObject result = new JsonObject();
        result.add("cast", cast);
        result.add("surveil", surveil.has("looked") ? surveil : JsonNull.INSTANCE);
        result.add("final", after);
        assertEquals(input.get("drawn").isJsonNull(), beforeLoss != null);
        if (beforeLoss != null) {
            beforeLoss.addProperty("caster_left", seats.get(0).hasLeft());
            result.add("terminal_cleanup", beforeLoss);
        }
        String filename = input.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty("magicai.consider.output"), filename),
                result.toString().getBytes(StandardCharsets.UTF_8));
    }
}
