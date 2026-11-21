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

import java.nio.file.Files;
import java.nio.charset.StandardCharsets;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiPreordainTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String CARD = "Preordain";
    private final JsonObject input;
    private final boolean mirrored;
    private final JsonObject cast = new JsonObject();
    private final JsonObject scry = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID spellCardId;
    private Card firstOrderChoice;
    private boolean ordered;
    private JsonObject beforeLoss;

    public MagicAiPreordainTest(String name, JsonObject input, boolean mirrored) {
        this.input = input;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        byte[] fixture = Files.readAllBytes(Paths.get(System.getProperty("magicai.preordain.input")));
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

    private List<Card> select(String field, List<Card> cards) {
        List<Card> selected = new ArrayList<>();
        input.getAsJsonArray(field).forEach(index -> selected.add(cards.get(index.getAsInt())));
        return selected;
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
            assertTrue("scry must precede the draw", getHand().isEmpty());
            assertFalse(scry.has("looked"));
            List<Card> looked = new ArrayList<>(getLibrary().getTopCards(game, 2));
            assertEquals(looked.size(), cards.size());
            assertEquals(looked.size(), target.getMaxNumberOfTargets());
            assertTrue(looked.stream().allMatch(card -> cards.contains(card.getId())));
            List<Card> top = select("top", looked);
            List<Card> bottom = select("bottom", looked);
            for (Card card : bottom) target.add(card.getId(), game);
            // XMage chooses nearest draw first on the bottom and last on the top.
            if (top.size() == 2) firstOrderChoice = top.get(1);
            if (bottom.size() == 2) firstOrderChoice = bottom.get(0);
            scry.add("looked", JSON.toJsonTree(names(looked)));
            scry.add("top", JSON.toJsonTree(names(top)));
            scry.add("bottom", JSON.toJsonTree(names(bottom)));
            return true;
        }

        @Override public boolean choose(Outcome outcome, Cards cards, TargetCard target, Ability source, Game game) {
            if (source == null || spellCardId == null || !spellCardId.equals(source.getSourceId())) {
                return super.choose(outcome, cards, target, source, game);
            }
            assertEquals(caster.getId(), getId());
            assertNotNull(firstOrderChoice);
            assertTrue(cards.contains(firstOrderChoice.getId()));
            assertFalse(ordered);
            target.add(firstOrderChoice.getId(), game);
            ordered = true;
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

    @Test public void preordain() throws Exception {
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
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, caster, CARD);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(cast.has("mana_paid"));
        assertEquals(library.size() > 0, scry.has("looked"));
        assertEquals(firstOrderChoice != null, ordered);
        List<Player> seats = Arrays.asList(caster, opponent).stream().map(p -> currentGame.getPlayer(p.getId())).collect(Collectors.toList());
        JsonObject finalState = new JsonObject();
        finalState.add("hands", JSON.toJsonTree(seats.stream().map(p -> names(p.getHand().getCards(currentGame))).collect(Collectors.toList())));
        finalState.add("libraries", JSON.toJsonTree(seats.stream().map(p -> names(p.getLibrary().getCards(currentGame))).collect(Collectors.toList())));
        finalState.add("graveyards", JSON.toJsonTree(seats.stream().map(p -> names(p.getGraveyard().getCards(currentGame))).collect(Collectors.toList())));
        finalState.addProperty("stack_size", currentGame.getStack().size());
        finalState.addProperty("opponent_won", currentGame.getState().isGameOver() && !seats.get(1).hasLost() && seats.get(0).hasLost());
        JsonObject result = new JsonObject();
        result.add("cast", cast);
        result.add("scry", scry.has("looked") ? scry : JsonNull.INSTANCE);
        result.add("final", finalState);
        assertEquals(library.size() == 0, beforeLoss != null);
        if (beforeLoss != null) {
            beforeLoss.addProperty("caster_left", seats.get(0).hasLeft());
            result.add("terminal_cleanup", beforeLoss);
        }
        String filename = input.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty("magicai.preordain.output"), filename),
                result.toString().getBytes(StandardCharsets.UTF_8));
    }
}
