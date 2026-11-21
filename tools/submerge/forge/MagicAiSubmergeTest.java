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
import java.util.HashSet;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiSubmergeTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String SUBMERGE = "Submerge";
    private static final String BEARS = "Grizzly Bears";
    private static final String WURM = "Craw Wurm";
    private static final String INVOKE = "Invoke the Winds";
    private static final String BOLT = "Lightning Bolt";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var path = Path.of(System.getProperty("magicai.submerge.input"));
        JsonParser.parseString(Files.readString(path)).getAsJsonArray().forEach(window -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {window.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static boolean flag(JsonObject window, String key) {
        return window.has(key) && window.get(key).getAsBoolean();
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility cast(Game game, Player caster, SpellAbility spell, Card target) {
        game.getPhaseHandler().setPriority(caster);
        spell.setActivatingPlayer(caster);
        assertTrue(spell.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, spell, chosen -> {
            assertTrue(chosen.canTarget(target));
            chosen.getTargets().add(target);
        }));
        settle(game);
        var stacked = game.getStack().peekAbility();
        assertEquals(stacked.getHostCard().getId(), spell.getHostCard().getId());
        return stacked;
    }

    private static JsonObject board(Game game, Player caster, Player opponent) {
        var players = List.of(caster, opponent);
        var state = new JsonObject();
        state.add("creatures", JSON.toJsonTree(players.stream().map(p -> p.getCardsIn(ZoneType.Battlefield)
                .stream().filter(Card::isCreature).map(Card::getName).sorted().toList()).toList()));
        state.add("graveyard", JSON.toJsonTree(players.stream().map(p -> p.getCardsIn(ZoneType.Graveyard)
                .stream().map(Card::getName).sorted().toList()).toList()));
        state.add("library_sizes", JSON.toJsonTree(players.stream().map(p -> p.getCardsIn(ZoneType.Library)
                .size()).toList()));
        state.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).toList()));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    @Test(dataProvider = "windows")
    public void submerge(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, flag(window, "off_turn") ? opponent : caster);
        caster.setLife(20, null);
        opponent.setLife(20, null);
        var hand = addCardToZone(SUBMERGE, caster, ZoneType.Hand);
        addCardToZone(BOLT, opponent, ZoneType.Hand);
        addCardToZone("Swamp", caster, ZoneType.Library);
        addCardToZone("Plains", opponent, ZoneType.Library);
        window.getAsJsonArray("caster_lands").forEach(land -> addCard(land.getAsString(), caster));
        window.getAsJsonArray("opponent_lands").forEach(land -> addCard(land.getAsString(), opponent));
        var wurm = addCard(WURM, caster);
        var bears = addCard(BEARS, opponent);
        settle(game);
        if (flag(window, "gain_control")) {
            var invoke = addCardToZone(INVOKE, caster, ZoneType.Hand);
            cast(game, caster, invoke.getFirstSpellAbility(), bears);
            resolve(game);
            bears = game.getCardState(bears);
            assertSame(bears.getController(), caster);
            assertSame(bears.getOwner(), opponent);
        }

        var target = window.get("target").getAsString().equals(WURM) ? wurm : bears;
        var printed = hand.getFirstSpellAbility();
        game.getPhaseHandler().setPriority(caster);
        printed.setActivatingPlayer(caster);
        var alternatives = GameActionUtil.getAlternativeCosts(printed, caster, true);
        assertEquals(alternatives.size(), window.get("alternative").getAsBoolean() ? 1 : 0);
        var result = new JsonObject();
        var initial = new JsonObject();
        initial.addProperty("mana_value", hand.getCMC());
        initial.addProperty("alternative", !alternatives.isEmpty());
        initial.add("targets", JSON.toJsonTree(printed.getTargetRestrictions().getAllCandidates(printed)
                .stream().map(entity -> ((Card) entity).getName()).sorted().toList()));
        result.add("initial", initial);

        var payment = window.get("payment").getAsString();
        if (payment.equals("blocked")) {
            assertFalse(ComputerUtilCost.canPayCost(printed, caster, false));
            assertTrue(hand.isInZone(ZoneType.Hand));
        } else {
            long targetStamp = target.getGameTimestamp();
            var selected = payment.equals("alternative") ? alternatives.get(0) : printed;
            var stacked = cast(game, caster, selected, target);
            assertTrue(stacked.getHostCard().isInZone(ZoneType.Stack));
            assertFalse(caster.getCardsIn(ZoneType.Hand).contains(hand));
            var actualTarget = stacked.getTargets().getTargetCards().getFirst();
            assertTrue(actualTarget.equalsWithGameTimestamp(target));
            var cast = new JsonObject();
            cast.addProperty("target", actualTarget.getName());
            cast.addProperty("target_controller", actualTarget.getController() == caster ? "caster" : "opponent");
            cast.addProperty("mana_value", stacked.getHostCard().getCMC());
            cast.addProperty("mana_paid", stacked.getPayingMana().size());
            cast.addProperty("alternative", selected != printed);
            cast.addProperty("stack_size", game.getStack().size());
            result.add("cast", cast);

            if (flag(window, "bolt_response")) {
                var bolt = opponent.getCardsIn(ZoneType.Hand).getFirst();
                cast(game, opponent, bolt.getFirstSpellAbility(), target);
                assertEquals(game.getStack().size(), 2);
                resolve(game);
                assertEquals(game.getStack().peekAbility(), stacked);
                assertTrue(game.getCardState(target).isInZone(ZoneType.Graveyard));
                result.add("after_response", board(game, caster, opponent));
            }
            resolve(game);
            assertTrue(game.getCardState(hand).isInZone(ZoneType.Graveyard));
            var moved = game.getCardState(target);
            assertNotEquals(moved.getGameTimestamp(), targetStamp);
            if (!flag(window, "bolt_response")) {
                assertTrue(moved.isInZone(ZoneType.Library));
                assertTrue(moved.equalsWithGameTimestamp(moved.getOwner().getCardsIn(ZoneType.Library).getFirst()));
            }
        }
        result.add("final", board(game, caster, opponent));
        result.add("library_top", JSON.toJsonTree(List.of(caster, opponent).stream().map(p ->
                p.getCardsIn(ZoneType.Library).getFirst().getName()).toList()));
        Files.writeString(Path.of(System.getProperty("magicai.submerge.output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
