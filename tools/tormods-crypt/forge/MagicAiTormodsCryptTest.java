package forge.ai.simulation;

import com.google.common.eventbus.Subscribe;
import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.event.GameEventCardTapped;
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

public class MagicAiTormodsCryptTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String CRYPT = "Tormod's Crypt";
    private static final String PLATING = "Lazotep Plating";

    @DataProvider
    public Object[][] windows() throws Exception {
        var spec = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.crypt.input")))).getAsJsonObject();
        var rows = new ArrayList<Object[]>();
        spec.getAsJsonArray("windows").forEach(window -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {spec, window.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    public static final class TapTrace {
        private final int cardId;
        private final List<Integer> tapControllers = new ArrayList<>();

        TapTrace(int cardId) { this.cardId = cardId; }

        @Subscribe public void tapped(GameEventCardTapped event) {
            if (event.tapped() && event.card().getId() == cardId) {
                tapControllers.add(event.card().getController().getId());
            }
        }
    }

    private static boolean flag(JsonObject window, String key) {
        return window.has(key) && window.get(key).getAsBoolean();
    }

    private static JsonObject zones(Player a, Player b) {
        var result = new JsonObject();
        for (var zone : List.of(ZoneType.Graveyard, ZoneType.Exile)) {
            result.add(zone == ZoneType.Graveyard ? "graveyards" : "exile", JSON.toJsonTree(
                    List.of(a, b).stream().map(p -> p.getCardsIn(zone).stream()
                            .filter(c -> c.getOwner().getId() == p.getId())
                            .map(Card::getName).sorted().toList()).toList()));
        }
        return result;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static SpellAbility cast(Game game, Player actor, Card card) {
        game.getPhaseHandler().setPriority(actor);
        var spell = card.getSpellAbilities().stream().filter(SpellAbility::isSpell).findFirst().orElseThrow();
        spell.setActivatingPlayer(actor);
        assertTrue(spell.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, spell, playing -> {}));
        settle(game);
        var stacked = game.getStack().peekAbility();
        assertTrue(stacked.isSpell());
        assertEquals(stacked.getHostCard().getId(), card.getId());
        return stacked;
    }

    private static void plating(Game game, Player player, Card card, List<Card> islands) {
        game.getPhaseHandler().setPriority(player);
        for (Card island : islands) {
            var mana = island.getManaAbilities().getFirst();
            mana.setActivatingPlayer(player);
            assertTrue(ComputerUtil.playNoStack(player, mana, game, false));
        }
        var stacked = cast(game, player, card);
        assertEquals(stacked.getPayingMana().size(), 2);
        game.getStack().resolveStack();
        settle(game);
    }

    @Test(dataProvider = "windows")
    public void crypt(JsonObject spec, JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        var phase = game.getPhaseHandler();
        phase.devModeSet(PhaseType.MAIN1, a);
        a.setLife(20, null);
        b.setLife(20, null);
        var hand = addCardToZone(CRYPT, a, ZoneType.Hand);
        addCardToZone("Mountain", a, ZoneType.Hand);
        addCardToZone("Forest", b, ZoneType.Hand);
        addCardToZone("Island", a, ZoneType.Library);
        addCardToZone("Swamp", b, ZoneType.Library);
        spec.getAsJsonArray("activator_graveyard").forEach(card -> addCardToZone(card.getAsString(), a, ZoneType.Graveyard));
        if (!flag(window, "empty_opponent")) {
            spec.getAsJsonArray("opponent_graveyard").forEach(card -> addCardToZone(card.getAsString(), b, ZoneType.Graveyard));
        }
        String protect = window.has("plating") ? window.get("plating").getAsString() : "";
        var response = protect.isEmpty() ? null : addCardToZone(PLATING, b, ZoneType.Hand);
        var islands = protect.isEmpty() ? List.<Card>of() : addCards("Island", 2, b);
        if (flag(window, "leyline")) addCard("Leyline of the Void", b);
        settle(game);

        assertTrue(hand.isInZone(ZoneType.Hand));
        var spell = cast(game, a, hand);
        assertEquals(spell.getPayingMana().size(), 0);
        // Forge preserves its timestamp when a card goes onto the stack.
        assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
        assertFalse(a.getCardsIn(ZoneType.Hand).contains(hand));
        long castStamp = spell.getHostCard().getGameTimestamp();
        game.getStack().resolveStack();
        settle(game);
        var source = game.getCardState(hand);
        long battlefieldStamp = source.getGameTimestamp();
        assertNotEquals(battlefieldStamp, castStamp);
        assertEquals(source.getController().getId(), a.getId());
        assertTrue(source.isInZone(ZoneType.Battlefield));
        assertFalse(source.isTapped());
        if (protect.equals("Before")) plating(game, b, response, islands);

        phase.setPriority(a);
        var ability = source.getSpellAbilities().stream().filter(sa -> sa.getApi() == ApiType.ChangeZoneAll)
                .findFirst().orElseThrow();
        ability.setActivatingPlayer(a);
        assertTrue(ability.canPlay());
        var legal = new ArrayList<String>();
        if (ability.canTarget(a)) legal.add("Activator");
        if (ability.canTarget(b)) legal.add("Opponent");
        assertEquals(legal, protect.equals("Before") ? List.of("Activator") : List.of("Activator", "Opponent"));
        var target = window.get("target").getAsString().equals("Activator") ? a : b;
        var taps = new TapTrace(source.getId());
        game.subscribeToEvents(taps);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(a, ability, playing -> {
            assertTrue(playing.canTarget(target));
            playing.getTargets().add(target);
        }));
        settle(game);
        assertEquals(taps.tapControllers, List.of(a.getId()));
        assertEquals(game.getStack().size(), 1);
        var stacked = game.getStack().peekAbility();
        assertTrue(stacked.isAbility() && !stacked.isSpell());
        assertEquals(stacked.getHostCard().getId(), source.getId());
        assertEquals(stacked.getHostCard().getGameTimestamp(), battlefieldStamp);
        assertEquals(stacked.getTargets().getFirstTargetedPlayer().getId(), target.getId());
        var paid = game.getCardState(source);
        var paidZone = flag(window, "leyline") ? ZoneType.Exile : ZoneType.Graveyard;
        assertTrue(paid.isInZone(paidZone));
        assertNotEquals(paid.getGameTimestamp(), battlefieldStamp);
        int spent = stacked.getPayingMana().size();
        assertEquals(spent, 0);
        var activation = zones(a, b);
        activation.addProperty("source_zone", paidZone.name());
        activation.addProperty("mana_paid", spent);
        activation.addProperty("target", target == a ? "Activator" : "Opponent");

        var affected = target.getCardsIn(ZoneType.Graveyard).stream().toList();
        assertEquals(affected.isEmpty(), flag(window, "empty_opponent"));
        if (protect.equals("Response")) {
            plating(game, b, response, islands);
            assertEquals(game.getStack().size(), 1);
            assertFalse(game.getStack().peekAbility().canTarget(target));
        }
        game.getStack().resolveStack();
        settle(game);
        assertTrue(game.getStack().isEmpty());
        for (Card old : affected) {
            Card current = game.getCardState(old);
            if (protect.equals("Response")) {
                assertTrue(current.isInZone(ZoneType.Graveyard));
                assertEquals(current.getGameTimestamp(), old.getGameTimestamp());
            } else {
                assertTrue(current.isInZone(ZoneType.Exile));
                assertNotEquals(current.getGameTimestamp(), old.getGameTimestamp());
            }
        }
        var result = new JsonObject();
        result.add("legal_targets", JSON.toJsonTree(legal));
        result.add("activation", activation);
        result.add("final", zones(a, b));
        Files.writeString(Path.of(System.getProperty("magicai.crypt.output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
