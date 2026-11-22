package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonElement;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.Mana;
import mage.abilities.SpellAbility;
import mage.abilities.condition.common.KickedCondition;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.players.Player;
import mage.target.Target;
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

/** Scripts the native optional-cost and target choices on the printed card. */
@RunWith(Parameterized.class)
public class MagicAiBloodchiefsThirstTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.thirst.";
    private static final String CARD = "Bloodchief's Thirst";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final JsonObject window;
    private final int seat;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID handId;
    private UUID targetId;
    private int handStamp;
    private int stackStamp;
    private int targetStamp;
    private boolean sawResponse;

    public MagicAiBloodchiefsThirstTest(String name, JsonObject window, int seat) {
        this.window = window;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{0}, seat={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))), StandardCharsets.UTF_8);
        JsonParser.parseString(input)
                .getAsJsonArray().forEach(item -> {
                    JsonObject row = item.getAsJsonObject();
                    for (int seat = 0; seat < 2; seat++) rows.add(new Object[]{row.get("name").getAsString(), row, seat});
                });
        return rows;
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }
        @Override public boolean priority(Game game) {
            observeResponse(game);
            boolean acted = super.priority(game);
            observeResponse(game);
            return acted;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private String field(String name) {
        return window.get(name).getAsString();
    }

    private JsonObject publicState(Game game) {
        List<Player> seats = Arrays.asList(game.getPlayer(caster.getId()), game.getPlayer(opponent.getId()));
        JsonObject state = new JsonObject();
        state.add("battlefield", JSON.toJsonTree(seats.stream()
                .map(player -> game.getBattlefield().getAllActivePermanents().stream()
                        .filter(card -> card.getOwnerId().equals(player.getId()))
                        .map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        state.add("graveyard", JSON.toJsonTree(seats.stream()
                .map(player -> player.getGraveyard().getCards(game).stream()
                        .map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        state.add("exile", JSON.toJsonTree(seats.stream()
                .map(player -> game.getExile().getCardsOwned(game, player.getId()).stream()
                        .map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private void observeResponse(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN
                || !window.has("response") || !result.has("cast") || result.has("after_response")) return;
        if (!(game.getStack().getFirstOrNull() instanceof Spell)) return;
        Spell spell = (Spell) game.getStack().getFirstOrNull();
        if (game.getStack().size() == 2 && field("response").equals(spell.getName())) {
            assertEquals(opponent.getId(), spell.getControllerId());
            assertEquals(targetId, spell.getSpellAbility().getTargets().get(0).getFirstTarget());
            sawResponse = true;
        }
        if (sawResponse && game.getStack().size() == 1 && handId.equals(spell.getSourceId())) {
            assertNull(game.getPermanent(targetId));
            assertNotEquals(targetStamp, game.getState().getZoneChangeCounter(targetId));
            result.add("after_response", publicState(game));
        }
    }

    @Test
    public void bloodchiefsThirst() throws Exception {
        caster = seat == 0 ? playerA : playerB;
        opponent = seat == 0 ? playerB : playerA;
        activePlayer = caster;
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, caster, "Plains", 2);
        addCard(Zone.LIBRARY, opponent, "Forest", 2);
        addCard(Zone.HAND, caster, CARD);
        addCard(Zone.HAND, opponent, "Ponder");
        addCard(Zone.BATTLEFIELD, caster, "Swamp", 2);
        addCard(Zone.BATTLEFIELD, caster, "Island");
        addCard(Zone.BATTLEFIELD, caster, "Forest");
        window.getAsJsonArray("caster").forEach(card -> addCard(Zone.BATTLEFIELD, caster, card.getAsString()));
        window.getAsJsonArray("opponent").forEach(card -> addCard(Zone.BATTLEFIELD, opponent, card.getAsString()));
        if (window.has("response")) {
            addCard(Zone.HAND, opponent, field("response"));
            addCard(Zone.BATTLEFIELD, opponent, "Mountain");
        }

        runCode("observe starting public state", 1, MAIN, caster, (info, player, game) -> {
            Card hand = player.getHand().getCards(game).stream()
                    .filter(card -> CARD.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
            handId = hand.getId();
            handStamp = hand.getZoneChangeCounter(game);
            Permanent permanent = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getOwnerId().equals(opponent.getId()) && field("target").equals(card.getName()))
                    .findFirst().orElseThrow(AssertionError::new);
            targetId = permanent.getId();
            targetStamp = permanent.getZoneChangeCounter(game);
            JsonObject initial = new JsonObject();
            initial.add("public", publicState(game));
            initial.addProperty("mana_value", hand.getManaValue());
            result.add("initial", initial);
        });
        boolean kicked = window.get("kicked").getAsBoolean();
        castSpell(1, MAIN, caster, CARD);
        setChoice(caster, kicked);
        addTarget(caster, field("target"));
        runCode("observe the announced cost and target", 1, MAIN, caster, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            Spell spell = (Spell) game.getStack().peek();
            assertEquals(caster.getId(), spell.getControllerId());
            assertEquals(handId, spell.getSourceId());
            stackStamp = game.getState().getZoneChangeCounter(handId);
            assertNotEquals(handStamp, stackStamp);
            assertTrue(spell.getCardType(game).contains(CardType.SORCERY));
            assertTrue(spell.getColor(game).isBlack() && spell.getColor(game).getColorCount() == 1);
            SpellAbility ability = spell.getSpellAbility();
            boolean paidKicker = KickedCondition.ONCE.apply(game, ability);
            assertEquals(kicked, paidKicker);
            assertEquals(1, ability.getTargets().size());
            Target target = ability.getTargets().get(0);
            assertEquals(targetId, target.getFirstTarget());
            target = target.copy();
            target.clearChosen();
            JsonElement candidates = JSON.toJsonTree(target.possibleTargets(caster.getId(), ability, game).stream()
                    .map(id -> game.getPermanent(id).getName()).sorted().collect(Collectors.toList()));
            assertEquals(window.get(kicked ? "kicked_targets" : "unkicked_targets"), candidates);
            Mana payment = spell.getStackAbility().getManaCostsToPay().getPayment();
            JsonObject cast = new JsonObject();
            cast.add("candidates", candidates);
            cast.addProperty("kicked", paidKicker);
            cast.addProperty("target", game.getPermanent(targetId).getName());
            cast.addProperty("mana_value", spell.getManaValue());
            cast.addProperty("mana_paid", payment.count());
            cast.addProperty("black_paid", payment.getBlack());
            cast.addProperty("stack_size", game.getStack().size());
            result.add("cast", cast);
        });
        if (window.has("response")) castSpell(1, MAIN, opponent, field("response"), field("target"), CARD);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(result.has("cast"));
        assertEquals(window.has("response"), result.has("after_response"));
        if (!result.has("after_response")) result.add("after_response", JsonNull.INSTANCE);
        assertTrue(currentGame.getStack().isEmpty());
        Zone destination;
        switch (field("destination")) {
            case "Battlefield": destination = Zone.BATTLEFIELD; break;
            case "Graveyard": destination = Zone.GRAVEYARD; break;
            case "Exile": destination = Zone.EXILED; break;
            default: throw new AssertionError("unexpected destination");
        }
        assertEquals(destination, currentGame.getState().getZone(targetId));
        assertEquals(destination == Zone.BATTLEFIELD, targetStamp == currentGame.getState().getZoneChangeCounter(targetId));
        assertEquals(Zone.GRAVEYARD, currentGame.getState().getZone(handId));
        assertNotEquals(stackStamp, currentGame.getState().getZoneChangeCounter(handId));
        result.add("final", publicState(currentGame));
        Files.write(Paths.get(System.getProperty(IO + "output"),
                field("name") + (seat == 0 ? "-One.json" : "-Two.json")),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
