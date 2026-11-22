package forge.ai.simulation;

import com.google.common.eventbus.Subscribe;
import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.event.GameEventCardTapped;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.trigger.WrappedAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

import static org.testng.Assert.*;

/** Plays the printed abilities using Forge's native payment and stack APIs. */
public class MagicAiNihilSpellbombTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.spellbomb.";
    private static final String CARD = "Nihil Spellbomb";

    @DataProvider public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var input = Files.readString(Path.of(System.getProperty(IO + "input")));
        JsonParser.parseString(input).getAsJsonArray().forEach(window -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[]{window.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    public static final class TapTrace {
        private final int source;
        private int count;

        TapTrace(int source) { this.source = source; }

        @Subscribe public void tapped(GameEventCardTapped event) {
            if (event.tapped() && event.card().getId() == source) count++;
        }
    }

    private static boolean flag(JsonObject row, String key) {
        return row.has(key) && row.get(key).getAsBoolean();
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void play(Player player, SpellAbility ability, GameEntity target) {
        var game = player.getGame();
        game.getPhaseHandler().setPriority(player);
        ability.setActivatingPlayer(player);
        assertTrue(ability.canPlay(), ability.toString());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability, sa -> {
            assertTrue(sa.canTarget(target));
            sa.getTargets().add(target);
        }));
        settle(game);
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static JsonObject state(Player a, Player b) {
        var row = new JsonObject();
        var labels = new ArrayList<String>();
        for (var instance : a.getGame().getStack()) {
            var ability = instance.getSpellAbility();
            assertEquals(ability.getActivatingPlayer(), a);
            assertEquals(ability.getHostCard().getName(), CARD);
            if (ability.isTrigger()) {
                assertFalse(ability.usesTargeting());
                labels.add("Draw");
            } else {
                assertEquals(ability.getApi(), ApiType.ChangeZoneAll);
                labels.add(ability.getTargets().getFirstTargetedPlayer() == a ? "ExileSelf" : "ExileOpponent");
            }
        }
        var players = List.of(a, b);
        row.add("stack_top_first", JSON.toJsonTree(labels));
        for (var zone : List.of(ZoneType.Graveyard, ZoneType.Exile)) {
            row.add(zone == ZoneType.Graveyard ? "graveyards" : "exile", JSON.toJsonTree(players.stream()
                    .map(p -> p.getCardsIn(zone).stream().filter(c -> c.getOwner() == p)
                            .map(Card::getName).sorted().toList()).toList()));
        }
        row.add("hand_sizes", JSON.toJsonTree(players.stream().map(p -> p.getCardsIn(ZoneType.Hand).size()).toList()));
        row.add("library_sizes", JSON.toJsonTree(players.stream().map(p -> p.getCardsIn(ZoneType.Library).size()).toList()));
        row.addProperty("swamp_tapped", a.getCardsIn(ZoneType.Battlefield).stream()
                .anyMatch(card -> card.getName().equals("Swamp") && card.isTapped()));
        return row;
    }

    @Test(dataProvider = "windows")
    public void spellbomb(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a);
        a.setLife(20, null);
        b.setLife(20, null);
        var source = addCard(CARD, a);
        addCardToZone("Forest", a, ZoneType.Library);
        addCardToZone("Island", b, ZoneType.Library);
        addCardToZone("Mountain", a, ZoneType.Hand);
        addCardToZone("Swamp", b, ZoneType.Hand);
        addCardToZone("Brainstorm", a, ZoneType.Graveyard);
        if (!flag(window, "empty_opponent")) {
            addCardToZone("Ponder", b, ZoneType.Graveyard);
            addCardToZone("Grizzly Bears", b, ZoneType.Graveyard);
        }
        var payment = window.get("payment").getAsString();
        if (payment.equals("Pay") || payment.equals("Decline")) addCard("Swamp", a);
        if (flag(window, "leyline")) addCard("Leyline of the Void", b);
        boolean destroy = window.get("move").getAsString().equals("Destroy");
        var removal = destroy ? addCardToZone("Disenchant", b, ZoneType.Hand) : null;
        if (destroy) addCards("Plains", 2, b);
        settle(game);

        var decisions = new ArrayList<Boolean>();
        a.dangerouslySetController(new PlayerControllerAi(game, a, a.getLobbyPlayer()) {
            @Override public boolean confirmTrigger(WrappedAbility trigger) {
                assertEquals(trigger.getHostCard().getId(), source.getId());
                assertEquals(trigger.getActivatingPlayer(), a);
                assertEquals(trigger.getWrappedAbility().getApi(), ApiType.Draw);
                boolean pay = payment.equals("Pay");
                decisions.add(pay);
                return pay;
            }
        });
        var taps = new TapTrace(source.getId());
        game.subscribeToEvents(taps);
        var trace = new JsonObject();
        trace.add("before", state(a, b));
        long battlefieldStamp = source.getGameTimestamp();
        Player target = null;
        if (destroy) {
            var spell = removal.getFirstSpellAbility();
            play(b, spell, source);
            assertTrue(game.getStack().peekAbility().isSpell());
            resolve(game);
        } else {
            var ability = source.getSpellAbilities().stream()
                    .filter(sa -> sa.getApi() == ApiType.ChangeZoneAll).findFirst().orElseThrow();
            ability.setActivatingPlayer(a);
            assertTrue(ability.canTarget(a));
            assertTrue(ability.canTarget(b));
            target = window.get("target").getAsString().equals("Activator") ? a : b;
            play(a, ability, target);
        }
        assertEquals(taps.count, destroy ? 0 : 1);
        var paidZone = flag(window, "leyline") ? ZoneType.Exile : ZoneType.Graveyard;
        var moved = game.getCardState(source);
        assertTrue(moved.isInZone(paidZone));
        assertNotEquals(moved.getGameTimestamp(), battlefieldStamp);
        assertTrue(decisions.isEmpty());
        boolean trigger = !payment.equals("None");
        assertEquals(game.getStack().size(), (destroy ? 0 : 1) + (trigger ? 1 : 0));
        trace.add("queued", state(a, b));
        if (trigger) {
            assertTrue(game.getStack().peekAbility().isTrigger());
            resolve(game);
            assertEquals(decisions, List.of(payment.equals("Pay")));
            assertEquals(a.getCardsIn(ZoneType.Hand).stream().filter(c -> c.getName().equals("Forest")).count(),
                    payment.equals("Pay") ? 1L : 0L);
            trace.add("after_payment", state(a, b));
        }
        if (target != null) {
            var ability = game.getStack().peekAbility();
            assertEquals(ability.getTargets().getFirstTargetedPlayer(), target);
            assertEquals(ability.getPayingMana().size(), 0);
            var affected = target.getCardsIn(ZoneType.Graveyard).stream().toList();
            resolve(game);
            for (Card card : affected) {
                var exiled = game.getCardState(card);
                assertTrue(exiled.isInZone(ZoneType.Exile));
                assertNotEquals(exiled.getGameTimestamp(), card.getGameTimestamp());
            }
        }
        assertTrue(game.getStack().isEmpty());
        trace.add("final", state(a, b));
        String name = window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty(IO + "output"), name), JSON.toJson(trace));
    }
}
