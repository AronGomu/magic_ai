package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.SpellAbility;
import mage.abilities.costs.common.PayVariableLifeCost;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackObject;
import mage.players.Player;
import mage.util.CardUtil;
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
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

/** Observes the pinned main-phase priority loop with strict scripted choices. */
@RunWith(Parameterized.class)
public class MagicAiToxicDelugeTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.deluge.";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String DELUGE = "Toxic Deluge";
    private static final String BAUBLE = "Mishra's Bauble";
    private static final String LATE = "Ornithopter";

    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID handId;
    private int handStamp;
    private int stackStamp;

    public MagicAiToxicDelugeTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(
                System.getProperty(IO + "input"))), StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(input).getAsJsonArray().forEach(entry -> {
            JsonObject row = entry.getAsJsonObject();
            for (boolean mirrored : new boolean[]{false, true}) {
                rows.add(new Object[]{row.get("name").getAsString(), row, mirrored});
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

    private String scenario() { return window.get("name").getAsString(); }

    private boolean temporal() { return "temporal".equals(scenario()); }

    private boolean blocked() { return "short-mana".equals(scenario()) || "off-turn".equals(scenario()); }

    private JsonObject board(Game game) {
        List<List<String>> creatures = new ArrayList<>();
        List<List<String>> graveyards = new ArrayList<>();
        List<Integer> life = new ArrayList<>();
        for (TestPlayer seat : Arrays.asList(caster, opponent)) {
            Player player = game.getPlayer(seat.getId());
            creatures.add(game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getControllerId().equals(player.getId())
                            && card.getCardType(game).contains(CardType.CREATURE))
                    .map(card -> (card.isToken() ? "Soldier token" : card.getName())
                            + ":" + card.getPower().getValue() + "/" + card.getToughness().getValue()
                            + "/" + card.getDamage())
                    .sorted().collect(Collectors.toList()));
            graveyards.add(player.getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            life.add(player.getLife());
        }
        JsonObject state = new JsonObject();
        state.add("creatures", JSON.toJsonTree(creatures));
        state.add("graveyards", JSON.toJsonTree(graveyards));
        state.add("life", JSON.toJsonTree(life));
        state.addProperty("bauble", game.getBattlefield().getAllActivePermanents().stream()
                .filter(card -> BAUBLE.equals(card.getName()) && opponent.getId().equals(card.getControllerId()))
                .count());
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private void initial(Game game) {
        Player player = game.getPlayer(caster.getId());
        Card hand = player.getHand().getCards(game).stream().filter(card -> DELUGE.equals(card.getName()))
                .findFirst().orElseThrow(AssertionError::new);
        handId = hand.getId();
        handStamp = hand.getZoneChangeCounter(game);
        SpellAbility printed = hand.getSpellAbility().copy();
        printed.setControllerId(caster.getId());
        PayVariableLifeCost lifeCost = printed.getCosts().stream()
                .filter(PayVariableLifeCost.class::isInstance).map(PayVariableLifeCost.class::cast)
                .findFirst().orElseThrow(AssertionError::new);
        JsonObject initial = new JsonObject();
        initial.addProperty("mana_value", hand.getManaValue());
        initial.addProperty("sorcery", hand.getCardType(game).contains(CardType.SORCERY));
        initial.addProperty("black", hand.getColor(game).isBlack());
        if (game.canPlaySorcery(caster.getId())) {
            initial.addProperty("x_maximum", lifeCost.getMaxValue(printed, game));
        } else {
            initial.add("x_maximum", JsonNull.INSTANCE);
        }
        boolean payable = player.getPlayable(game, false).stream()
                .anyMatch(ability -> handId.equals(ability.getSourceId()));
        assertEquals(!blocked(), payable);
        initial.addProperty("mana_payable", payable);
        initial.add("state", board(game));
        result.add("initial", initial);
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        if (!result.has("initial")) initial(game);
        StackObject top = game.getStack().getFirstOrNull();
        if (top instanceof Spell && DELUGE.equals(((Spell) top).getName())) {
            Spell spell = (Spell) top;
            if (!result.has("cast")) {
                assertEquals(caster.getId(), spell.getControllerId());
                assertEquals(handId, spell.getSourceId());
                stackStamp = game.getState().getZoneChangeCounter(handId);
                assertNotEquals(handStamp, stackStamp);
                JsonObject announced = new JsonObject();
                announced.addProperty("mana_value", spell.getManaValue());
                announced.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
                announced.addProperty("x", CardUtil.getSourceCostsTagX(game, spell.getSpellAbility(), -1));
                announced.addProperty("targets", spell.getSpellAbility().getTargets().size());
                announced.add("state", board(game));
                result.add("cast", announced);
            } else if (temporal() && !result.has("before_resolution")
                    && game.getBattlefield().getAllActivePermanents().stream().filter(Permanent::isToken).count() == 2) {
                result.add("before_resolution", board(game));
            }
        } else if (top == null && game.getState().getZone(handId) == Zone.GRAVEYARD) {
            if (!result.has("resolved")) {
                result.add("resolved", board(game));
            } else if (temporal() && !result.has("later") && game.getBattlefield().getAllActivePermanents()
                    .stream().anyMatch(permanent -> LATE.equals(permanent.getName()))) {
                result.add("later", board(game));
            }
        }
    }

    @Test public void toxicDeluge() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = "off-turn".equals(scenario()) ? opponent : caster;
        skipInitShuffling();
        setLife(caster, window.get("life").getAsInt());
        for (TestPlayer seat : Arrays.asList(caster, opponent)) {
            removeAllCardsFromLibrary(seat);
            addCard(Zone.LIBRARY, seat, "Forest", 2);
            addCard(Zone.BATTLEFIELD, seat, "Grizzly Bears");
            addCard(Zone.BATTLEFIELD, seat, "Craw Wurm");
        }
        addCard(Zone.BATTLEFIELD, caster, "Swamp", window.get("swamps").getAsInt());
        addCard(Zone.BATTLEFIELD, opponent, BAUBLE);
        addCard(Zone.HAND, opponent, "Ponder");
        addCard(Zone.HAND, caster, DELUGE);
        boolean countered = "countered".equals(scenario());
        if (!blocked()) {
            castSpell(1, MAIN, caster, DELUGE, temporal() || countered);
            setChoice(caster, "X=" + window.get("x").getAsInt());
        }
        if (temporal()) {
            addCard(Zone.BATTLEFIELD, opponent, "Darksteel Gargoyle");
            addCard(Zone.BATTLEFIELD, opponent, "Plains", 2);
            addCard(Zone.HAND, opponent, "Raise the Alarm");
            addCard(Zone.HAND, caster, LATE);
            castSpell(1, MAIN, opponent, "Raise the Alarm", TestPlayer.NO_TARGET, DELUGE);
            castSpell(1, MAIN, caster, LATE);
            setStopAt(2, PhaseStep.UPKEEP);
        } else {
            if (countered) {
                addCard(Zone.BATTLEFIELD, opponent, "Island", 2);
                addCard(Zone.HAND, opponent, "Counterspell");
                castSpell(1, MAIN, opponent, "Counterspell", DELUGE, DELUGE);
            }
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
        }
        setStrictChooseMode(true);
        execute();

        Game game = currentGame;
        assertTrue(result.has("initial"));
        assertEquals(!blocked(), result.has("cast"));
        assertTrue(game.getStack().isEmpty());
        assertEquals(blocked() ? Zone.HAND : Zone.GRAVEYARD, game.getState().getZone(handId));
        if (blocked()) {
            result.add("resolved", board(game));
        } else {
            assertNotEquals(stackStamp, game.getState().getZoneChangeCounter(handId));
            assertTrue(result.has("resolved"));
        }
        if (temporal()) {
            assertTrue(result.has("before_resolution"));
            assertTrue(result.has("later"));
            result.add("cleanup", board(game));
        }
        String name = scenario() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty(IO + "output"), name),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
