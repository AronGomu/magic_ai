package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.card.CardStateName;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.keyword.Keyword;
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

public class MagicAiRoughTumbleTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String CARD = "Rough // Tumble";

    @DataProvider
    public Object[][] windows() throws Exception {
        var input = Path.of(System.getProperty("magicai.rough-tumble.input"));
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(input)).getAsJsonArray().forEach(window -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {window.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static JsonObject publicState(Player caster, Player opponent) {
        var seats = List.of(caster, opponent);
        var result = new JsonObject();
        for (var zone : List.of(ZoneType.Battlefield, ZoneType.Graveyard, ZoneType.Exile)) {
            result.add(zone.name().toLowerCase(Locale.ROOT), JSON.toJsonTree(seats.stream()
                    .map(p -> p.getCardsIn(zone).stream()
                            .filter(c -> c.getOwner().getId() == p.getId())
                            .map(Card::getName).sorted().toList()).toList()));
        }
        result.add("life", JSON.toJsonTree(seats.stream().map(Player::getLife).toList()));
        result.add("marked", JSON.toJsonTree(seats.stream().map(p -> {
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

    private static SpellAbility cast(Game game, Player actor, SpellAbility ability, Consumer<SpellAbility> targets) {
        game.getPhaseHandler().setPriority(actor);
        ability.setActivatingPlayer(actor);
        assertTrue(ability.canPlay(), ability.getDescription());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, targets), ability.getDescription());
        settle(game);
        var stacked = game.getStack().peekAbility();
        assertTrue(stacked.isSpell());
        assertEquals(stacked.getHostCard().getId(), ability.getHostCard().getId());
        return stacked;
    }

    private static JsonObject identity(Card card) {
        var result = new JsonObject();
        assertTrue(card.getType().isSorcery());
        assertFalse(card.getType().isInstant());
        assertTrue(card.isRed());
        assertFalse(card.isBlue() || card.isWhite() || card.isBlack() || card.isGreen());
        result.addProperty("name", card.getName());
        result.addProperty("mana_value", card.getCMC());
        return result;
    }

    @Test(dataProvider = "windows")
    public void splitSweep(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        caster.setLife(20, null);
        opponent.setLife(20, null);
        String name = window.get("name").getAsString();
        String half = window.get("half").getAsString();
        boolean rough = half.equals("Rough");
        var hand = addCardToZone(CARD, caster, ZoneType.Hand);
        addCardToZone("Lightning Bolt", opponent, ZoneType.Hand);
        addCardToZone("Swamp", caster, ZoneType.Library);
        addCardToZone("Plains", opponent, ZoneType.Library);
        addCard("Mountain", caster);
        addCards("Island", rough ? 1 : 5, caster);
        window.getAsJsonArray("caster_battlefield").forEach(card -> addCard(card.getAsString(), caster));
        window.getAsJsonArray("opponent_battlefield").forEach(card -> addCard(card.getAsString(), opponent));
        var reply = window.getAsJsonObject("response");
        Card response = null;
        if (reply != null) {
            response = addCardToZone(reply.get("card").getAsString(), opponent, ZoneType.Hand);
            addCards("Island", reply.get("mana").getAsInt(), opponent);
        }
        settle(game);
        assertTrue(hand.isSplitCard());
        var result = new JsonObject();
        var before = identity(hand);
        before.addProperty("count", caster.getCardsIn(ZoneType.Hand).size());
        result.add("hand", before);
        var chosen = hand.getState(rough ? CardStateName.LeftSplit : CardStateName.RightSplit).getFirstSpellAbility();
        var spell = cast(game, caster, chosen, null);
        assertEquals(game.getStack().size(), 1);
        assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
        assertTrue(caster.getCardsIn(ZoneType.Hand).isEmpty());
        long onStackStamp = spell.getHostCard().getGameTimestamp();
        var castState = identity(spell.getHostCard());
        castState.addProperty("targets", spell.getTargets().size());
        castState.addProperty("mana_paid", spell.getPayingMana().size());
        result.add("cast", castState);

        if (response != null) {
            boolean counters = response.getName().equals("Counterspell");
            String targetName = reply.get("target").getAsString();
            if (counters) {
                cast(game, opponent, response.getFirstSpellAbility(), played -> {
                    assertTrue(played.canTargetSpellAbility(spell));
                    played.getTargets().add(spell);
                });
                resolve(game);
                assertTrue(game.getStack().isEmpty());
            } else {
                var target = caster.getCardsIn(ZoneType.Battlefield).stream()
                        .filter(card -> card.getName().equals(targetName)).findFirst().orElseThrow();
                cast(game, opponent, response.getFirstSpellAbility(), played -> played.getTargets().add(target));
                resolve(game);
                assertEquals(game.getStack().size(), 1);
                assertEquals(game.getStack().peekAbility(), spell);
                result.addProperty("after_response_flying", game.getCardState(target).hasKeyword(Keyword.FLYING));
            }
        }
        if (!game.getStack().isEmpty()) resolve(game);
        if (name.equals("rough-simultaneous")) {
            var damage = new JsonObject();
            damage.addProperty("death_triggers", game.getStack().size());
            damage.add("public", publicState(caster, opponent));
            result.add("after_damage", damage);
            for (int i = 0; i < 2; i++) {
                var trigger = game.getStack().peekAbility();
                assertTrue(trigger.isTrigger());
                assertEquals(trigger.getHostCard().getName(), "Zulaport Cutthroat");
                assertEquals(trigger.getActivatingPlayer(), opponent);
                resolve(game);
            }
        }
        assertTrue(game.getStack().isEmpty());
        var departed = game.getCardState(hand);
        assertTrue(departed.isInZone(name.equals("tumble-exiled") ? ZoneType.Exile : ZoneType.Graveyard));
        assertNotEquals(departed.getGameTimestamp(), onStackStamp);
        result.add("departed", identity(departed));
        result.add("final", publicState(caster, opponent));
        Files.writeString(Path.of(System.getProperty("magicai.rough-tumble.output"),
                name + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
