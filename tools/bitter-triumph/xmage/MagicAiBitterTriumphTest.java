package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.SpellAbility;
import mage.abilities.costs.Cost;
import mage.abilities.costs.OrCost;
import mage.abilities.costs.common.DiscardCardCost;
import mage.abilities.costs.common.PayLifeCost;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.counters.CounterType;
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
import java.util.Locale;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiBitterTriumphTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.triumph.";
    private static final String CARD = "Bitter Triumph";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private final JsonObject window;
    private final int seat;
    private final JsonObject result = new JsonObject();

    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID handId;
    private UUID discardId;
    private UUID targetId;
    private int handStamp;
    private int discardStamp;
    private int targetStamp;
    private int stackStamp;
    private boolean sawResponse;
    private boolean offeredBoth;

    public MagicAiBitterTriumphTest(String name, JsonObject window, int seat) {
        this.window = window;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{0}, seat={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))), StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(input).getAsJsonArray().forEach(item -> {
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

        @Override public boolean chooseUse(Outcome outcome, String message, String secondMessage,
                                           String yes, String no, Ability source, Game game) {
            if (message != null && message.toLowerCase(Locale.ROOT).startsWith("discard a card or pay 3 life")) {
                assertEquals(caster.getId(), getId());
                assertFalse(offeredBoth);
                assertEquals("Discard a card", yes);
                assertEquals("Pay 3 life", no);
                offeredBoth = true;
            }
            return super.chooseUse(outcome, message, secondMessage, yes, no, source, game);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private String field(String key) {
        return window.get(key).getAsString();
    }

    private static Zone zone(String text) {
        return text.equals("Exile") ? Zone.EXILED : Zone.valueOf(text.toUpperCase(Locale.ROOT));
    }

    private void prepare(TestPlayer player, JsonArray entries) {
        if (entries == null) return;
        entries.forEach(entry -> {
            JsonArray row = entry.getAsJsonArray();
            addCard(zone(row.get(1).getAsString()), player, row.get(0).getAsString());
        });
    }

    private Card findHand(Game game, TestPlayer player, String name) {
        return game.getPlayer(player.getId()).getHand().getCards(game).stream()
                .filter(card -> name.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
    }

    private static OrCost extra(SpellAbility spell) {
        return spell.getCosts().stream().filter(OrCost.class::isInstance)
                .map(OrCost.class::cast).findFirst().orElseThrow(AssertionError::new);
    }

    private JsonObject board(Game game) {
        Permanent target = game.getPermanent(targetId);
        boolean present = target != null;
        assertEquals(present, targetStamp == game.getState().getZoneChangeCounter(targetId));
        JsonObject state = new JsonObject();
        state.addProperty("target_present", present);
        state.addProperty("target_tapped", present && target.isTapped());
        state.addProperty("target_creature", present && target.isCreature(game));
        state.addProperty("target_planeswalker", present && target.isPlaneswalker(game));
        List<Player> seats = Arrays.asList(game.getPlayer(caster.getId()), game.getPlayer(opponent.getId()));
        state.add("life", JSON.toJsonTree(seats.stream().map(Player::getLife).collect(Collectors.toList())));
        state.add("hand_sizes", JSON.toJsonTree(seats.stream().map(p -> p.getHand().size()).collect(Collectors.toList())));
        state.add("graveyard", JSON.toJsonTree(seats.stream().map(p -> p.getGraveyard().getCards(game)
                .stream().map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        state.add("exile", JSON.toJsonTree(seats.stream().map(p -> game.getExile().getCardsOwned(game, p.getId())
                .stream().map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private void observeResponse(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN || !result.has("cast")
                || !window.has("response") || result.has("after_response")) return;
        if (!(game.getStack().getFirstOrNull() instanceof Spell)) return;
        Spell top = (Spell) game.getStack().getFirstOrNull();
        if (game.getStack().size() == 2 && field("response").equals(top.getName())) {
            assertEquals(opponent.getId(), top.getControllerId());
            if (!"Veil of Summer".equals(field("response"))) {
                assertEquals(targetId, top.getSpellAbility().getTargets().get(0).getFirstTarget());
            }
            sawResponse = true;
        }
        if (sawResponse && game.getStack().size() == 1 && handId.equals(top.getSourceId())) {
            boolean remainsLegal = "Mending Touch".equals(field("response"));
            SpellAbility ability = top.getSpellAbility();
            assertEquals(remainsLegal, ability.getTargets().get(0).isLegal(ability, game));
            result.add("after_response", board(game));
        }
    }

    @Test
    public void bitterTriumph() throws Exception {
        caster = seat == 0 ? playerA : playerB;
        opponent = seat == 0 ? playerB : playerA;
        activePlayer = window.has("off_turn") ? opponent : caster;
        int initialLife = window.has("life") ? window.get("life").getAsInt() : 20;
        setLife(caster, initialLife);
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, caster, "Island", 2);
        addCard(Zone.LIBRARY, opponent, "Mountain", 2);
        addCard(Zone.HAND, caster, CARD);
        addCard(Zone.HAND, opponent, "Brainstorm");
        addCard(Zone.BATTLEFIELD, caster, "Swamp");
        addCard(Zone.BATTLEFIELD, caster, "Forest");
        prepare(caster, window.getAsJsonArray("caster"));
        prepare(opponent, window.getAsJsonArray("opponent"));
        if (window.has("discard")) addCard(Zone.HAND, caster, field("discard"));
        if (window.has("response")) addCard(Zone.HAND, opponent, field("response"));
        boolean blocked = !window.has("pay");
        boolean discard = !blocked && "Discard".equals(field("pay"));
        boolean both = window.getAsJsonArray("cost_options").size() == 2;
        boolean replaced = field("name").equals("discard-and-destroy-into-exile");

        runCode("target and cost candidates", 1, MAIN, caster, (info, player, game) -> {
            Card card = findHand(game, caster, CARD);
            assertTrue(card.getCardType(game).contains(CardType.INSTANT) && card.getColor(game).isBlack());
            assertEquals(2, card.getManaValue());
            handId = card.getId();
            handStamp = card.getZoneChangeCounter(game);
            if (window.has("discard")) {
                Card costCard = findHand(game, caster, field("discard"));
                discardId = costCard.getId();
                discardStamp = costCard.getZoneChangeCounter(game);
            }
            Permanent target = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(p -> field("target").equals(p.getName())).findFirst().orElseThrow(AssertionError::new);
            targetId = target.getId();
            targetStamp = target.getZoneChangeCounter(game);
            result.add("initial", board(game));
            SpellAbility spell = card.getSpellAbility().copy();
            spell.setControllerId(caster.getId());
            boolean canDiscard = new DiscardCardCost().getTargets().get(0)
                    .possibleTargets(caster.getId(), spell, game).stream().anyMatch(id -> !id.equals(handId));
            boolean canPayLife = new PayLifeCost(3).canPay(spell, spell, caster.getId(), game);
            JsonArray options = new JsonArray();
            if (canDiscard) options.add("Discard");
            if (canPayLife) options.add("Life");
            assertEquals(window.get("cost_options"), options);
            result.add("cost_options", options);
            if (blocked) {
                Player actor = game.getPlayer(caster.getId());
                result.addProperty("cast_offered", actor.getPlayable(game, true).stream()
                        .anyMatch(ability -> handId.equals(ability.getSourceId())));
                assertFalse(actor.cast(spell, game, false, null));
                assertEquals(result.get("initial"), board(game));
                assertEquals(handStamp, game.getState().getZoneChangeCounter(handId));
            } else {
                assertTrue(extra(spell).canPay(spell, spell, caster.getId(), game));
                JsonElement targets = JSON.toJsonTree(spell.getTargets().get(0).possibleTargets(caster.getId(), spell, game)
                        .stream().map(id -> game.getPermanent(id).getName()).sorted().collect(Collectors.toList()));
                assertEquals(window.get("targets"), targets);
                result.add("targets", targets);
            }
        });
        if (blocked) {
            addTarget(caster, field("target"));
        } else {
            castSpell(1, MAIN, caster, CARD);
            addTarget(caster, field("target"));
            if (both) setChoice(caster, discard);
            if (discard) setChoice(caster, field("discard"));
            runCode("paid spell", 1, MAIN, caster, (info, player, game) -> {
                assertEquals(1, game.getStack().size());
                Spell spell = (Spell) game.getStack().peek();
                assertEquals(handId, spell.getSourceId());
                assertEquals(caster.getId(), spell.getControllerId());
                stackStamp = game.getState().getZoneChangeCounter(handId);
                assertNotEquals(handStamp, stackStamp);
                assertTrue(spell.getCardType(game).contains(CardType.INSTANT) && spell.getColor(game).isBlack());
                SpellAbility ability = spell.getSpellAbility();
                assertEquals(1, ability.getTargets().get(0).getTargets().size());
                assertEquals(targetId, ability.getTargets().get(0).getFirstTarget());
                Cost selected = extra(ability).getSelectedCost();
                assertTrue(discard ? selected instanceof DiscardCardCost : selected instanceof PayLifeCost);
                if (discardId != null) {
                    assertEquals(discard ? (replaced ? Zone.EXILED : Zone.GRAVEYARD) : Zone.HAND,
                            game.getState().getZone(discardId));
                    assertEquals(!discard, discardStamp == game.getState().getZoneChangeCounter(discardId));
                }
                Permanent target = game.getPermanent(targetId);
                JsonObject paid = new JsonObject();
                paid.add("board", board(game));
                paid.addProperty("mana_value", spell.getManaValue());
                paid.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
                paid.addProperty("black_paid", spell.getStackAbility().getManaCostsToPay().getPayment().getBlack());
                paid.addProperty("life_paid", initialLife - game.getPlayer(caster.getId()).getLife());
                paid.addProperty("target_controller", target.getControllerId().equals(caster.getId()) ? "caster" : "opponent");
                result.add("cast", paid);
            });
        }
        if (window.has("response")) {
            castSpell(1, MAIN, opponent, field("response"),
                    "Veil of Summer".equals(field("response")) ? TestPlayer.NO_TARGET : field("target"), CARD);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        assertEquals(!blocked, result.has("cast"));
        assertEquals(both, offeredBoth);
        assertEquals(window.has("response"), result.has("after_response"));
        assertTrue(game.getStack().isEmpty());
        assertEquals(zone(field("end_zone")), game.getState().getZone(targetId));
        if (blocked) {
            assertEquals(Zone.HAND, game.getState().getZone(handId));
        } else {
            assertEquals(replaced ? Zone.EXILED : Zone.GRAVEYARD, game.getState().getZone(handId));
            assertNotEquals(stackStamp, game.getState().getZoneChangeCounter(handId));
            if (replaced) {
                for (UUID id : Arrays.asList(handId, targetId, discardId)) {
                    assertEquals(1, game.getCard(id).getCounters(game).getCount(CounterType.VOID));
                }
            }
        }
        result.add("settled", board(game));
        String file = field("name") + (seat == 0 ? "-One.json" : "-Two.json");
        Files.write(Paths.get(System.getProperty(IO + "output"), file), JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
