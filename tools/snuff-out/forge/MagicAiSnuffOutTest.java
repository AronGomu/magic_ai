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
import forge.game.card.CounterType;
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

public class MagicAiSnuffOutTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.snuffout.";
    private static final String SNUFF = "Snuff Out";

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
        entries.forEach(item -> {
            var row = item.getAsJsonArray();
            addCardToZone(row.get(0).getAsString(), player, ZoneType.valueOf(row.get(1).getAsString()));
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
            assertTrue(chosen.canTarget(target), ability.toString());
            chosen.getTargets().add(target);
        }), ability.toString());
        settle(game);
        var stacked = game.getStack().peekAbility();
        assertSame(stacked.getActivatingPlayer(), player);
        assertEquals(stacked.getHostCard().getId(), ability.getHostCard().getId());
        assertEquals(stacked.getTargets().size(), 1);
        assertTrue(stacked.getTargets().getTargetCards().getFirst().equalsWithGameTimestamp(target));
        return stacked;
    }

    private static List<String> targets(Game game, SpellAbility ability) {
        return game.getCardsIn(ZoneType.Battlefield).stream().filter(ability::canTarget)
                .map(Card::getName).sorted().toList();
    }

    private static Card hand(Player actor, String name) {
        return actor.getCardsIn(ZoneType.Hand).stream().filter(c -> c.getName().equals(name))
                .findFirst().orElseThrow();
    }

    private static JsonObject board(Game game, Player caster, Player opponent, Card target, long stamp) {
        var current = game.getCardState(target);
        boolean present = current.isInZone(ZoneType.Battlefield);
        assertEquals(current.getGameTimestamp() == stamp, present);
        var side = List.of(caster, opponent);
        var state = new JsonObject();
        state.addProperty("target_present", present);
        state.addProperty("target_black", present && current.isBlack());
        state.addProperty("target_tapped", present && current.isTapped());
        state.add("life", JSON.toJsonTree(side.stream().map(Player::getLife).toList()));
        state.add("graveyard", JSON.toJsonTree(side.stream().map(player -> player.getCardsIn(ZoneType.Graveyard)
                .stream().map(Card::getName).sorted().toList()).toList()));
        state.add("exile", JSON.toJsonTree(side.stream().map(player -> game.getCardsIn(ZoneType.Exile)
                .stream().filter(card -> card.getOwner() == player).map(Card::getName).sorted().toList()).toList()));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    @Test(dataProvider = "windows")
    public void snuffOut(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, window.has("off_turn") ? opponent : caster);
        int initialLife = window.has("life") ? window.get("life").getAsInt() : 20;
        caster.setLife(initialLife, null);
        opponent.setLife(20, null);
        prepare(caster, window.getAsJsonArray("caster"));
        prepare(opponent, window.getAsJsonArray("opponent"));
        var spellCard = addCardToZone(SNUFF, caster, ZoneType.Hand);
        addCardToZone("Forest", caster, ZoneType.Library);
        addCardToZone("Mountain", opponent, ZoneType.Library);
        settle(game);
        assertTrue(spellCard.isInstant() && spellCard.isBlack());
        assertEquals(spellCard.getCMC(), 4);

        var target = game.getCardsIn(ZoneType.Battlefield).stream()
                .filter(card -> card.getName().equals(window.get("target").getAsString())).findFirst().orElseThrow();
        long targetStamp = target.getGameTimestamp();
        var result = new JsonObject();
        if (window.has("tap_sea")) {
            var sea = caster.getCardsIn(ZoneType.Battlefield).stream()
                    .filter(card -> card.getName().equals("Underground Sea")).findFirst().orElseThrow();
            sea.setTapped(true);
        }
        result.add("targets", JSON.toJsonTree(targets(game, printed(game, caster, spellCard))));
        assertEquals(result.get("targets"), window.get("targets"));
        if (window.has("before")) {
            cast(game, caster, printed(game, caster, hand(caster, window.get("before").getAsString())), target);
            resolve(game);
        }
        var ordinary = printed(game, caster, spellCard);
        result.add("ready_targets", JSON.toJsonTree(targets(game, ordinary)));
        assertEquals(result.get("ready_targets"), window.get(window.has("ready_targets") ? "ready_targets" : "targets"));
        var alternatives = GameActionUtil.getAlternativeCosts(ordinary, caster, true).stream()
                .filter(ability -> ComputerUtilCost.canPayCost(ability, caster, false)).toList();
        boolean available = !alternatives.isEmpty();
        assertEquals(available, window.get("alternative").getAsBoolean());
        result.addProperty("alternative", available);

        String payment = window.get("payment").getAsString();
        if ("Blocked".equals(payment)) {
            assertFalse(ComputerUtilCost.canPayCost(ordinary, caster, false));
            assertTrue(spellCard.isInZone(ZoneType.Hand));
        } else {
            var spell = cast(game, caster, "Life".equals(payment) ? alternatives.get(0) : ordinary, target);
            var stacked = spell.getHostCard();
            assertTrue(stacked.isInZone(ZoneType.Stack));
            assertFalse(caster.getCardsIn(ZoneType.Hand).contains(spellCard));
            assertTrue(stacked.isInstant() && stacked.isBlack());
            var paid = new JsonObject();
            paid.addProperty("mana_value", stacked.getCMC());
            paid.addProperty("mana_paid", spell.getPayingMana().size());
            paid.addProperty("black_paid", spell.getPayingMana().stream()
                    .filter(mana -> mana.getColor() == MagicColor.BLACK).count());
            paid.addProperty("life_paid", initialLife - caster.getLife());
            paid.addProperty("target_controller", target.getController() == caster ? "caster" : "opponent");
            paid.addProperty("stack_size", game.getStack().size());
            result.add("cast", paid);
            if (window.has("response")) {
                cast(game, opponent, printed(game, opponent, hand(opponent, window.get("response").getAsString())), target);
                assertEquals(game.getStack().size(), 2);
                resolve(game);
                assertSame(game.getStack().peekAbility(), spell);
                result.add("after_response", board(game, caster, opponent, target, targetStamp));
            }
            resolve(game);
            var moved = game.getCardState(stacked);
            assertNotEquals(moved.getGameTimestamp(), stacked.getGameTimestamp());
            if (window.get("name").getAsString().equals("graveyard-replacement")) {
                for (var card : List.of(moved, game.getCardState(target))) {
                    assertEquals(card.getCounters(CounterType.getType("VOID")), 1);
                }
            }
        }
        assertTrue(game.getStack().isEmpty());
        assertTrue(game.getCardState(target).isInZone(ZoneType.valueOf(window.get("end_zone").getAsString())));
        result.add("settled", board(game, caster, opponent, target, targetStamp));
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
