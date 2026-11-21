package forge.ai.simulation;

import com.google.common.eventbus.Subscribe;
import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollectionView;
import forge.game.event.GameEventCardTapped;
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

public class MagicAiUrzasBaubleTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String BAUBLE = "Urza's Bauble";

    @DataProvider
    public Object[][] windows() throws Exception {
        var spec = JsonParser.parseString(Files.readString(Path.of(System.getProperty("magicai.urzas.input"))))
                .getAsJsonObject();
        var rows = new ArrayList<Object[]>();
        spec.getAsJsonArray("windows").forEach(window -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {spec, window.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    public static final class TapTrace {
        private final int cardId;
        private int count;

        TapTrace(int cardId) { this.cardId = cardId; }

        @Subscribe public void tapped(GameEventCardTapped event) {
            if (event.tapped() && event.card().getId() == cardId) count++;
        }
    }

    private static final class LookTrace extends PlayerControllerAi {
        private final Player target;
        private final List<String> delivery;

        LookTrace(Game game, Player viewer, Player target, List<String> delivery) {
            super(game, viewer, viewer.getLobbyPlayer());
            this.target = target;
            this.delivery = delivery;
        }

        @Override
        public void reveal(CardCollectionView cards, ZoneType zone, Player owner, String prefix, boolean suffix) {
            assertEquals(zone, ZoneType.Hand);
            assertSame(owner, target);
            assertEquals(cards.size(), 1);
            assertTrue(target.getCardsIn(ZoneType.Hand).contains(cards.getFirst()));
            delivery.add(cards.getFirst().getName());
        }
    }

    private static List<Integer> handSizes(Player a, Player b) {
        return List.of(a.getCardsIn(ZoneType.Hand).size(), b.getCardsIn(ZoneType.Hand).size());
    }

    private static List<Integer> handIds(Player player) {
        return player.getCardsIn(ZoneType.Hand).stream().map(Card::getId).sorted().toList();
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    @Test(dataProvider = "windows")
    public void bauble(JsonObject spec, JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        var targetRole = window.get("target").getAsString();
        var target = targetRole.equals("Activator") ? a : b;
        var phase = game.getPhaseHandler();
        phase.devModeSet(PhaseType.MAIN1, a);
        phase.setPriority(a);

        var hand = addCardToZone(BAUBLE, a, ZoneType.Hand);
        spec.getAsJsonArray("activator_hand").forEach(c -> addCardToZone(c.getAsString(), a, ZoneType.Hand));
        if (!window.has("empty_opponent")) {
            spec.getAsJsonArray("opponent_hand").forEach(c -> addCardToZone(c.getAsString(), b, ZoneType.Hand));
        }
        var draw = addCardToZone(spec.get("upkeep_draw").getAsString(), a, ZoneType.Library);
        addCardToZone(spec.get("opponent_draw").getAsString(), b, ZoneType.Library);
        var seenByA = new ArrayList<String>();
        var seenByB = new ArrayList<String>();
        a.dangerouslySetController(new LookTrace(game, a, target, seenByA));
        b.dangerouslySetController(new LookTrace(game, b, target, seenByB));
        settle(game);

        var spell = hand.getFirstSpellAbility();
        spell.setActivatingPlayer(a);
        assertTrue(spell.isSpell() && spell.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(a, spell, playing -> {}));
        var cast = game.getStack().peekAbility();
        assertTrue(cast.getHostCard().isInZone(ZoneType.Stack));
        assertEquals(cast.getPayingMana().size(), 0);
        long castStamp = cast.getHostCard().getGameTimestamp();
        game.getStack().resolveStack();
        settle(game);

        var source = game.getCardState(hand);
        assertTrue(source.isInZone(ZoneType.Battlefield));
        assertSame(source.getController(), a);
        assertFalse(source.isTapped());
        long sourceStamp = source.getGameTimestamp();
        assertNotEquals(sourceStamp, castStamp);
        var ability = source.getSpellAbilities().stream().filter(sa -> sa.getApi() == ApiType.Reveal)
                .findFirst().orElseThrow();
        ability.setActivatingPlayer(a);
        assertTrue(ability.canPlay());
        var legal = new ArrayList<String>();
        if (ability.canTarget(a)) legal.add("Activator");
        if (ability.canTarget(b)) legal.add("Opponent");
        var before = handSizes(a, b);
        var ids = List.of(handIds(a), handIds(b));

        var taps = new TapTrace(source.getId());
        game.subscribeToEvents(taps);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(a, ability, playing -> {
            assertTrue(playing.canTarget(target));
            playing.getTargets().add(target);
        }));
        settle(game);
        assertEquals(taps.count, 1);
        assertEquals(game.getStack().size(), 1);
        var stacked = game.getStack().peekAbility();
        assertTrue(stacked.isAbility() && !stacked.isSpell());
        assertSame(stacked.getActivatingPlayer(), a);
        assertSame(stacked.getTargets().getFirstTargetedPlayer(), target);
        assertEquals(stacked.getHostCard().getGameTimestamp(), sourceStamp);
        assertEquals(stacked.getPayingMana().size(), 0);
        var paid = game.getCardState(source);
        assertTrue(paid.isInZone(ZoneType.Graveyard));
        assertNotEquals(paid.getGameTimestamp(), sourceStamp);
        assertTrue(seenByA.isEmpty() && seenByB.isEmpty());
        assertEquals(handSizes(a, b), before);

        var result = new JsonObject();
        result.add("legal_targets", JSON.toJsonTree(legal));
        var activation = new JsonObject();
        activation.addProperty("target", targetRole);
        activation.addProperty("mana_paid", stacked.getPayingMana().size());
        activation.addProperty("source_zone", paid.getZone().getZoneType().name());
        activation.add("hand_sizes", JSON.toJsonTree(handSizes(a, b)));
        result.add("activation", activation);

        game.getStack().resolveStack();
        settle(game);
        assertTrue(game.getStack().isEmpty());
        assertEquals(List.of(handIds(a), handIds(b)), ids);
        var after = new JsonObject();
        after.add("hand_sizes", JSON.toJsonTree(handSizes(a, b)));
        result.add("after_look", after);

        assertTrue(phase.devAdvanceThroughTurnEnd(PhaseType.UPKEEP, () -> assertTrue(game.getStack().isEmpty())));
        settle(game);
        assertSame(phase.getPlayerTurn(), b);
        assertEquals(phase.getTurn(), 2);
        assertEquals(phase.getPhase(), PhaseType.UPKEEP);
        assertEquals(game.getStack().size(), 1);
        var trigger = game.getStack().peekAbility();
        assertTrue(trigger.isTrigger() && !trigger.usesTargeting());
        assertEquals(trigger.getApi(), ApiType.Draw);
        assertSame(trigger.getActivatingPlayer(), a);
        assertEquals(trigger.getHostCard().getId(), source.getId());
        assertEquals(handSizes(a, b), before);
        assertTrue(game.getCardState(draw).isInZone(ZoneType.Library));

        var upkeep = new JsonObject();
        upkeep.addProperty("turn", phase.getTurn());
        upkeep.addProperty("active", "Opponent");
        upkeep.addProperty("controller", "Activator");
        upkeep.add("hand_sizes_before", JSON.toJsonTree(handSizes(a, b)));
        game.getStack().resolveStack();
        settle(game);
        assertTrue(game.getStack().isEmpty());
        assertEquals(phase.getPhase(), PhaseType.UPKEEP);
        assertTrue(game.getCardState(draw).isInZone(ZoneType.Hand));
        assertEquals(handSizes(a, b), List.of(before.get(0) + 1, before.get(1)));
        upkeep.add("hand_sizes_after", JSON.toJsonTree(handSizes(a, b)));
        upkeep.addProperty("drawn", game.getCardState(draw).getName());
        result.add("upkeep", upkeep);

        assertTrue(phase.devAdvanceThroughTurnEnd(PhaseType.UPKEEP, () -> assertTrue(game.getStack().isEmpty())));
        settle(game);
        assertEquals(phase.getTurn(), 3);
        result.addProperty("next_upkeep_stack", game.getStack().size());
        var delivery = new JsonObject();
        delivery.add("Activator", JSON.toJsonTree(seenByA));
        delivery.add("Opponent", JSON.toJsonTree(seenByB));
        result.add("delivery", delivery);
        var name = window.get("name").getAsString() + (seat == 0 ? "-One" : "-Two");
        Files.writeString(Path.of(System.getProperty("magicai.urzas.output"), name + ".json"), result + "\n");
    }
}
