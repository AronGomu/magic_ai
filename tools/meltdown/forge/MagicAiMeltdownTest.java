package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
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
import java.util.HashSet;
import java.util.List;
import java.util.function.Consumer;

import static org.testng.Assert.*;

public class MagicAiMeltdownTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String MELTDOWN = "Meltdown";
    private static final String SERVO = "Servo Exhibition";
    private static final String TWINCAST = "Twincast";

    @DataProvider
    public Object[][] windows() throws Exception {
        var windows = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.meltdown.input")))).getAsJsonArray();
        var rows = new ArrayList<Object[]>();
        windows.forEach(window -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {window.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static boolean flag(JsonObject window, String key) {
        return window.has(key) && window.get(key).getAsBoolean();
    }

    private static JsonObject zones(Player a, Player b) {
        var result = new JsonObject();
        for (var zone : List.of(ZoneType.Battlefield, ZoneType.Graveyard, ZoneType.Exile)) {
            result.add(zone.name().toLowerCase(java.util.Locale.ROOT), JSON.toJsonTree(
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

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility cast(Game game, Player actor, Card card, Consumer<SpellAbility> announce) {
        game.getPhaseHandler().setPriority(actor);
        var spell = card.getSpellAbilities().stream().filter(SpellAbility::isSpell).findFirst().orElseThrow();
        spell.setActivatingPlayer(actor);
        assertTrue(spell.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, spell, announce));
        settle(game);
        var stacked = game.getStack().peekAbility();
        assertTrue(stacked.isSpell());
        assertEquals(stacked.getHostCard().getId(), card.getId());
        return stacked;
    }

    private static JsonObject stack(SpellAbility spell) {
        var result = new JsonObject();
        result.addProperty("x", spell.getXManaCostPaid());
        result.addProperty("targets", spell.getTargets().size());
        result.addProperty("mana_value", spell.getHostCard().getCMC());
        return result;
    }

    @Test(dataProvider = "windows")
    public void meltdown(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a);
        a.setLife(20, null);
        b.setLife(20, null);
        var hand = addCardToZone(MELTDOWN, a, ZoneType.Hand);
        addCardToZone("Lightning Bolt", b, ZoneType.Hand);
        addCardToZone("Swamp", a, ZoneType.Library);
        addCardToZone("Plains", b, ZoneType.Library);
        var mountains = window.get("mountains").getAsInt();
        addCards("Mountain", mountains, a);
        addCard("Forest", b);
        window.getAsJsonArray("caster_battlefield").forEach(card -> addCard(card.getAsString(), a));
        window.getAsJsonArray("opponent_battlefield").forEach(card -> addCard(card.getAsString(), b));
        Card twincast = null;
        if (flag(window, "twincast")) {
            twincast = addCardToZone(TWINCAST, b, ZoneType.Hand);
            addCards("Island", 2, b);
        }
        if (flag(window, "servo_exhibition")) {
            var exhibition = addCardToZone(SERVO, a, ZoneType.Hand);
            var plains = addCards("Plains", 2, a);
            settle(game);
            game.getPhaseHandler().setPriority(a);
            for (var land : plains) {
                var mana = land.getManaAbilities().getFirst();
                mana.setActivatingPlayer(a);
                assertTrue(ComputerUtil.playNoStack(a, mana, game, false));
            }
            cast(game, a, exhibition, playing -> {});
            resolve(game);
            assertEquals(a.getCardsIn(ZoneType.Battlefield).stream().filter(Card::isToken).count(), 2L);
        }
        settle(game);

        var x = window.get("x").getAsInt();
        assertTrue(hand.isInZone(ZoneType.Hand));
        assertEquals(hand.getCMC(), 1);
        var spell = cast(game, a, hand, playing -> playing.setXManaCostPaid(x));
        assertEquals(game.getStack().size(), 1);
        assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
        assertFalse(a.getCardsIn(ZoneType.Hand).contains(hand));
        var result = new JsonObject();
        var cast = stack(spell);
        cast.addProperty("mana_paid", spell.getPayingMana().size());
        cast.add("zones", zones(a, b));
        result.add("cast", cast);

        if (twincast != null) {
            cast(game, b, twincast, playing -> {
                assertTrue(playing.canTargetSpellAbility(spell));
                playing.getTargets().add(spell);
            });
            assertEquals(game.getStack().size(), 2);
            resolve(game);
            assertEquals(game.getStack().size(), 2);
            var copy = game.getStack().peekAbility();
            assertTrue(copy.isCopied());
            assertEquals(copy.getActivatingPlayer(), b);
            assertNotEquals(copy.getHostCard().getId(), spell.getHostCard().getId());
            var projection = stack(copy);
            projection.addProperty("controller", "Opponent");
            result.add("copy", projection);
            resolve(game);
            assertEquals(game.getStack().size(), 1);
            assertEquals(game.getStack().peekAbility(), spell);
            result.add("after_copy", zones(a, b));
        }
        resolve(game);
        assertTrue(game.getStack().isEmpty());
        var resolved = game.getCardState(hand);
        assertTrue(resolved.isInZone(ZoneType.Graveyard));
        assertEquals(resolved.getCMC(), 1);
        assertNotEquals(resolved.getGameTimestamp(), spell.getHostCard().getGameTimestamp());
        result.add("final", zones(a, b));
        Files.writeString(Path.of(System.getProperty("magicai.meltdown.output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
