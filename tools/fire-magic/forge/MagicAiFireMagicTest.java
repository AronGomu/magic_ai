package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.ability.effects.CharmEffect;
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
import java.util.Locale;
import java.util.TreeMap;
import java.util.function.Consumer;

import static org.testng.Assert.*;

public class MagicAiFireMagicTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String FIRE_MAGIC = "Fire Magic";
    private static final String TWINCAST = "Twincast";

    @DataProvider
    public Object[][] windows() throws Exception {
        var input = Path.of(System.getProperty("magicai.fire-magic.input"));
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(input)).getAsJsonArray().forEach(window -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {window.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static JsonObject publicState(Player caster, Player opponent) {
        var players = List.of(caster, opponent);
        var result = new JsonObject();
        for (var zone : List.of(ZoneType.Battlefield, ZoneType.Graveyard, ZoneType.Exile)) {
            result.add(zone.name().toLowerCase(Locale.ROOT), JSON.toJsonTree(players.stream()
                    .map(p -> p.getCardsIn(zone).stream()
                            .filter(c -> c.getOwner().getId() == p.getId())
                            .map(Card::getName).sorted().toList()).toList()));
        }
        result.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).toList()));
        result.add("marked", JSON.toJsonTree(players.stream().map(p -> {
            var marked = new TreeMap<String, Integer>();
            for (Card card : p.getCardsIn(ZoneType.Battlefield)) {
                if (card.getDamage() > 0) marked.put(card.getName(), card.getDamage());
            }
            return marked;
        }).toList()));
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

    private static SpellAbility cast(Game game, Player actor, Card card,
                                     Consumer<SpellAbility> modes, Consumer<SpellAbility> targets) {
        game.getPhaseHandler().setPriority(actor);
        var ability = card.getFirstSpellAbility();
        ability.setActivatingPlayer(actor);
        assertTrue(ability.canPlay());
        modes.accept(ability);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, targets));
        settle(game);
        var stacked = game.getStack().peekAbility();
        assertTrue(stacked.isSpell());
        assertEquals(stacked.getHostCard().getId(), card.getId());
        return stacked;
    }

    private static JsonObject spellState(SpellAbility spell) {
        var mode = spell.getSubAbility();
        assertNotNull(mode);
        assertNull(mode.getSubAbility());
        var result = new JsonObject();
        result.addProperty("mode", mode.getParam("PrecostDesc"));
        result.addProperty("targets", spell.getTargets().size() + mode.getTargets().size());
        result.addProperty("mana_value", spell.getHostCard().getCMC());
        return result;
    }

    @Test(dataProvider = "windows")
    public void fireMagic(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        caster.setLife(20, null);
        opponent.setLife(20, null);
        var hand = addCardToZone(FIRE_MAGIC, caster, ZoneType.Hand);
        addCardToZone("Lightning Bolt", opponent, ZoneType.Hand);
        addCardToZone("Swamp", caster, ZoneType.Library);
        addCardToZone("Plains", opponent, ZoneType.Library);
        addCards("Mountain", window.get("mountains").getAsInt(), caster);
        addCard("Forest", opponent);
        window.getAsJsonArray("caster_battlefield").forEach(card -> addCard(card.getAsString(), caster));
        window.getAsJsonArray("opponent_battlefield").forEach(card -> addCard(card.getAsString(), opponent));
        Card twincast = null;
        if (window.has("twincast") && window.get("twincast").getAsBoolean()) {
            twincast = addCardToZone(TWINCAST, opponent, ZoneType.Hand);
            addCards("Island", 2, opponent);
        }
        settle(game);
        assertTrue(hand.isInZone(ZoneType.Hand));
        assertEquals(hand.getCMC(), 1);
        var spell = cast(game, caster, hand, ability -> {
            var options = CharmEffect.makePossibleOptions(ability);
            assertEquals(options.size(), 3);
            ability.setChosenList(new ArrayList<>(List.of(options.get(window.get("mode").getAsInt()))));
        }, ability -> {});
        assertEquals(game.getStack().size(), 1);
        assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
        assertFalse(caster.getCardsIn(ZoneType.Hand).contains(hand));
        var result = new JsonObject();
        var cast = spellState(spell);
        cast.addProperty("mana_paid", spell.getPayingMana().size());
        cast.add("public", publicState(caster, opponent));
        result.add("cast", cast);

        if (twincast != null) {
            cast(game, opponent, twincast, ability -> {}, ability -> {
                assertTrue(ability.canTargetSpellAbility(spell));
                ability.getTargets().add(spell);
            });
            assertEquals(game.getStack().size(), 2);
            resolve(game);
            assertEquals(game.getStack().size(), 2);
            var copy = game.getStack().peekAbility();
            assertTrue(copy.isCopied());
            assertEquals(copy.getActivatingPlayer(), opponent);
            assertNotEquals(copy.getHostCard().getId(), spell.getHostCard().getId());
            var projection = spellState(copy);
            projection.addProperty("controller", "Opponent");
            result.add("copy", projection);
            resolve(game);
            assertEquals(game.getStack().size(), 1);
            assertEquals(game.getStack().peekAbility(), spell);
            result.add("after_copy", publicState(caster, opponent));
        }
        resolve(game);
        assertTrue(game.getStack().isEmpty());
        var resolved = game.getCardState(hand);
        assertTrue(resolved.isInZone(ZoneType.Graveyard) || resolved.isInZone(ZoneType.Exile));
        assertEquals(resolved.getCMC(), 1);
        assertNotEquals(resolved.getGameTimestamp(), spell.getHostCard().getGameTimestamp());
        result.add("final", publicState(caster, opponent));
        Files.writeString(Path.of(System.getProperty("magicai.fire-magic.output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
