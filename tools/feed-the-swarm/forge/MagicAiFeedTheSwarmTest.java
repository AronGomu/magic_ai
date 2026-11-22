package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiFeedTheSwarmTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.swarm.";
    private static final String CARD = "Feed the Swarm";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(window -> {
                    for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {window.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    private static JsonObject checkpoint(Game game, Player caster, Player opponent, Card target, long targetStamp) {
        var current = game.getCardState(target);
        assertNotNull(current);
        var result = new JsonObject();
        result.add("life", JSON.toJsonTree(List.of(caster.getLife(), opponent.getLife())));
        result.addProperty("stack_size", game.getStack().size());
        result.addProperty("target_zone", current.getZone().getZoneType().name());
        boolean present = current.isInZone(ZoneType.Battlefield);
        result.addProperty("same_target", current.getGameTimestamp() == targetStamp);
        result.addProperty("target_tapped", present && current.isTapped());
        if (present) {
            assertSame(current.getController(), opponent);
            result.addProperty("target_mana_value", current.getCMC());
        } else {
            result.add("target_mana_value", JsonNull.INSTANCE);
        }
        return result;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    @Test(dataProvider = "windows")
    public void feedTheSwarm(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        var hand = addCardToZone(CARD, caster, ZoneType.Hand);
        var swamp = addCard("Swamp", caster);
        var plains = addCard("Plains", caster);
        window.getAsJsonArray("caster").forEach(card -> addCard(card.getAsString(), caster));
        window.getAsJsonArray("opponent").forEach(card -> addCard(card.getAsString(), opponent));
        var response = window.getAsJsonObject("response");
        Card reply = null;
        if (response != null) {
            reply = addCardToZone(response.get("card").getAsString(), opponent, ZoneType.Hand);
            response.getAsJsonArray("lands").forEach(land -> addCard(land.getAsString(), opponent));
        }
        settle(game);
        game.getPhaseHandler().setPriority(caster);

        assertTrue(hand.getType().isSorcery());
        assertTrue(hand.getColor().hasBlack());
        var printed = hand.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        var candidates = JSON.toJsonTree(game.getCardsIn(ZoneType.Battlefield).stream()
                .filter(printed::canTarget).map(Card::getName).sorted().toList());
        assertEquals(candidates, window.get("targets"));
        var target = game.getCardsIn(ZoneType.Battlefield).stream()
                .filter(card -> card.getController() == opponent && card.getName().equals(window.get("target").getAsString()))
                .findFirst().orElseThrow();
        assertEquals(target.getCMC(), window.get("mana_value").getAsInt());
        long targetStamp = target.getGameTimestamp();
        assertTrue(printed.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, printed, announced -> {
            assertEquals(announced.getMinTargets(), 1);
            assertEquals(announced.getMaxTargets(), 1);
            assertTrue(announced.canTarget(target));
            announced.getTargets().add(target);
        }));
        assertTrue(swamp.isTapped());
        assertTrue(plains.isTapped());
        var spell = game.getStack().peekAbility();
        assertEquals(spell.getActivatingPlayer(), caster);
        assertEquals(spell.getHostCard().getId(), hand.getId());
        long stackStamp = spell.getHostCard().getGameTimestamp();
        assertNotSame(spell.getHostCard(), hand);
        assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
        assertSame(spell.getTargets().getFirstTargetedCard(), target);
        assertEquals(caster.getLife(), 20);
        var result = new JsonObject();
        var cast = checkpoint(game, caster, opponent, target, targetStamp);
        cast.add("candidates", candidates);
        cast.addProperty("target", target.getName());
        cast.addProperty("spell_mana_value", spell.getHostCard().getCMC());
        cast.addProperty("mana_paid", spell.getPayingMana().size());
        cast.addProperty("black_paid", spell.getPayingMana().stream()
                .filter(unit -> unit.getColor() == MagicColor.BLACK).count());
        result.add("cast", cast);

        result.add("after_response", JsonNull.INSTANCE);
        if (reply != null) {
            game.getPhaseHandler().setPriority(opponent);
            var answer = reply.getFirstSpellAbility();
            answer.setActivatingPlayer(opponent);
            assertTrue(answer.canPlay());
            assertTrue(ComputerUtil.handlePlayingSpellAbility(opponent, answer, announced -> {
                if (response.get("targets_permanent").getAsBoolean()) {
                    assertTrue(announced.canTarget(target));
                    announced.getTargets().add(target);
                }
            }));
            assertEquals(game.getStack().size(), 2);
            game.getStack().resolveStack();
            settle(game);
            assertEquals(game.getStack().size(), 1);
            result.add("after_response", checkpoint(game, caster, opponent, target, targetStamp));
        }

        game.getStack().resolveStack();
        settle(game);
        assertTrue(game.getStack().isEmpty());
        var resolved = game.getCardState(hand);
        assertTrue(resolved.isInZone(ZoneType.Graveyard));
        assertNotEquals(resolved.getGameTimestamp(), stackStamp);
        var end = checkpoint(game, caster, opponent, target, targetStamp);
        assertEquals(end.get("target_zone"), window.get("destination"));
        assertEquals(caster.getLife(), 20 - window.get("life_loss").getAsInt());
        assertEquals(end.get("same_target").getAsBoolean(), "Battlefield".equals(window.get("destination").getAsString()));
        assertEquals(end.get("target_tapped").getAsBoolean(), "regeneration".equals(window.get("name").getAsString()));
        result.add("final", end);
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
