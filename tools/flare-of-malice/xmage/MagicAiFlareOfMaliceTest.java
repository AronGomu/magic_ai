package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonElement;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.SpellAbility;
import mage.abilities.costs.AlternativeCostSourceAbility;
import mage.abilities.costs.common.SacrificeTargetCost;
import mage.cards.Card;
import mage.choices.Choice;
import mage.constants.CardType;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.permanent.token.FishToken;
import mage.game.stack.Spell;
import mage.game.stack.StackObject;
import mage.target.Target;
import mage.target.common.TargetSacrifice;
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
import java.util.Locale;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

/** Records the native cost menu and the resolution choice without changing card code. */
@RunWith(Parameterized.class)
public class MagicAiFlareOfMaliceTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.flare.";
    private static final String FLARE = "Flare of Malice";
    private static final String HOGAAK = "Hogaak, Arisen Necropolis";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final JsonObject window;
    private final String name;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID handId;
    private int handStamp;
    private int stackStamp;
    private UUID costPayer;
    private int costStamp;
    private UUID sacrificed;
    private int sacrificeStamp;
    private boolean sacrificedToken;
    private boolean choseAlternative;
    private Zone casterDestination;

    public MagicAiFlareOfMaliceTest(String name, JsonObject window, boolean mirrored) {
        this.name = name;
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))),
                StandardCharsets.UTF_8);
        JsonParser.parseString(input)
                .getAsJsonArray().forEach(entry -> {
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
            String key = choice.getKeyChoices().entrySet().stream()
                    .filter(entry -> entry.getValue().toLowerCase(Locale.ROOT)
                            .contains("sacrifice a nontoken black creature"))
                    .map(entry -> entry.getKey()).findFirst().orElseThrow(AssertionError::new);
            choseAlternative = window.get("payment").getAsString().equals("sacrifice");
            if (!choseAlternative) {
                key = choice.getKeyChoices().entrySet().stream()
                        .filter(entry -> entry.getValue().startsWith("Cast with no alternative cost:"))
                        .map(entry -> entry.getKey()).findFirst().orElseThrow(AssertionError::new);
            }
            choice.setChoiceByKey(key);
            return true;
        }

        @Override public boolean choose(Outcome outcome, Target target, Ability source, Game game) {
            if (!(target instanceof TargetSacrifice) || !handId.equals(source.getSourceId())) {
                return super.choose(outcome, target, source, game);
            }
            assertEquals(Outcome.Sacrifice, outcome);
            assertEquals(caster.getId(), source.getControllerId());
            assertTrue(target.isNotTarget());
            assertEquals(1, target.getMinNumberOfTargets());
            List<Permanent> choices = target.possibleTargets(getId(), source, game).stream()
                    .map(game::getPermanent).collect(Collectors.toList());
            assertTrue(choices.stream().allMatch(card -> card.getControllerId().equals(getId())));
            List<String> options = choices.stream().map(Card::getName).sorted().collect(Collectors.toList());
            if (caster.getId().equals(getId())) {
                assertTrue(choseAlternative && result.get("cast").isJsonNull());
                assertEquals(window.get("cost_candidates"), JSON.toJsonTree(options));
                assertEquals(1, choices.size());
                Permanent payment = choices.get(0);
                costPayer = payment.getId();
                costStamp = payment.getZoneChangeCounter(game);
                target.addTarget(costPayer, source, game);
            } else {
                assertEquals(opponent.getId(), getId());
                assertTrue(result.get("decision").isJsonNull());
                assertEquals(window.get("candidates"), JSON.toJsonTree(options));
                Permanent selected = choices.stream()
                        .filter(card -> card.getName().equals(window.get("sacrifice").getAsString()))
                        .findFirst().orElseThrow(AssertionError::new);
                sacrificed = selected.getId();
                sacrificeStamp = selected.getZoneChangeCounter(game);
                sacrificedToken = selected.isToken();
                JsonObject decision = new JsonObject();
                decision.addProperty("chooser", "opponent");
                decision.add("candidates", JSON.toJsonTree(options));
                decision.addProperty("selected", selected.getName());
                decision.addProperty("mana_value", selected.getManaValue());
                result.add("decision", decision);
                target.addTarget(sacrificed, source, game);
            }
            return true;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private JsonObject board(Game game) {
        List<List<String>> battlefield = new ArrayList<>();
        List<List<String>> graveyard = new ArrayList<>();
        List<List<String>> exile = new ArrayList<>();
        for (TestPlayer seat : Arrays.asList(caster, opponent)) {
            battlefield.add(game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getOwnerId().equals(seat.getId()))
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            graveyard.add(game.getPlayer(seat.getId()).getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            exile.add(game.getExile().getCardsOwned(game, seat.getId()).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
        }
        JsonObject state = new JsonObject();
        state.add("battlefield", JSON.toJsonTree(battlefield));
        state.add("graveyard", JSON.toJsonTree(graveyard));
        state.add("exile", JSON.toJsonTree(exile));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private void captureInitial(Game game) {
        for (JsonElement card : window.getAsJsonArray("opponent_battlefield")) {
            if (card.getAsString().equals("Fish Token")) {
                assertTrue(new FishToken().putOntoBattlefield(1, game, null, opponent.getId()));
                game.applyEffects();
            }
        }
        Card hand = game.getPlayer(caster.getId()).getHand().getCards(game).stream()
                .filter(card -> FLARE.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
        handId = hand.getId();
        handStamp = hand.getZoneChangeCounter(game);
        assertTrue(hand.getCardType(game).contains(CardType.INSTANT) && hand.getColor(game).isBlack());
        SpellAbility alternate = hand.getSpellAbility().copy();
        alternate.setControllerId(caster.getId());
        assertTrue(alternate.getTargets().isEmpty());
        AlternativeCostSourceAbility source = hand.getAbilities(game).stream().filter(AlternativeCostSourceAbility.class::isInstance)
                .map(AlternativeCostSourceAbility.class::cast).findFirst().orElseThrow(AssertionError::new);
        boolean available = source.isAvailable(alternate, game) && source.canActivateAlternativeCostsNow(alternate, game);
        source.activateAlternativeCosts(alternate, game);
        SacrificeTargetCost cost = alternate.getCosts().stream().filter(SacrificeTargetCost.class::isInstance)
                .map(SacrificeTargetCost.class::cast).findFirst().orElseThrow(AssertionError::new);
        List<String> options = cost.getTargets().get(0).possibleTargets(caster.getId(), alternate, game).stream()
                .map(game::getPermanent).map(Card::getName).sorted().collect(Collectors.toList());
        assertEquals(available, !options.isEmpty());
        assertEquals(window.get("cost_candidates"), JSON.toJsonTree(options));
        if (window.get("payment").getAsString().equals("blocked")) {
            assertFalse(game.getPlayer(caster.getId()).getPlayable(game, false).stream()
                    .anyMatch(ability -> handId.equals(ability.getSourceId())));
        }
        casterDestination = game.getBattlefield().getAllActivePermanents().stream()
                .anyMatch(card -> card.getControllerId().equals(opponent.getId()) && card.getName().equals("Dauthi Voidwalker"))
                ? Zone.EXILED : Zone.GRAVEYARD;
        JsonObject initial = new JsonObject();
        initial.addProperty("mana_value", hand.getManaValue());
        initial.add("cost_candidates", JSON.toJsonTree(options));
        initial.add("public", board(game));
        result.add("initial", initial);
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        if (!result.has("initial")) captureInitial(game);
        if (!result.get("cast").isJsonNull()) return;
        StackObject top = game.getStack().getFirstOrNull();
        if (!(top instanceof Spell) || !FLARE.equals(top.getName())) return;
        Spell spell = (Spell) top;
        assertEquals(handId, spell.getSourceId());
        assertEquals(caster.getId(), spell.getControllerId());
        assertEquals(1, game.getStack().size());
        assertTrue(result.get("decision").isJsonNull());
        stackStamp = game.getState().getZoneChangeCounter(handId);
        assertNotEquals(handStamp, stackStamp);
        int mana = spell.getStackAbility().getManaCostsToPay().getPayment().count();
        assertEquals(choseAlternative ? 0 : 4, mana);
        if (choseAlternative) {
            assertNotNull(costPayer);
            assertNull(game.getPermanent(costPayer));
            assertEquals(casterDestination, game.getState().getZone(costPayer));
            assertNotEquals(costStamp, game.getState().getZoneChangeCounter(costPayer));
        }
        JsonObject cast = new JsonObject();
        cast.addProperty("mana_value", spell.getManaValue());
        cast.addProperty("mana_paid", mana);
        cast.addProperty("payment", choseAlternative ? "sacrifice" : "mana");
        cast.addProperty("targets", spell.getSpellAbility().getTargets().size());
        cast.add("public", board(game));
        result.add("cast", cast);
    }

    @Test public void flareOfMalice() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = window.has("off_turn") && window.get("off_turn").getAsBoolean() ? opponent : caster;
        result.add("cast", JsonNull.INSTANCE);
        result.add("decision", JsonNull.INSTANCE);
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, caster, "Swamp");
        addCard(Zone.LIBRARY, opponent, "Island");
        addCard(Zone.HAND, caster, FLARE);
        addCard(Zone.HAND, opponent, "Ponder");
        window.getAsJsonArray("caster_battlefield").forEach(card -> addCard(Zone.BATTLEFIELD, caster, card.getAsString()));
        window.getAsJsonArray("opponent_battlefield").forEach(card -> {
            if (!card.getAsString().equals("Fish Token")) addCard(Zone.BATTLEFIELD, opponent, card.getAsString());
        });
        String response = window.has("response") ? window.get("response").getAsString() : "";
        boolean blocked = window.get("payment").getAsString().equals("blocked");
        if (!blocked) {
            castSpell(1, MAIN, caster, FLARE, !response.isEmpty());
        }
        if (response.equals("Counterspell")) {
            addCard(Zone.HAND, opponent, response);
            castSpell(1, MAIN, opponent, response, FLARE, FLARE);
        } else if (response.equals("Karakas")) {
            activateAbility(1, MAIN, opponent, "{T}: Return target legendary creature", HOGAAK, FLARE);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        assertTrue(result.has("initial"));
        assertTrue(game.getStack().isEmpty());
        assertEquals(blocked, result.get("cast").isJsonNull());
        if (blocked) {
            assertHandCount(caster, FLARE, 1);
        } else {
            assertEquals(casterDestination, game.getState().getZone(handId));
            assertNotEquals(stackStamp, game.getState().getZoneChangeCounter(handId));
        }
        if (response.equals("Karakas")) assertHandCount(opponent, HOGAAK, 1);
        assertEquals(window.has("sacrifice"), sacrificed != null);
        if (sacrificed != null) {
            assertNull(game.getPermanent(sacrificed));
            if (!sacrificedToken) {
                assertEquals(Zone.GRAVEYARD, game.getState().getZone(sacrificed));
                assertNotEquals(sacrificeStamp, game.getState().getZoneChangeCounter(sacrificed));
            }
        }
        result.add("final", board(game));
        Files.write(Paths.get(System.getProperty(IO + "output"),
                name + (mirrored ? "-Two.json" : "-One.json")), JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
