package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.ComputerUtilCost;
import forge.game.Game;
import forge.game.GameObject;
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

/** Casts the printed card and observes public checkpoints in both seats. */
public class MagicAiGlisteningDelugeTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.glistening.";
    private static final String DELUGE = "Glistening Deluge";
    private static final String PAINTER = "Painter's Servant";
    private static final String ZULAPORT = "Zulaport Cutthroat";

    @DataProvider
    public Object[][] windows() throws Exception {
        var cases = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(row -> {
                    for (int seat = 0; seat < 2; seat++) {
                        cases.add(new Object[]{row.getAsJsonObject(), seat});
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

    private static SpellAbility cast(Game game, Player player, Card card, GameObject target) {
        game.getPhaseHandler().setPriority(player);
        SpellAbility printed = card.getFirstSpellAbility();
        printed.setActivatingPlayer(player);
        assertTrue(printed.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, printed, announced -> {
            assertEquals(announced.usesTargeting(), target != null);
            if (target != null) assertTrue(announced.getTargets().add(target));
        }));
        settle(game);
        var stacked = game.getStack().peekAbility();
        assertEquals(stacked.getHostCard().getId(), card.getId());
        assertSame(stacked.getActivatingPlayer(), player);
        return stacked;
    }

    private static JsonObject board(Game game, List<Player> players) {
        var state = new JsonObject();
        state.add("creatures", JSON.toJsonTree(players.stream().map(player -> player.getCardsIn(ZoneType.Battlefield)
                .stream().filter(Card::isCreature).map(card -> (card.isToken() ? "Soldier" : card.getName())
                        + ":" + card.getNetPower() + "/" + card.getNetToughness() + "/" + card.getDamage()
                        + ":" + (card.isGreen() || card.isWhite() ? "GW" : "other"))
                .sorted().toList()).toList()));
        state.add("noncreatures", JSON.toJsonTree(players.stream().map(player -> player.getCardsIn(ZoneType.Battlefield)
                .stream().filter(card -> !card.isCreature() && !card.isLand())
                .map(Card::getName).sorted().toList()).toList()));
        state.add("graveyards", JSON.toJsonTree(players.stream().map(player -> player.getCardsIn(ZoneType.Graveyard)
                .stream().map(Card::getName).sorted().toList()).toList()));
        state.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).toList()));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    @Test(dataProvider = "windows")
    public void glisteningDeluge(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        Player caster = game.getRegisteredPlayers().get(seat);
        Player opponent = game.getRegisteredPlayers().get(1 - seat);
        var players = List.of(caster, opponent);
        String name = window.get("name").getAsString();
        boolean temporal = name.equals("temporal");
        boolean painted = name.equals("painted");
        boolean unpainted = name.equals("unpainted");
        boolean countered = name.equals("countered");
        boolean offTurn = name.equals("off-turn");
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, offTurn ? opponent : caster);
        for (int index = 0; index < players.size(); index++) {
            Player player = players.get(index);
            addCardToZone("Forest", player, ZoneType.Library);
            for (var entry : window.getAsJsonArray("battlefield").get(index).getAsJsonArray()) {
                Card card = addCard(entry.getAsString(), player);
                if (PAINTER.equals(card.getName())) card.setChosenColors(List.of("green"));
            }
        }
        window.getAsJsonArray("lands").forEach(land -> addCard(land.getAsString(), caster));
        Card hand = addCardToZone(DELUGE, caster, ZoneType.Hand);
        addCardToZone("Ponder", opponent, ZoneType.Hand);
        Card response = null;
        Card late = null;
        if (temporal) {
            addCards("Plains", 2, opponent);
            response = addCardToZone("Raise the Alarm", opponent, ZoneType.Hand);
            late = addCardToZone("Ornithopter", caster, ZoneType.Hand);
        } else if (painted) {
            addCard("Mountain", opponent);
            response = addCardToZone("Unholy Heat", opponent, ZoneType.Hand);
        } else if (unpainted) {
            addCards("Plains", 2, opponent);
            response = addCardToZone("Disenchant", opponent, ZoneType.Hand);
        } else if (countered) {
            addCards("Island", 2, opponent);
            response = addCardToZone("Counterspell", opponent, ZoneType.Hand);
        }
        settle(game);
        game.getPhaseHandler().setPriority(caster);
        var printed = hand.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        boolean payable = printed.canPlay() && ComputerUtilCost.canPayCost(printed, caster, false);
        assertEquals(payable, !offTurn && !name.equals("wrong-colors"));
        var initial = new JsonObject();
        initial.addProperty("mana_value", hand.getCMC());
        initial.addProperty("sorcery", hand.isSorcery());
        initial.addProperty("black", hand.isBlack());
        initial.addProperty("mana_payable", payable);
        initial.add("state", board(game, players));

        var result = new JsonObject();
        result.add("initial", initial);
        if (payable) {
            SpellAbility spell = cast(game, caster, hand, null);
            long stackStamp = spell.getHostCard().getGameTimestamp();
            assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
            assertFalse(caster.getCardsIn(ZoneType.Hand).contains(hand));
            var announced = new JsonObject();
            announced.addProperty("mana_value", spell.getHostCard().getCMC());
            announced.addProperty("mana_paid", spell.getPayingMana().size());
            announced.addProperty("targets", spell.getTargets().size());
            announced.add("state", board(game, players));
            result.add("cast", announced);
            if (response != null) {
                GameObject target = countered ? spell : null;
                if (painted || unpainted) target = findCardWithName(game, PAINTER);
                cast(game, opponent, response, target);
                assertEquals(game.getStack().size(), 2);
                resolve(game);
                if (!countered) {
                    assertSame(game.getStack().peekAbility(), spell);
                    result.add("before_resolution", board(game, players));
                }
            }
            if (!countered) resolve(game);
            Card grave = game.getCardState(hand);
            assertTrue(grave.isInZone(ZoneType.Graveyard));
            assertNotEquals(grave.getGameTimestamp(), stackStamp);
        } else {
            assertTrue(hand.isInZone(ZoneType.Hand));
        }
        if (temporal) {
            assertEquals(game.getStack().size(), 4);
            result.add("death_triggers", board(game, players));
            for (int i = 0; i < 4; i++) {
                var trigger = game.getStack().peekAbility();
                assertEquals(trigger.getHostCard().getName(), ZULAPORT);
                assertSame(trigger.getActivatingPlayer(), opponent);
                resolve(game);
            }
        }
        result.add("resolved", board(game, players));
        if (temporal) {
            cast(game, caster, late, null);
            resolve(game);
            result.add("later", board(game, players));
            game.getPhaseHandler().endTurnByEffect();
            settle(game);
            result.add("cleanup", board(game, players));
        }
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                name + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
