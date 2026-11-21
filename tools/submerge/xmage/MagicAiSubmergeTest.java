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
public class MagicAiSubmergeTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String SUBMERGE = "Submerge";
    private static final String BEARS = "Grizzly Bears";
    private static final String WURM = "Craw Wurm";
    private static final String INVOKE = "Invoke the Winds";
    private static final String BOLT = "Lightning Bolt";
    private static final String FREE_COST = "Cast without paying its mana cost";

    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID handId;
    private UUID targetId;
    private int targetStamp;
    private int handStamp;
    private int stackStamp;
    private boolean choseAlternative;
    private boolean costMenu;

    public MagicAiSubmergeTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(
                System.getProperty("magicai.submerge.input"))), StandardCharsets.UTF_8);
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

        @Override public boolean choose(Outcome outcome, Choice choice, Game game) {
            if (!"You may choose an alternative cost".equals(choice.getMessage())) {
                return super.choose(outcome, choice, game);
            }
            assertEquals(caster.getId(), getId());
            assertFalse(costMenu);
            assertTrue(choice.getKeyChoices().values().stream().anyMatch(option -> option.startsWith(FREE_COST)));
            assertTrue(super.choose(outcome, choice, game));
            choseAlternative = choice.getKeyChoices().get(choice.getChoiceKey()).startsWith(FREE_COST);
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

    private JsonObject board(Game game) {
        List<List<String>> creatures = new ArrayList<>();
        List<List<String>> graveyards = new ArrayList<>();
        List<Integer> librarySizes = new ArrayList<>();
        List<Integer> life = new ArrayList<>();
        for (TestPlayer seat : Arrays.asList(caster, opponent)) {
            Player player = game.getPlayer(seat.getId());
            creatures.add(game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getControllerId().equals(player.getId())
                            && card.getCardType(game).contains(CardType.CREATURE))
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            graveyards.add(player.getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            librarySizes.add(player.getLibrary().size());
            life.add(player.getLife());
        }
        JsonObject state = new JsonObject();
        state.add("creatures", JSON.toJsonTree(creatures));
        state.add("graveyard", JSON.toJsonTree(graveyards));
        state.add("library_sizes", JSON.toJsonTree(librarySizes));
        state.add("life", JSON.toJsonTree(life));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        if (!result.has("initial")) {
            String targetName = window.get("target").getAsString();
            Permanent target = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(p -> targetName.equals(p.getName())).findFirst().orElseThrow(AssertionError::new);
            if (flag("gain_control") && !target.getControllerId().equals(caster.getId())) return;
            Player player = game.getPlayer(caster.getId());
            Card hand = player.getHand().getCards(game).stream().filter(c -> SUBMERGE.equals(c.getName()))
                    .findFirst().orElseThrow(AssertionError::new);
            handId = hand.getId();
            handStamp = hand.getZoneChangeCounter(game);
            targetId = target.getId();
            targetStamp = target.getZoneChangeCounter(game);
            SpellAbility printed = hand.getSpellAbility().copy();
            printed.setControllerId(caster.getId());
            AlternativeCostSourceAbility alternate = hand.getAbilities(game).stream()
                    .filter(AlternativeCostSourceAbility.class::isInstance).map(AlternativeCostSourceAbility.class::cast)
                    .findFirst().orElseThrow(AssertionError::new);
            boolean available = alternate.isAvailable(printed, game)
                    && alternate.canActivateAlternativeCostsNow(printed, game);
            assertEquals(window.get("alternative").getAsBoolean(), available);
            if (blocked()) assertFalse(player.getPlayable(game, false).stream()
                    .anyMatch(ability -> handId.equals(ability.getSourceId())));
            JsonObject initial = new JsonObject();
            initial.addProperty("mana_value", hand.getManaValue());
            initial.addProperty("alternative", available);
            initial.add("targets", JSON.toJsonTree(printed.getTargets().get(0)
                    .possibleTargets(caster.getId(), printed, game).stream()
                    .map(id -> game.getPermanent(id).getName()).sorted().collect(Collectors.toList())));
            result.add("initial", initial);
        }
        if (!(game.getStack().getFirstOrNull() instanceof Spell)) return;
        Spell top = (Spell) game.getStack().getFirstOrNull();
        if (!SUBMERGE.equals(top.getName())) return;
        if (!result.has("cast")) {
            assertEquals(caster.getId(), top.getControllerId());
            assertEquals(handId, top.getSourceId());
            stackStamp = game.getState().getZoneChangeCounter(handId);
            assertNotEquals(handStamp, stackStamp);
            UUID actualTarget = top.getSpellAbility().getTargets().get(0).getFirstTarget();
            assertEquals(targetId, actualTarget);
            Permanent permanent = game.getPermanent(actualTarget);
            JsonObject cast = new JsonObject();
            cast.addProperty("target", permanent.getName());
            cast.addProperty("target_controller", permanent.getControllerId().equals(caster.getId()) ? "caster" : "opponent");
            cast.addProperty("mana_value", top.getManaValue());
            cast.addProperty("mana_paid", top.getStackAbility().getManaCostsToPay().getPayment().count());
            cast.addProperty("alternative", choseAlternative);
            cast.addProperty("stack_size", game.getStack().size());
            result.add("cast", cast);
        } else if (flag("bolt_response") && !result.has("after_response")
                && game.getState().getZone(targetId) == Zone.GRAVEYARD) {
            result.add("after_response", board(game, caster, opponent));
        }
    }

    @Test public void submerge() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = flag("off_turn") ? opponent : caster;
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, caster, "Swamp");
        addCard(Zone.LIBRARY, opponent, "Plains");
        addCard(Zone.HAND, caster, SUBMERGE);
        addCard(Zone.HAND, opponent, BOLT);
        window.getAsJsonArray("caster_lands").forEach(land -> addCard(Zone.BATTLEFIELD, caster, land.getAsString()));
        window.getAsJsonArray("opponent_lands").forEach(land -> addCard(Zone.BATTLEFIELD, opponent, land.getAsString()));
        addCard(Zone.BATTLEFIELD, caster, WURM);
        addCard(Zone.BATTLEFIELD, opponent, BEARS);
        if (flag("gain_control")) {
            addCard(Zone.HAND, caster, INVOKE);
            castSpell(1, MAIN, caster, INVOKE, BEARS, true);
        }
        if (!blocked()) {
            castSpell(1, MAIN, caster, SUBMERGE, window.get("target").getAsString());
            if (window.get("alternative").getAsBoolean()) {
                setChoice(caster, "alternative".equals(window.get("payment").getAsString())
                        ? FREE_COST : "Cast with no alternative cost:");
            }
        }
        if (flag("bolt_response")) castSpell(1, MAIN, opponent, BOLT, BEARS, SUBMERGE);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        assertTrue(result.has("initial"));
        assertEquals(!blocked(), result.has("cast"));
        assertEquals(!blocked() && window.get("alternative").getAsBoolean(), costMenu);
        assertEquals(flag("bolt_response"), result.has("after_response"));
        assertTrue(game.getStack().isEmpty());
        assertEquals(blocked() ? Zone.HAND : Zone.GRAVEYARD, game.getState().getZone(handId));
        if (!blocked()) {
            assertNotEquals(stackStamp, game.getState().getZoneChangeCounter(handId));
            assertNotEquals(targetStamp, game.getState().getZoneChangeCounter(targetId));
            if (!flag("bolt_response")) {
                assertEquals(Zone.LIBRARY, game.getState().getZone(targetId));
                Card target = game.getCard(targetId);
                assertEquals(targetId, game.getPlayer(target.getOwnerId()).getLibrary().getFromTop(game).getId());
            }
        }
        result.add("final", board(game));
        result.add("library_top", JSON.toJsonTree(Arrays.asList(caster, opponent).stream().map(p ->
                game.getPlayer(p.getId()).getLibrary().getFromTop(game).getName()).collect(Collectors.toList())));
        String name = window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty("magicai.submerge.output"), name),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
