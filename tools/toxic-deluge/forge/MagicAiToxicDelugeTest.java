package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.ComputerUtilCost;
import forge.game.Game;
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

/** Observes the pinned printed ability with scripted announcements. */
public class MagicAiToxicDelugeTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.deluge.";
    private static final String DELUGE = "Toxic Deluge";
    private static final String BAUBLE = "Mishra's Bauble";

    @DataProvider
    public Object[][] windows() throws Exception {
        var cases = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(window -> {
                    for (int seat = 0; seat < 2; seat++) {
                        cases.add(new Object[]{window.getAsJsonObject(), seat});
                    }
                });
        return cases.toArray(Object[][]::new);
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility cast(Game game, Player player, SpellAbility spell, Integer x, SpellAbility target) {
        game.getPhaseHandler().setPriority(player);
        spell.setActivatingPlayer(player);
        assertTrue(spell.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, spell, announced -> {
            assertEquals(announced.usesTargeting(), target != null);
            if (x != null) announced.setXManaCostPaid(x);
            if (target != null) announced.getTargets().add(target);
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
                .filter(c -> BAUBLE.equals(c.getName())).count());
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    @Test(dataProvider = "windows")
    public void toxicDeluge(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        var name = window.get("name").getAsString();
        var x = window.get("x").getAsInt();
        var temporal = name.equals("temporal");
        var countered = name.equals("countered");
        var offTurn = name.equals("off-turn");
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, offTurn ? opponent : caster);
        caster.setLife(window.get("life").getAsInt(), null);
        for (var player : List.of(caster, opponent)) {
            addCardToZone("Forest", player, ZoneType.Library);
            addCard("Grizzly Bears", player);
            addCard("Craw Wurm", player);
        }
        addCard(BAUBLE, opponent);
        addCardToZone("Ponder", opponent, ZoneType.Hand);
        var hand = addCardToZone(DELUGE, caster, ZoneType.Hand);
        addCards("Swamp", window.get("swamps").getAsInt(), caster);
        Card response = null;
        Card late = null;
        if (temporal) {
            addCard("Darksteel Gargoyle", opponent);
            addCards("Plains", 2, opponent);
            response = addCardToZone("Raise the Alarm", opponent, ZoneType.Hand);
            late = addCardToZone("Ornithopter", caster, ZoneType.Hand);
        } else if (countered) {
            addCards("Island", 2, opponent);
            response = addCardToZone("Counterspell", opponent, ZoneType.Hand);
        }
        settle(game);
        game.getPhaseHandler().setPriority(caster);
        var printed = hand.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        var initial = new JsonObject();
        initial.addProperty("mana_value", hand.getCMC());
        initial.addProperty("sorcery", hand.isSorcery());
        initial.addProperty("black", hand.isBlack());
        assertEquals(printed.canPlay(), !offTurn);
        if (offTurn) {
            initial.add("x_maximum", JsonNull.INSTANCE);
        } else {
            initial.addProperty("x_maximum", printed.getPayCosts().getMaxForNonManaX(printed, caster, false));
        }
        printed.setXManaCostPaid(x);
        var payable = printed.canPlay() && ComputerUtilCost.canPayCost(printed, caster, false);
        assertEquals(payable, !offTurn && !name.equals("short-mana"));
        initial.addProperty("mana_payable", payable);
        initial.add("state", board(game, caster, opponent));
        var result = new JsonObject();
        result.add("initial", initial);
        if (payable) {
            var spell = cast(game, caster, printed, x, null);
            var stackStamp = spell.getHostCard().getGameTimestamp();
            assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
            assertFalse(caster.getCardsIn(ZoneType.Hand).contains(hand));
            var announced = new JsonObject();
            announced.addProperty("mana_value", spell.getHostCard().getCMC());
            announced.addProperty("mana_paid", spell.getPayingMana().size());
            announced.addProperty("x", spell.getXManaCostPaid());
            announced.addProperty("targets", spell.getTargets().size());
            announced.add("state", board(game, caster, opponent));
            result.add("cast", announced);
            if (response != null) {
                cast(game, opponent, response.getFirstSpellAbility(), null, countered ? spell : null);
                assertEquals(game.getStack().size(), 2);
                resolve(game);
                if (temporal) {
                    assertSame(game.getStack().peekAbility(), spell);
                    result.add("before_resolution", board(game, caster, opponent));
                }
            }
            if (!countered) resolve(game);
            var grave = game.getCardState(hand);
            assertTrue(grave.isInZone(ZoneType.Graveyard));
            assertNotEquals(grave.getGameTimestamp(), stackStamp);
        } else {
            assertTrue(hand.isInZone(ZoneType.Hand));
        }
        result.add("resolved", board(game, caster, opponent));
        if (temporal) {
            cast(game, caster, late.getFirstSpellAbility(), null, null);
            resolve(game);
            result.add("later", board(game, caster, opponent));
            game.getPhaseHandler().endTurnByEffect();
            settle(game);
            result.add("cleanup", board(game, caster, opponent));
        }
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                name + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
