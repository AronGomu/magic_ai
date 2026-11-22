package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.ComputerUtilCost;
import forge.game.Game;
import forge.game.GameActionUtil;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiReverentSilenceTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.silence.";
    private static final String CARD = "Reverent Silence";
    private static final String BEANSTALK = "Up the Beanstalk";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(window -> {
                    for (int seat = 0; seat < 2; seat++) {
                        rows.add(new Object[]{window.getAsJsonObject(), seat});
                    }
                });
        return rows.toArray(Object[][]::new);
    }

    private static boolean flag(JsonObject window, String key) {
        return window.has(key) && window.get(key).getAsBoolean();
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static JsonObject board(Game game, Player caster, Player opponent) {
        var seats = List.of(caster, opponent);
        var state = new JsonObject();
        state.add("battlefield", JSON.toJsonTree(seats.stream().map(p ->
                game.getCardsIn(ZoneType.Battlefield).stream().filter(c -> c.getController() == p)
                        .map(Card::getName).sorted().toList()).toList()));
        state.add("graveyards", JSON.toJsonTree(seats.stream().map(p ->
                p.getCardsIn(ZoneType.Graveyard).stream().map(Card::getName).sorted().toList()).toList()));
        state.add("exile", JSON.toJsonTree(seats.stream().map(p ->
                game.getCardsIn(ZoneType.Exile).stream().filter(c -> c.getOwner() == p)
                        .map(Card::getName).sorted().toList()).toList()));
        state.add("life", JSON.toJsonTree(seats.stream().map(Player::getLife).toList()));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    @Test(dataProvider = "windows")
    public void reverentSilence(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, flag(window, "off_turn") ? opponent : caster);
        for (var player : List.of(caster, opponent)) {
            player.setLife(20, null);
            addCardToZone("Forest", player, ZoneType.Library);
        }
        var hand = addCardToZone(CARD, caster, ZoneType.Hand);
        addCardToZone("Ponder", opponent, ZoneType.Hand);
        addCard("Grizzly Bears", caster);
        addCard("Mishra's Bauble", opponent);
        window.getAsJsonArray("caster_lands").forEach(name -> {
            var land = addCard(name.getAsString(), caster);
            land.setTapped(flag(window, "tapped"));
        });
        var opponentLands = window.has("opponent_lands")
                ? window.getAsJsonArray("opponent_lands") : new JsonArray();
        opponentLands.forEach(name -> addCard(name.getAsString(), opponent));
        if (!flag(window, "empty")) {
            addCard(BEANSTALK, caster);
            addCard(window.has("opponent_enchantment")
                    ? window.get("opponent_enchantment").getAsString() : BEANSTALK, opponent);
        }
        var counter = flag(window, "countered") ? addCardToZone("Counterspell", opponent, ZoneType.Hand) : null;
        settle(game);
        game.getPhaseHandler().setPriority(caster);
        var printed = hand.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        var alternatives = GameActionUtil.getAlternativeCosts(printed, caster, true).stream()
                .filter(sa -> sa.canPlay() && ComputerUtilCost.canPayCost(sa, caster, false)).toList();
        assertTrue(alternatives.size() <= 1);
        assertFalse(printed.usesTargeting());
        var initial = new JsonObject();
        initial.addProperty("mana_value", hand.getCMC());
        initial.addProperty("sorcery", hand.isSorcery());
        initial.addProperty("green", hand.isGreen());
        initial.addProperty("alternative", !alternatives.isEmpty());
        initial.add("state", board(game, caster, opponent));
        var result = new JsonObject();
        result.add("initial", initial);
        var payment = window.get("payment").getAsString();
        if (payment.equals("blocked")) {
            assertFalse(printed.canPlay() && ComputerUtilCost.canPayCost(printed, caster, false));
            assertTrue(hand.isInZone(ZoneType.Hand));
        } else {
            boolean alternative = payment.equals("alternative");
            var chosen = alternative ? alternatives.get(0) : printed;
            assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, chosen, sa -> assertFalse(sa.usesTargeting())));
            settle(game);
            var stacked = game.getStack().peekAbility();
            assertEquals(stacked.getHostCard().getId(), hand.getId());
            assertTrue(stacked.getHostCard().isInZone(ZoneType.Stack));
            long stackStamp = stacked.getHostCard().getGameTimestamp();
            assertFalse(caster.getCardsIn(ZoneType.Hand).contains(hand));
            assertSame(stacked.getActivatingPlayer(), caster);
            var cast = new JsonObject();
            cast.addProperty("mana_value", stacked.getHostCard().getCMC());
            cast.addProperty("mana_paid", stacked.getPayingMana().size());
            cast.addProperty("alternative", alternative);
            cast.addProperty("targets", stacked.getTargets().size());
            cast.add("state", board(game, caster, opponent));
            result.add("cast", cast);
            if (counter != null) {
                game.getPhaseHandler().setPriority(opponent);
                var answer = counter.getFirstSpellAbility();
                answer.setActivatingPlayer(opponent);
                assertTrue(ComputerUtil.handlePlayingSpellAbility(opponent, answer, sa -> sa.getTargets().add(stacked)));
                assertEquals(game.getStack().size(), 2);
            }
            game.getStack().resolveStack();
            settle(game);
            var grave = game.getCardState(hand);
            assertTrue(grave.isInZone(ZoneType.Graveyard));
            assertNotEquals(grave.getGameTimestamp(), stackStamp);
        }
        result.add("resolved", board(game, caster, opponent));
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
