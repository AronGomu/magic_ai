package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.Mode;
import mage.abilities.Modes;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.counters.CounterType;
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
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiBrotherhoodsEndTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String END = "Brotherhood's End";
    private static final String TWINCAST = "Twincast";

    private final JsonObject window;
    private final String name;
    private final boolean mirrored;
    private final int mode;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID handId;
    private int handStamp;
    private int stackStamp;
    private int modeChoices;

    public MagicAiBrotherhoodsEndTest(String name, JsonObject window, boolean mirrored) {
        this.name = name;
        this.window = window;
        this.mirrored = mirrored;
        this.mode = window.get("mode").getAsInt();
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(
                System.getProperty("magicai.brotherhoods-end.input"))), StandardCharsets.UTF_8);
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

        @Override public Mode chooseMode(Modes modes, Ability source, Game game) {
            assertEquals(handId, source.getSourceId());
            assertEquals(caster.getId(), source.getControllerId());
            List<Mode> options = modes.getAvailableModes(source, game);
            List<Integer> available = new ArrayList<>();
            for (int i = 0; i < modes.size(); i++) {
                Mode option = modes.get(modes.getModeId(i + 1));
                if (options.contains(option) && option.getTargets().canChoose(caster.getId(), source, game)) {
                    available.add(i);
                }
            }
            result.getAsJsonObject("initial").add("modes", JSON.toJsonTree(available));
            Mode selected = modes.get(modes.getModeId(mode + 1));
            assertTrue(available.contains(mode));
            modeChoices++;
            return selected;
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
        List<Map<String, Integer>> damage = new ArrayList<>();
        List<Map<String, Integer>> loyalty = new ArrayList<>();
        List<Map<String, Integer>> manaValues = new ArrayList<>();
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
            Map<String, Integer> loyaltyCounters = new TreeMap<>();
            Map<String, Integer> values = new TreeMap<>();
            for (Permanent card : permanents) {
                if (card.getDamage() > 0) marked.put(card.getName(), card.getDamage());
                if (card.getCardType(game).contains(CardType.PLANESWALKER)) {
                    loyaltyCounters.put(card.getName(), card.getCounters(game).getCount(CounterType.LOYALTY));
                }
                values.put(card.getName(), card.getManaValue());
            }
            damage.add(marked);
            loyalty.add(loyaltyCounters);
            manaValues.add(values);
            life.add(player.getLife());
        }
        JsonObject state = new JsonObject();
        state.add("battlefield", JSON.toJsonTree(battlefield));
        state.add("graveyard", JSON.toJsonTree(graveyard));
        state.add("exile", JSON.toJsonTree(exile));
        state.add("damage", JSON.toJsonTree(damage));
        state.add("loyalty", JSON.toJsonTree(loyalty));
        state.add("mana_values", JSON.toJsonTree(manaValues));
        state.add("life", JSON.toJsonTree(life));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private JsonObject spellState(Spell spell) {
        Modes modes = spell.getSpellAbility().getModes();
        assertEquals(1, modes.getSelectedModes().size());
        int selected = modes.getModeId(1).equals(modes.getSelectedModes().get(0)) ? 0 : 1;
        assertEquals(modes.getModeId(mode + 1), modes.getSelectedModes().get(0));
        assertTrue(modes.getMode().getTargets().isEmpty());
        JsonObject state = new JsonObject();
        state.addProperty("mode", selected);
        state.addProperty("mana_value", spell.getManaValue());
        state.add("targets", JSON.toJsonTree(Collections.emptyList()));
        return state;
    }

    private void captureInitial(Game game) {
        Card hand = game.getPlayer(caster.getId()).getHand().getCards(game).stream()
                .filter(card -> END.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
        handId = hand.getId();
        handStamp = hand.getZoneChangeCounter(game);
        assertTrue(hand.getCardType(game).contains(CardType.SORCERY));
        Ability printed = hand.getSpellAbility().copy();
        printed.setControllerId(caster.getId());
        Modes modes = printed.getModes();
        assertEquals(1, modes.getMinModes());
        assertEquals(2, modes.size());
        List<List<Integer>> counts = new ArrayList<>();
        for (int i = 0; i < modes.size(); i++) {
            Mode option = modes.get(modes.getModeId(i + 1));
            assertTrue(option.getTargets().isEmpty());
            counts.add(Arrays.asList(0, 0));
        }
        JsonObject initial = new JsonObject();
        initial.addProperty("mana_value", hand.getManaValue());
        initial.add("target_counts", JSON.toJsonTree(counts));
        result.add("initial", initial);
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        if (!result.has("initial")) captureInitial(game);
        StackObject top = game.getStack().getFirstOrNull();
        if (name.equals("damage-simultaneous") && result.has("cast") && !result.has("after_damage")
                && top instanceof StackAbility) {
            assertEquals(2, game.getStack().size());
            for (StackObject object : game.getStack()) {
                assertTrue(object instanceof StackAbility && ((StackAbility) object).isTriggeredAbility());
                assertEquals(opponent.getId(), object.getControllerId());
                assertEquals("Zulaport Cutthroat", game.getCard(object.getSourceId()).getName());
            }
            result.add("after_damage", publicState(game));
        }
        if (!(top instanceof Spell) || !END.equals(top.getName())) return;
        Spell spell = (Spell) top;
        if (!result.has("cast")) {
            assertEquals(1, game.getStack().size());
            assertEquals(handId, spell.getSourceId());
            assertEquals(caster.getId(), spell.getControllerId());
            stackStamp = game.getState().getZoneChangeCounter(handId);
            assertNotEquals(handStamp, stackStamp);
            long tapped = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getControllerId().equals(caster.getId())
                            && (card.getName().equals("Mountain") || card.getName().equals("Island"))
                            && card.isTapped()).count();
            assertEquals(3, tapped);
            JsonObject cast = spellState(spell);
            cast.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
            cast.add("public", publicState(game));
            result.add("cast", cast);
        } else if (twincast() && spell.isCopy()) {
            assertEquals(2, game.getStack().size());
            assertEquals(opponent.getId(), spell.getControllerId());
            assertNotEquals(handId, spell.getSourceId());
            result.add("copy", spellState(spell));
        } else if (twincast() && result.has("copy") && !result.has("after_copy")) {
            assertEquals(1, game.getStack().size());
            assertEquals(handId, spell.getSourceId());
            result.add("after_copy", publicState(game));
        }
    }

    @Test public void brotherhoodsEnd() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = caster;
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, caster, "Swamp");
        addCard(Zone.LIBRARY, opponent, "Plains");
        addCard(Zone.HAND, caster, END);
        addCard(Zone.HAND, opponent, "Lightning Bolt");
        addCard(Zone.BATTLEFIELD, caster, "Mountain", 2);
        addCard(Zone.BATTLEFIELD, caster, "Island");
        window.getAsJsonArray("caster_battlefield").forEach(card -> addCard(Zone.BATTLEFIELD, caster, card.getAsString()));
        window.getAsJsonArray("opponent_battlefield").forEach(card -> addCard(Zone.BATTLEFIELD, opponent, card.getAsString()));
        if (twincast()) {
            addCard(Zone.HAND, opponent, TWINCAST);
            addCard(Zone.BATTLEFIELD, opponent, "Island", 2);
        }
        castSpell(1, MAIN, caster, END);
        if (twincast()) castSpell(1, MAIN, opponent, TWINCAST, END, END);
        if (name.equals("damage-simultaneous")) setChoice(opponent, "Whenever {this}");
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        assertEquals(1, modeChoices);
        assertTrue(result.has("cast"));
        assertEquals(twincast(), result.has("copy"));
        assertEquals(twincast(), result.has("after_copy"));
        assertEquals(name.equals("damage-simultaneous"), result.has("after_damage"));
        assertTrue(game.getStack().isEmpty());
        assertEquals(name.equals("artifacts-exile") ? Zone.EXILED : Zone.GRAVEYARD, game.getState().getZone(handId));
        assertNotEquals(stackStamp, game.getState().getZoneChangeCounter(handId));
        result.add("final", publicState(game));
        Files.write(Paths.get(System.getProperty("magicai.brotherhoods-end.output"),
                name + (mirrored ? "-Two.json" : "-One.json")), JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
