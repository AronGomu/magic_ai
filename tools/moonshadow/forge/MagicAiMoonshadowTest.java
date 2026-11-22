package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardCollectionView;
import forge.game.card.CounterType;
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

/** Headless comparison using Forge's printed card scripts, payments and stack. */
public class MagicAiMoonshadowTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String MOON = "Moonshadow";
    private static final String IO = "magicai.moonshadow.";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(window -> {
                    for (int seat = 0; seat < 2; seat++) rows.add(new Object[]{window.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static Card card(Player player, ZoneType zone, String name) {
        return player.getCardsIn(zone).stream().filter(c -> c.getName().equals(name)).findFirst().orElseThrow();
    }

    private static int counters(Card moon) {
        return moon.getCounters(CounterType.getType("M1M1"));
    }

    private static void tap(Player player, String name) {
        var land = player.getCardsIn(ZoneType.Battlefield).stream()
                .filter(c -> c.getName().equals(name) && !c.isTapped()).findFirst().orElseThrow();
        var ability = land.getManaAbilities().getFirst().copy(player);
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.playNoStack(player, ability, player.getGame(), false));
        assertTrue(land.isTapped());
    }

    private static SpellAbility cast(Player player, String name, GameEntity target) {
        var game = player.getGame();
        var hand = card(player, ZoneType.Hand, name);
        var spell = hand.getFirstSpellAbility();
        game.getPhaseHandler().setPriority(player);
        spell.setActivatingPlayer(player);
        assertTrue(spell.canPlay(), name);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, spell, announced -> {
            if (target != null) {
                assertTrue(announced.canTarget(target));
                announced.getTargets().add(target);
            }
        }), name);
        settle(game);
        assertEquals(game.getStack().size(), 1);
        var stacked = game.getStack().peekAbility();
        assertSame(stacked.getActivatingPlayer(), player);
        assertTrue(stacked.isSpell());
        assertEquals(stacked.getHostCard().getId(), hand.getId());
        assertTrue(stacked.getHostCard().isInZone(ZoneType.Stack));
        assertEquals(stacked.getTargets().size(), target == null ? 0 : 1);
        return stacked;
    }

    private static JsonObject state(Player a, Player b, Card moon) {
        var game = a.getGame();
        assertTrue(game.getStack().isEmpty());
        var players = List.of(a, b);
        var row = new JsonObject();
        row.addProperty("counters", counters(moon));
        row.add("stats", JSON.toJsonTree(List.of(moon.getNetPower(), moon.getNetToughness())));
        row.addProperty("menace", moon.hasKeyword("Menace"));
        row.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).toList()));
        row.add("library_sizes", JSON.toJsonTree(players.stream()
                .map(player -> player.getCardsIn(ZoneType.Library).size()).toList()));
        row.add("graveyards", JSON.toJsonTree(players.stream().map(player -> player.getCardsIn(ZoneType.Graveyard)
                .stream().map(Card::getName).sorted().toList()).toList()));
        row.add("exile", JSON.toJsonTree(players.stream().map(player -> game.getCardsIn(ZoneType.Exile)
                .stream().filter(c -> c.getOwner() == player).map(Card::getName).sorted().toList()).toList()));
        return row;
    }

    @Test(dataProvider = "windows")
    public void moonshadow(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a);
        a.setLife(20, null);
        b.setLife(20, null);
        a.dangerouslySetController(new PlayerControllerAi(game, a, a.getLobbyPlayer()) {
            @Override
            public CardCollection chooseCardsToDiscardFrom(Player owner, SpellAbility spell,
                    CardCollection valid, int min, int max, CardCollectionView visible) {
                assertSame(owner, a);
                assertEquals(spell.getHostCard().getName(), "Thoughtseize");
                assertEquals(min, 1);
                assertEquals(max, 1);
                assertEquals(valid.size(), 1);
                assertEquals(valid.getFirst().getName(), "Delver of Secrets");
                return new CardCollection(valid.getFirst());
            }
        });
        window.getAsJsonArray("caster_battlefield").forEach(name -> addCard(name.getAsString(), a));
        window.getAsJsonArray("opponent_battlefield").forEach(name -> addCard(name.getAsString(), b));
        window.getAsJsonArray("library").forEach(name -> addCardToZone(name.getAsString(), a, ZoneType.Library));
        addCardToZone("Island", a, ZoneType.Library);
        addCardToZone("Forest", b, ZoneType.Library);
        addCardToZone("Ponder", b, ZoneType.Hand);
        var initial = addCardToZone(MOON, a, ZoneType.Hand);
        var events = window.getAsJsonArray("events");
        events.forEach(event -> {
            var step = event.getAsJsonObject();
            addCardToZone(step.get("spell").getAsString(), a, ZoneType.Hand);
            if (step.has("discard")) addCardToZone(step.get("discard").getAsString(), a, ZoneType.Hand);
        });
        settle(game);

        tap(a, "Swamp");
        var spell = cast(a, MOON, null);
        var stacked = spell.getHostCard();
        var stackStamp = stacked.getGameTimestamp();
        assertFalse(a.getCardsIn(ZoneType.Hand).contains(initial));
        assertEquals(counters(stacked), 0);
        assertTrue(stacked.getColor().hasBlack() && stacked.getColor().isMonoColor());
        assertEquals(spell.getPayingMana().size(), 1);
        var cast = new JsonObject();
        cast.add("types", JSON.toJsonTree(stacked.getType().getCoreTypes().stream().map(Enum::name).sorted().toList()));
        cast.add("subtypes", JSON.toJsonTree(stacked.getType().getSubtypes().stream().sorted().toList()));
        cast.add("colors", JSON.toJsonTree(List.of("Black")));
        cast.add("stats", JSON.toJsonTree(List.of(stacked.getNetPower(), stacked.getNetToughness())));
        cast.addProperty("mana_value", stacked.getCMC());
        cast.addProperty("black_paid", spell.getPayingMana().stream().filter(m -> m.getColor() == MagicColor.BLACK).count());
        cast.addProperty("targets", spell.getTargets().size());
        resolve(game);
        var moon = card(a, ZoneType.Battlefield, MOON);
        assertNotEquals(moon.getGameTimestamp(), stackStamp);
        assertEquals(counters(moon), 6);
        var result = new JsonObject();
        result.add("cast", cast);
        result.add("entered", state(a, b, moon));
        var eventResults = new JsonObject();
        result.add("events", eventResults);

        for (var event : events) {
            var step = event.getAsJsonObject();
            var label = step.get("name").getAsString();
            step.getAsJsonArray("lands").forEach(land -> tap(a, land.getAsString()));
            GameEntity target = null;
            if (step.has("target")) {
                target = card(step.has("target_opponent") ? b : a, ZoneType.Battlefield, step.get("target").getAsString());
            } else if (step.has("target_self")) {
                target = a;
            }
            cast(a, step.get("spell").getAsString(), target);
            resolve(game);
            var waves = new JsonArray();
            for (var expected : step.getAsJsonArray("waves")) {
                var sources = new ArrayList<String>();
                for (var item : game.getStack()) {
                    var trigger = item.getSpellAbility();
                    assertTrue(trigger.isTrigger());
                    assertSame(trigger.getActivatingPlayer(), a);
                    assertTrue(trigger.getTargets().isEmpty());
                    sources.add(trigger.getHostCard().getName());
                }
                assertEquals(JSON.toJsonTree(sources), expected, label);
                var wave = new JsonObject();
                wave.add("sources", JSON.toJsonTree(sources));
                wave.addProperty("counters", counters(moon));
                waves.add(wave);
                for (var ignored : sources) resolve(game);
            }
            assertEquals(counters(moon), step.get("remaining").getAsInt(), label);
            var row = new JsonObject();
            row.add("waves", waves);
            row.add("settled", state(a, b, moon));
            eventResults.add(label, row);
        }
        var name = window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty(IO + "output"), name), JSON.toJson(result));
    }
}
