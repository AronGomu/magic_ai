package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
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

@RunWith(Parameterized.class)
public class MagicAiReverentSilenceTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.silence.";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String CARD = "Reverent Silence";
    private static final String BEANSTALK = "Up the Beanstalk";
    private static final String LIFE_OPTION = "Cast with alternative cost: You may have each other player gain 6 life";

    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID handId;
    private int handStamp;
    private int stackStamp;
    private boolean choseLife;

    public MagicAiReverentSilenceTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))),
                StandardCharsets.UTF_8);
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
            assertTrue(choice.getKeyChoices().values().stream().anyMatch(option -> option.startsWith(LIFE_OPTION)));
            assertTrue(super.choose(outcome, choice, game));
            choseLife = choice.getKeyChoices().get(choice.getChoiceKey()).startsWith(LIFE_OPTION);
            return true;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private boolean flag(String key) {
        return window.has(key) && window.get(key).getAsBoolean();
    }

    private String payment() {
        return window.get("payment").getAsString();
    }

    private JsonObject board(Game game) {
        List<List<String>> battlefield = new ArrayList<>();
        List<List<String>> graveyards = new ArrayList<>();
        List<List<String>> exile = new ArrayList<>();
        List<Integer> life = new ArrayList<>();
        for (TestPlayer seat : Arrays.asList(caster, opponent)) {
            Player player = game.getPlayer(seat.getId());
            battlefield.add(game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getControllerId().equals(player.getId()))
                    .map(Permanent::getName).sorted().collect(Collectors.toList()));
            graveyards.add(player.getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            exile.add(game.getExile().getCardsOwned(game, player.getId()).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            life.add(player.getLife());
        }
        JsonObject state = new JsonObject();
        state.add("battlefield", JSON.toJsonTree(battlefield));
        state.add("graveyards", JSON.toJsonTree(graveyards));
        state.add("exile", JSON.toJsonTree(exile));
        state.add("life", JSON.toJsonTree(life));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private void initial(Game game) {
        Player player = game.getPlayer(caster.getId());
        Card hand = player.getHand().getCards(game).stream().filter(c -> CARD.equals(c.getName()))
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
        assertEquals(!payment().equals("blocked"), player.getPlayable(game, false).stream()
                .anyMatch(ability -> handId.equals(ability.getSourceId())));
        JsonObject initial = new JsonObject();
        initial.addProperty("mana_value", hand.getManaValue());
        initial.addProperty("sorcery", hand.getCardType(game).contains(CardType.SORCERY));
        initial.addProperty("green", hand.getColor(game).isGreen());
        initial.addProperty("alternative", available);
        initial.add("state", board(game));
        result.add("initial", initial);
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        if (!result.has("initial")) {
            if (flag("tapped") && game.getBattlefield().getAllActivePermanents().stream()
                    .noneMatch(p -> "Bayou".equals(p.getName()) && p.isTapped())) return;
            initial(game);
        }
        StackObject top = game.getStack().getFirstOrNull();
        if (!result.has("cast") && top instanceof Spell && CARD.equals(((Spell) top).getName())) {
            Spell spell = (Spell) top;
            assertEquals(caster.getId(), spell.getControllerId());
            assertEquals(handId, spell.getSourceId());
            stackStamp = game.getState().getZoneChangeCounter(handId);
            assertNotEquals(handStamp, stackStamp);
            JsonObject cast = new JsonObject();
            cast.addProperty("mana_value", spell.getManaValue());
            cast.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
            cast.addProperty("alternative", choseLife);
            cast.addProperty("targets", spell.getSpellAbility().getTargets().size());
            cast.add("state", board(game));
            result.add("cast", cast);
        }
        if (!result.has("resolved") && top == null && game.getState().getZone(handId) == Zone.GRAVEYARD) {
            assertNotEquals(stackStamp, game.getState().getZoneChangeCounter(handId));
            result.add("resolved", board(game));
        }
    }

    @Test public void reverentSilence() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = flag("off_turn") ? opponent : caster;
        skipInitShuffling();
        for (TestPlayer player : Arrays.asList(caster, opponent)) {
            removeAllCardsFromLibrary(player);
            addCard(Zone.LIBRARY, player, "Forest", 2);
        }
        addCard(Zone.HAND, caster, CARD);
        addCard(Zone.HAND, opponent, "Ponder");
        addCard(Zone.BATTLEFIELD, caster, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, opponent, "Mishra's Bauble");
        window.getAsJsonArray("caster_lands").forEach(land ->
                addCard(Zone.BATTLEFIELD, caster, land.getAsString()));
        JsonArray opponentLands = window.has("opponent_lands")
                ? window.getAsJsonArray("opponent_lands") : new JsonArray();
        opponentLands.forEach(land -> addCard(Zone.BATTLEFIELD, opponent, land.getAsString()));
        if (!flag("empty")) {
            addCard(Zone.BATTLEFIELD, caster, BEANSTALK);
            addCard(Zone.BATTLEFIELD, opponent, window.has("opponent_enchantment")
                    ? window.get("opponent_enchantment").getAsString() : BEANSTALK);
        }
        if (flag("tapped")) activateManaAbility(1, MAIN, caster, "{T}: Add {B}");
        if (!payment().equals("blocked")) {
            castSpell(1, MAIN, caster, CARD, flag("countered"));
            if (window.get("alternative").getAsBoolean()) {
                setChoice(caster, payment().equals("alternative") ? LIFE_OPTION : "Cast with no alternative cost:");
            }
        }
        if (flag("countered")) {
            addCard(Zone.HAND, opponent, "Counterspell");
            castSpell(1, MAIN, opponent, "Counterspell", CARD, CARD);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertTrue(result.has("initial"));
        if (payment().equals("blocked")) {
            assertHandCount(caster, CARD, 1);
            result.add("resolved", board(currentGame));
        } else {
            assertTrue(result.has("cast"));
            assertTrue(result.has("resolved"));
            assertGraveyardCount(caster, CARD, 1);
        }
        Files.write(Paths.get(System.getProperty(IO + "output"),
                window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json")),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
