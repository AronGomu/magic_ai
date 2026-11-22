package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.SpellAbility;
import mage.abilities.costs.AlternativeCostSourceAbility;
import mage.cards.Card;
import mage.choices.Choice;
import mage.constants.CardType;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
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
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

/** Authored windows observed while the pinned main-phase priority loop runs. */
@RunWith(Parameterized.class)
public class MagicAiMassacreTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.massacre.";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String MASSACRE = "Massacre";
    private static final String BEARS = "Grizzly Bears";
    private static final String WURM = "Craw Wurm";
    private static final String BAUBLE = "Mishra's Bauble";
    private static final String ALARM = "Raise the Alarm";
    private static final String FREE_COST = "Cast without paying its mana cost";

    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID handId;
    private int handStamp;
    private int stackStamp;
    private boolean costMenu;
    private boolean choseWaiver;

    public MagicAiMassacreTest(String name, JsonObject window, boolean mirrored) {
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

        @Override public boolean choose(Outcome outcome, Choice choice, Game game) {
            if (!"You may choose an alternative cost".equals(choice.getMessage())) {
                return super.choose(outcome, choice, game);
            }
            assertEquals(caster.getId(), getId());
            assertFalse(costMenu);
            assertTrue(choice.getKeyChoices().values().stream().anyMatch(option -> option.startsWith(FREE_COST)));
            assertTrue(super.choose(outcome, choice, game));
            choseWaiver = choice.getKeyChoices().get(choice.getChoiceKey()).startsWith(FREE_COST);
            costMenu = true;
            return true;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private boolean flag(String key) {
        return window.has(key) && window.get(key).getAsBoolean();
    }

    private boolean blocked() {
        return "blocked".equals(window.get("payment").getAsString());
    }

    private long controlled(Game game, TestPlayer player, String name) {
        return game.getBattlefield().getAllActivePermanents().stream()
                .filter(card -> card.getControllerId().equals(player.getId()) && name.equals(card.getName()))
                .count();
    }

    private JsonObject board(Game game) {
        List<List<String>> creatures = new ArrayList<>();
        List<List<String>> graveyards = new ArrayList<>();
        List<Integer> life = new ArrayList<>();
        for (TestPlayer seat : Arrays.asList(caster, opponent)) {
            Player player = game.getPlayer(seat.getId());
            creatures.add(game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getControllerId().equals(player.getId())
                            && card.getCardType(game).contains(CardType.CREATURE))
                    .map(c -> (c.isToken() ? "Soldier token" : c.getName())
                            + ":" + c.getPower().getValue() + "/" + c.getToughness().getValue() + "/" + c.getDamage())
                    .sorted().collect(Collectors.toList()));
            graveyards.add(player.getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            life.add(player.getLife());
        }
        JsonObject state = new JsonObject();
        state.add("creatures", JSON.toJsonTree(creatures));
        state.add("graveyards", JSON.toJsonTree(graveyards));
        state.add("life", JSON.toJsonTree(life));
        state.addProperty("bauble", controlled(game, opponent, BAUBLE));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private void initial(Game game) {
        Player player = game.getPlayer(caster.getId());
        Card hand = player.getHand().getCards(game).stream().filter(c -> MASSACRE.equals(c.getName()))
                .findFirst().orElseThrow(AssertionError::new);
        handId = hand.getId();
        handStamp = hand.getZoneChangeCounter(game);
        SpellAbility printed = hand.getSpellAbility().copy();
        printed.setControllerId(caster.getId());
        AlternativeCostSourceAbility alternate = hand.getAbilities(game).stream()
                .filter(AlternativeCostSourceAbility.class::isInstance).map(AlternativeCostSourceAbility.class::cast)
                .findFirst().orElseThrow(AssertionError::new);
        boolean available = game.canPlaySorcery(caster.getId()) && alternate.isAvailable(printed, game)
                && alternate.canActivateAlternativeCostsNow(printed, game);
        assertEquals(window.get("alternative").getAsBoolean(), available);
        assertEquals(!blocked(), player.getPlayable(game, false).stream()
                .anyMatch(ability -> handId.equals(ability.getSourceId())));
        JsonObject initial = new JsonObject();
        initial.addProperty("mana_value", hand.getManaValue());
        initial.addProperty("sorcery", hand.getCardType(game).contains(CardType.SORCERY));
        initial.addProperty("black", hand.getColor(game).isBlack());
        initial.addProperty("alternative", available);
        initial.add("state", board(game));
        result.add("initial", initial);
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        if (!result.has("initial")) {
            // The active player's first untap step precedes the casting window.
            if (flag("tapped") && game.getBattlefield().getAllActivePermanents().stream()
                    .filter(p -> "Underground Sea".equals(p.getName()) || "Tundra".equals(p.getName()))
                    .filter(Permanent::isTapped).count() != 2) return;
            initial(game);
        }
        StackObject top = game.getStack().getFirstOrNull();
        if (top instanceof Spell && MASSACRE.equals(((Spell) top).getName())) {
            Spell spell = (Spell) top;
            if (!result.has("cast")) {
                assertEquals(caster.getId(), spell.getControllerId());
                assertEquals(handId, spell.getSourceId());
                stackStamp = game.getState().getZoneChangeCounter(handId);
                assertNotEquals(handStamp, stackStamp);
                JsonObject cast = new JsonObject();
                cast.addProperty("mana_value", spell.getManaValue());
                cast.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
                cast.addProperty("alternative", choseWaiver);
                cast.addProperty("targets", spell.getSpellAbility().getTargets().size());
                result.add("cast", cast);
            } else if (flag("temporal") && !result.has("before_resolution")
                    && game.getBattlefield().getAllActivePermanents().stream().filter(Permanent::isToken).count() == 2) {
                result.add("before_resolution", board(game));
            }
            return;
        }
        if (top != null || game.getState().getZone(handId) != Zone.GRAVEYARD) return;
        if (!result.has("resolved")) {
            result.add("resolved", board(game));
        } else if (flag("temporal") && controlled(game, caster, BEARS) == 1 && !result.has("later")) {
            result.add("later", board(game));
        }
    }

    @Test public void massacre() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = flag("off_turn") ? opponent : caster;
        skipInitShuffling();
        for (TestPlayer player : Arrays.asList(caster, opponent)) {
            removeAllCardsFromLibrary(player);
            addCard(Zone.LIBRARY, player, "Forest", 2);
            addCard(Zone.BATTLEFIELD, player, BEARS);
            addCard(Zone.BATTLEFIELD, player, WURM);
        }
        addCard(Zone.BATTLEFIELD, opponent, BAUBLE);
        addCard(Zone.HAND, opponent, "Ponder");
        addCard(Zone.HAND, caster, MASSACRE);
        window.getAsJsonArray("caster_lands").forEach(land ->
                addCard(Zone.BATTLEFIELD, caster, land.getAsString()));
        window.getAsJsonArray("opponent_lands").forEach(land ->
                addCard(Zone.BATTLEFIELD, opponent, land.getAsString(), 1, flag("tapped")));
        if (flag("blood_moon")) addCard(Zone.BATTLEFIELD, opponent, "Blood Moon");
        if (flag("tapped")) activateManaAbility(1, MAIN, caster, "{T}: Add {U}");
        if (!blocked()) {
            castSpell(1, MAIN, caster, MASSACRE, flag("temporal"));
            if (window.get("alternative").getAsBoolean()) {
                setChoice(caster, "waived".equals(window.get("payment").getAsString())
                        ? FREE_COST : "Cast with no alternative cost:");
            }
        }
        if (flag("temporal")) {
            addCard(Zone.HAND, opponent, ALARM);
            addCard(Zone.HAND, caster, BEARS);
            castSpell(1, MAIN, opponent, ALARM, TestPlayer.NO_TARGET, MASSACRE);
            castSpell(1, MAIN, caster, BEARS);
            setStopAt(2, PhaseStep.UPKEEP);
        } else {
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
        }
        setStrictChooseMode(true);
        execute();

        Game game = currentGame;
        assertTrue(result.has("initial"));
        assertEquals(!blocked(), result.has("cast"));
        assertEquals(!blocked() && window.get("alternative").getAsBoolean(), costMenu);
        assertTrue(game.getStack().isEmpty());
        assertEquals(blocked() ? Zone.HAND : Zone.GRAVEYARD, game.getState().getZone(handId));
        if (blocked()) {
            result.add("resolved", board(game));
        } else {
            assertNotEquals(stackStamp, game.getState().getZoneChangeCounter(handId));
            assertTrue(result.has("resolved"));
        }
        if (flag("temporal")) {
            assertTrue(result.has("before_resolution"));
            assertTrue(result.has("later"));
            result.add("cleanup", board(game));
        }
        String name = window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty(IO + "output"), name),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
