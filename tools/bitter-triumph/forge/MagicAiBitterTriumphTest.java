package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.ComputerUtilCost;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.GameActionUtil;
import forge.game.card.Card;
import forge.game.card.CounterEnumType;
import forge.game.card.CounterType;
import forge.game.cost.CostDiscard;
import forge.game.cost.CostPayLife;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiBitterTriumphTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.triumph.";
    private static final String TRIUMPH = "Bitter Triumph";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(row -> {
                    for (int seat = 0; seat < 2; seat++) rows.add(new Object[]{row.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    private void prepare(Player player, JsonArray entries) {
        if (entries == null) return;
        entries.forEach(item -> {
            var row = item.getAsJsonArray();
            var card = addCardToZone(row.get(0).getAsString(), player, ZoneType.valueOf(row.get(1).getAsString()));
            if (card.isPlaneswalker()) {
                card.setCounters(CounterEnumType.LOYALTY, Integer.parseInt(card.getBaseLoyalty()));
            }
        });
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility printed(Game game, Player player, Card hand) {
        game.getPhaseHandler().setPriority(player);
        var ability = hand.getFirstSpellAbility();
        ability.setActivatingPlayer(player);
        return ability;
    }

    private static SpellAbility cast(Game game, Player player, SpellAbility ability, Card target) {
        assertTrue(ability.canPlay(), ability.toString());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability, chosen -> {
            if (target != null) {
                assertTrue(chosen.canTarget(target), ability.toString());
                chosen.getTargets().add(target);
            }
        }), ability.toString());
        settle(game);
        var stacked = game.getStack().peekAbility();
        assertSame(stacked.getActivatingPlayer(), player);
        assertEquals(stacked.getHostCard().getId(), ability.getHostCard().getId());
        assertEquals(stacked.getTargets().size(), target == null ? 0 : 1);
        if (target != null) {
            assertTrue(stacked.getTargets().getTargetCards().getFirst().equalsWithGameTimestamp(target));
        }
        return stacked;
    }

    private static JsonObject board(Game game, Player caster, Player opponent, Card target, long stamp) {
        var current = game.getCardState(target);
        boolean present = current.isInZone(ZoneType.Battlefield);
        assertEquals(current.getGameTimestamp() == stamp, present);
        var seats = List.of(caster, opponent);
        var state = new JsonObject();
        state.addProperty("target_present", present);
        state.addProperty("target_tapped", present && current.isTapped());
        state.addProperty("target_creature", present && current.isCreature());
        state.addProperty("target_planeswalker", present && current.isPlaneswalker());
        state.add("life", JSON.toJsonTree(seats.stream().map(Player::getLife).toList()));
        state.add("hand_sizes", JSON.toJsonTree(seats.stream().map(p -> p.getCardsIn(ZoneType.Hand).size()).toList()));
        state.add("graveyard", JSON.toJsonTree(seats.stream().map(p -> p.getCardsIn(ZoneType.Graveyard)
                .stream().map(Card::getName).sorted().toList()).toList()));
        state.add("exile", JSON.toJsonTree(seats.stream().map(p -> game.getCardsIn(ZoneType.Exile)
                .stream().filter(card -> card.getOwner() == p).map(Card::getName).sorted().toList()).toList()));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private static String costType(SpellAbility ability) {
        if (ability.getPayCosts().hasSpecificCostType(CostDiscard.class)) return "Discard";
        assertTrue(ability.getPayCosts().hasSpecificCostType(CostPayLife.class));
        return "Life";
    }

    @Test(dataProvider = "windows")
    public void bitterTriumph(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, window.has("off_turn") ? opponent : caster);
        int initialLife = window.has("life") ? window.get("life").getAsInt() : 20;
        caster.setLife(initialLife, null);
        opponent.setLife(20, null);
        prepare(caster, window.getAsJsonArray("caster"));
        prepare(opponent, window.getAsJsonArray("opponent"));
        addCardToZone("Swamp", caster, ZoneType.Battlefield);
        addCardToZone("Forest", caster, ZoneType.Battlefield);
        addCardToZone("Island", caster, ZoneType.Library);
        addCardToZone("Mountain", opponent, ZoneType.Library);
        addCardToZone("Brainstorm", opponent, ZoneType.Hand);
        var hand = addCardToZone(TRIUMPH, caster, ZoneType.Hand);
        var discard = window.has("discard")
                ? addCardToZone(window.get("discard").getAsString(), caster, ZoneType.Hand) : null;
        long discardStamp = discard == null ? -1 : discard.getGameTimestamp();
        var response = window.has("response")
                ? addCardToZone(window.get("response").getAsString(), opponent, ZoneType.Hand) : null;
        settle(game);

        assertTrue(hand.isInstant() && hand.isBlack());
        assertEquals(hand.getCMC(), 2);
        var target = game.getCardsIn(ZoneType.Battlefield).stream()
                .filter(card -> card.getName().equals(window.get("target").getAsString())).findFirst().orElseThrow();
        long stamp = target.getGameTimestamp();
        var result = new JsonObject();
        result.add("initial", board(game, caster, opponent, target, stamp));
        var ordinary = printed(game, caster, hand);
        var copies = GameActionUtil.getAdditionalCostSpell(ordinary).stream()
                .filter(ability -> ComputerUtilCost.canPayCost(ability, caster, false)).toList();
        var options = JSON.toJsonTree(copies.stream().map(MagicAiBitterTriumphTest::costType).sorted().toList());
        assertEquals(options, window.get("cost_options"));
        result.add("cost_options", options);
        if (window.has("pay")) {
            var targets = JSON.toJsonTree(game.getCardsIn(ZoneType.Battlefield).stream()
                    .filter(ordinary::canTarget).map(Card::getName).sorted().toList());
            assertEquals(targets, window.get("targets"));
            result.add("targets", targets);
            String chosen = window.get("pay").getAsString();
            var ability = copies.stream().filter(candidate -> costType(candidate).equals(chosen))
                    .findFirst().orElseThrow();
            var spell = cast(game, caster, ability, target);
            var stacked = spell.getHostCard();
            assertTrue(stacked.isInZone(ZoneType.Stack) && stacked.isInstant() && stacked.isBlack());
            assertFalse(caster.getCardsIn(ZoneType.Hand).contains(hand));
            if (discard != null) {
                var current = game.getCardState(discard);
                if ("Discard".equals(chosen)) {
                    boolean replaced = window.get("name").getAsString().equals("discard-and-destroy-into-exile");
                    assertTrue(current.isInZone(replaced ? ZoneType.Exile : ZoneType.Graveyard));
                    assertNotEquals(current.getGameTimestamp(), discardStamp);
                } else {
                    assertTrue(current.isInZone(ZoneType.Hand));
                    assertEquals(current.getGameTimestamp(), discardStamp);
                }
            }
            var paid = new JsonObject();
            paid.add("board", board(game, caster, opponent, target, stamp));
            paid.addProperty("mana_value", stacked.getCMC());
            paid.addProperty("mana_paid", spell.getPayingMana().size());
            paid.addProperty("black_paid", spell.getPayingMana().stream()
                    .filter(mana -> mana.getColor() == MagicColor.BLACK).count());
            paid.addProperty("life_paid", initialLife - caster.getLife());
            paid.addProperty("target_controller", target.getController() == caster ? "caster" : "opponent");
            result.add("cast", paid);
            if (response != null) {
                cast(game, opponent, printed(game, opponent, response),
                        "Veil of Summer".equals(response.getName()) ? null : target);
                assertEquals(game.getStack().size(), 2);
                resolve(game);
                assertSame(game.getStack().peekAbility(), spell);
                assertEquals(spell.canTarget(target), "Mending Touch".equals(response.getName()));
                result.add("after_response", board(game, caster, opponent, target, stamp));
            }
            resolve(game);
            var moved = game.getCardState(stacked);
            assertNotEquals(moved.getGameTimestamp(), stacked.getGameTimestamp());
            if (window.get("name").getAsString().equals("discard-and-destroy-into-exile")) {
                for (var card : List.of(moved, game.getCardState(target), game.getCardState(discard))) {
                    assertTrue(card.isInZone(ZoneType.Exile));
                    assertEquals(card.getCounters(CounterType.getType("VOID")), 1);
                }
            } else {
                assertTrue(moved.isInZone(ZoneType.Graveyard));
            }
        } else {
            assertTrue(copies.isEmpty());
            assertTrue(hand.isInZone(ZoneType.Hand));
            result.addProperty("cast_offered", !copies.isEmpty());
        }
        assertTrue(game.getStack().isEmpty());
        assertTrue(game.getCardState(target).isInZone(ZoneType.valueOf(window.get("end_zone").getAsString())));
        result.add("settled", board(game, caster, opponent, target, stamp));
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
