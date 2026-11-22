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
import forge.game.GameActionUtil;
import forge.game.card.Card;
import forge.game.card.CounterEnumType;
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
import java.util.Locale;

import static org.testng.Assert.*;

/** Announces the printed optional cost before observing the active target restriction. */
public class MagicAiBloodchiefsThirstTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.thirst.";
    private static final String CARD = "Bloodchief's Thirst";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(window -> {
                    for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {window.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    private static JsonObject publicState(Game game, Player caster, Player opponent) {
        var state = new JsonObject();
        for (var zone : List.of(ZoneType.Battlefield, ZoneType.Graveyard, ZoneType.Exile)) {
            state.add(zone.name().toLowerCase(Locale.ROOT), JSON.toJsonTree(List.of(caster, opponent).stream()
                    .map(owner -> game.getCardsIn(zone).stream().filter(card -> card.getOwner() == owner)
                            .map(Card::getName).sorted().toList()).toList()));
        }
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private void addPermanents(JsonObject window, String key, Player player) {
        window.getAsJsonArray(key).forEach(entry -> {
            var card = addCard(entry.getAsString(), player);
            if (card.getType().isPlaneswalker()) {
                card.setCounters(CounterEnumType.LOYALTY, Integer.parseInt(card.getBaseLoyalty()));
            }
        });
    }

    private static SpellAbility targetChooser(SpellAbility spell) {
        SpellAbility choice = null;
        for (SpellAbility part = spell; part != null; part = part.getSubAbility()) {
            if (part.usesTargeting() && part.getMaxTargets() > 0) {
                assertNull(choice);
                assertEquals(part.getMinTargets(), 1);
                assertEquals(part.getMaxTargets(), 1);
                choice = part;
            }
        }
        assertNotNull(choice);
        return choice;
    }

    private static SpellAbility announce(SpellAbility printed, boolean kicked) {
        var options = GameActionUtil.getOptionalCostValues(printed);
        assertEquals(options.size(), 1);
        var spell = kicked ? GameActionUtil.addOptionalCosts(printed, options) : printed;
        assertEquals(spell.isKicked(), kicked);
        return spell;
    }

    private static List<String> candidates(Game game, SpellAbility spell) {
        var chooser = targetChooser(spell);
        return game.getCardsIn(ZoneType.Battlefield).stream().filter(chooser::canTarget)
                .map(Card::getName).sorted().toList();
    }

    @Test(dataProvider = "windows")
    public void bloodchiefsThirst(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        var hand = addCardToZone(CARD, caster, ZoneType.Hand);
        var mana = List.of(addCard("Swamp", caster), addCard("Swamp", caster),
                addCard("Island", caster), addCard("Forest", caster));
        addCardToZone("Plains", caster, ZoneType.Library);
        addCardToZone("Forest", opponent, ZoneType.Library);
        addCardToZone("Ponder", opponent, ZoneType.Hand);
        addPermanents(window, "caster", caster);
        addPermanents(window, "opponent", opponent);
        Card response = null;
        if (window.has("response")) {
            response = addCardToZone(window.get("response").getAsString(), opponent, ZoneType.Hand);
            addCard("Mountain", opponent);
        }
        settle(game);
        game.getPhaseHandler().setPriority(caster);

        var result = new JsonObject();
        var initial = new JsonObject();
        initial.add("public", publicState(game, caster, opponent));
        initial.addProperty("mana_value", hand.getCMC());
        result.add("initial", initial);
        assertTrue(hand.getType().isSorcery());
        assertEquals(hand.getCMC(), 1);
        var printed = hand.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        var baseTargets = JSON.toJsonTree(candidates(game, announce(printed, false)));
        var kickedTargets = JSON.toJsonTree(candidates(game, announce(printed, true)));
        assertEquals(baseTargets, window.get("unkicked_targets"));
        assertEquals(kickedTargets, window.get("kicked_targets"));
        boolean kicked = window.get("kicked").getAsBoolean();
        var announcement = announce(printed, kicked);
        assertTrue(announcement.canPlay());

        var target = game.getCardsIn(ZoneType.Battlefield).stream()
                .filter(card -> card.getOwner() == opponent && card.getName().equals(window.get("target").getAsString()))
                .findFirst().orElseThrow();
        long targetTimestamp = target.getGameTimestamp();
        assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, announcement, announced -> {
            var choose = targetChooser(announced);
            assertTrue(choose.canTarget(target));
            choose.getTargets().add(target);
        }));
        settle(game);
        var spell = game.getStack().peekAbility();
        assertEquals(spell.getActivatingPlayer(), caster);
        assertEquals(spell.isKicked(), kicked);
        assertEquals(spell.getHostCard().getId(), hand.getId());
        assertNotSame(spell.getHostCard(), hand);
        assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
        long stackTimestamp = spell.getHostCard().getGameTimestamp();
        assertSame(targetChooser(spell).getTargets().getFirstTargetedCard(), target);
        assertEquals(mana.stream().filter(Card::isTapped).count(), kicked ? 4L : 1L);

        var cast = new JsonObject();
        cast.add("candidates", kicked ? kickedTargets : baseTargets);
        cast.addProperty("kicked", spell.isKicked());
        cast.addProperty("target", target.getName());
        cast.addProperty("mana_value", spell.getHostCard().getCMC());
        cast.addProperty("mana_paid", spell.getPayingMana().size());
        cast.addProperty("black_paid", spell.getPayingMana().stream()
                .filter(unit -> unit.getColor() == MagicColor.BLACK).count());
        cast.addProperty("stack_size", game.getStack().size());
        result.add("cast", cast);
        result.add("after_response", JsonNull.INSTANCE);
        if (response != null) {
            game.getPhaseHandler().setPriority(opponent);
            var bolt = response.getFirstSpellAbility();
            bolt.setActivatingPlayer(opponent);
            assertTrue(bolt.canPlay());
            assertTrue(ComputerUtil.handlePlayingSpellAbility(opponent, bolt, announced -> {
                assertTrue(announced.canTarget(target));
                announced.getTargets().add(target);
            }));
            assertEquals(game.getStack().size(), 2);
            game.getStack().resolveStack();
            settle(game);
            assertEquals(game.getStack().size(), 1);
            assertNotEquals(game.getCardState(target).getGameTimestamp(), targetTimestamp);
            result.add("after_response", publicState(game, caster, opponent));
        }

        game.getStack().resolveStack();
        settle(game);
        assertTrue(game.getStack().isEmpty());
        var destination = ZoneType.valueOf(window.get("destination").getAsString());
        var moved = game.getCardState(target);
        assertTrue(moved.isInZone(destination));
        assertEquals(moved.getGameTimestamp() == targetTimestamp, destination == ZoneType.Battlefield);
        var resolved = game.getCardState(hand);
        assertTrue(resolved.isInZone(ZoneType.Graveyard));
        assertNotEquals(resolved.getGameTimestamp(), stackTimestamp);
        result.add("final", publicState(game, caster, opponent));
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
