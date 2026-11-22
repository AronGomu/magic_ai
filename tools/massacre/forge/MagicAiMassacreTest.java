package forge.ai.simulation;

import com.google.gson.Gson;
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
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

import static org.testng.Assert.*;

/** Authored windows driven by the pinned game's printed spell abilities. */
public class MagicAiMassacreTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.massacre.";
    private static final String MASSACRE = "Massacre";
    private static final String BEARS = "Grizzly Bears";
    private static final String WURM = "Craw Wurm";
    private static final String BAUBLE = "Mishra's Bauble";
    private static final String ALARM = "Raise the Alarm";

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

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility cast(Game game, Player player, SpellAbility spell) {
        game.getPhaseHandler().setPriority(player);
        spell.setActivatingPlayer(player);
        assertTrue(spell.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, spell, chosen -> {
            assertFalse(chosen.usesTargeting());
        }));
        settle(game);
        var stacked = game.getStack().peekAbility();
        assertEquals(stacked.getHostCard().getId(), spell.getHostCard().getId());
        assertSame(stacked.getActivatingPlayer(), player);
        return stacked;
    }

    private static JsonObject board(Game game, Player caster, Player opponent) {
        var players = List.of(caster, opponent);
        var state = new JsonObject();
        state.add("creatures", JSON.toJsonTree(players.stream().map(p -> p.getCardsIn(ZoneType.Battlefield)
                .stream().filter(Card::isCreature).map(c -> (c.isToken() ? "Soldier token" : c.getName())
                        + ":" + c.getNetPower() + "/" + c.getNetToughness() + "/" + c.getDamage())
                .sorted().toList()).toList()));
        state.add("graveyards", JSON.toJsonTree(players.stream().map(p -> p.getCardsIn(ZoneType.Graveyard)
                .stream().map(Card::getName).sorted().toList()).toList()));
        state.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).toList()));
        state.addProperty("bauble", opponent.getCardsIn(ZoneType.Battlefield).stream()
                .filter(c -> c.getName().equals(BAUBLE)).count());
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    @Test(dataProvider = "windows")
    public void massacre(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        var offTurn = flag(window, "off_turn");
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, offTurn ? opponent : caster);
        for (var player : List.of(caster, opponent)) {
            player.setLife(20, null);
            addCardToZone("Forest", player, ZoneType.Library);
            addCard(BEARS, player);
            addCard(WURM, player);
        }
        addCard(BAUBLE, opponent);
        addCardToZone("Ponder", opponent, ZoneType.Hand);
        var hand = addCardToZone(MASSACRE, caster, ZoneType.Hand);
        window.getAsJsonArray("caster_lands").forEach(name -> {
            var land = addCard(name.getAsString(), caster);
            land.setTapped(flag(window, "tapped"));
        });
        window.getAsJsonArray("opponent_lands").forEach(name -> {
            var land = addCard(name.getAsString(), opponent);
            land.setTapped(flag(window, "tapped"));
        });
        if (flag(window, "blood_moon")) addCard("Blood Moon", opponent);
        var temporal = flag(window, "temporal");
        var alarm = temporal ? addCardToZone(ALARM, opponent, ZoneType.Hand) : null;
        var lateBears = temporal ? addCardToZone(BEARS, caster, ZoneType.Hand) : null;
        settle(game);
        game.getPhaseHandler().setPriority(caster);
        var printed = hand.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        var alternatives = GameActionUtil.getAlternativeCosts(printed, caster, true).stream()
                .filter(SpellAbility::canPlay).toList();
        assertEquals(alternatives.size(), window.get("alternative").getAsBoolean() ? 1 : 0);
        assertEquals(printed.canPlay(), !offTurn);
        assertEquals(hand.getCMC(), 4);
        assertTrue(hand.isSorcery() && hand.isBlack());
        var result = new JsonObject();
        var initial = new JsonObject();
        initial.addProperty("mana_value", hand.getCMC());
        initial.addProperty("sorcery", hand.isSorcery());
        initial.addProperty("black", hand.isBlack());
        initial.addProperty("alternative", !alternatives.isEmpty());
        initial.add("state", board(game, caster, opponent));
        result.add("initial", initial);
        var payment = window.get("payment").getAsString();
        if (payment.equals("blocked")) {
            assertTrue(offTurn || !ComputerUtilCost.canPayCost(printed, caster, false));
            assertTrue(hand.isInZone(ZoneType.Hand));
        } else {
            var waived = payment.equals("waived");
            var stacked = cast(game, caster, waived ? alternatives.get(0) : printed);
            long stackStamp = stacked.getHostCard().getGameTimestamp();
            assertTrue(stacked.getHostCard().isInZone(ZoneType.Stack));
            assertFalse(caster.getCardsIn(ZoneType.Hand).contains(hand));
            var announced = new JsonObject();
            announced.addProperty("mana_value", stacked.getHostCard().getCMC());
            announced.addProperty("mana_paid", stacked.getPayingMana().size());
            announced.addProperty("alternative", waived);
            announced.addProperty("targets", stacked.getTargets().size());
            result.add("cast", announced);
            if (temporal) {
                cast(game, opponent, alarm.getFirstSpellAbility());
                assertEquals(game.getStack().size(), 2);
                resolve(game);
                assertEquals(game.getStack().peekAbility(), stacked);
                result.add("before_resolution", board(game, caster, opponent));
            }
            resolve(game);
            var grave = game.getCardState(hand);
            assertTrue(grave.isInZone(ZoneType.Graveyard));
            assertNotEquals(grave.getGameTimestamp(), stackStamp);
        }
        result.add("resolved", board(game, caster, opponent));
        if (temporal) {
            cast(game, caster, lateBears.getFirstSpellAbility());
            resolve(game);
            result.add("later", board(game, caster, opponent));
            // Enter the real cleanup phase, whose turn-based actions end PumpAll.
            game.getPhaseHandler().endTurnByEffect();
            settle(game);
            result.add("cleanup", board(game, caster, opponent));
        }
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
