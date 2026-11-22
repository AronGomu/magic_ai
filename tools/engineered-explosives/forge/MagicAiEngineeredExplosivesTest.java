package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.ability.ApiType;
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
import java.util.function.Consumer;

import static org.testng.Assert.*;

public class MagicAiEngineeredExplosivesTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String CARD = "Engineered Explosives";

    @DataProvider
    public Object[][] windows() throws Exception {
        var windows = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.explosives.input")))).getAsJsonArray();
        var rows = new ArrayList<Object[]>();
        windows.forEach(entry -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[]{entry.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static JsonObject zones(Player a, Player b) {
        var result = new JsonObject();
        for (var zone : List.of(ZoneType.Battlefield, ZoneType.Graveyard, ZoneType.Exile)) {
            result.add(zone.name().toLowerCase(Locale.ROOT), JSON.toJsonTree(
                    List.of(a, b).stream().map(p -> p.getCardsIn(zone).stream()
                            .filter(c -> c.getOwner() == p)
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

    private static SpellAbility play(Game game, Player actor, SpellAbility ability,
                                     Consumer<SpellAbility> announce) {
        game.getPhaseHandler().setPriority(actor);
        ability.setActivatingPlayer(actor);
        assertTrue(ability.canPlay(), ability.toString());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, announce));
        settle(game);
        assertEquals(game.getStack().size(), 1);
        var stacked = game.getStack().peekAbility();
        assertSame(stacked.getActivatingPlayer(), actor);
        assertEquals(stacked.getTargets().size(), 0);
        return stacked;
    }

    private static SpellAbility spell(Card card) {
        return card.getSpellAbilities().stream().filter(SpellAbility::isSpell).findFirst().orElseThrow();
    }

    private static void tap(Game game, Player actor, Card land) {
        var ability = land.getManaAbilities().getFirst();
        game.getPhaseHandler().setPriority(actor);
        ability.setActivatingPlayer(actor);
        assertTrue(ComputerUtil.playNoStack(actor, ability, game, false));
        assertTrue(land.isTapped());
    }

    @Test(dataProvider = "windows")
    public void castAndSacrifice(JsonObject w, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a);
        a.setLife(20, null);
        b.setLife(20, null);
        var hand = addCardToZone(CARD, a, ZoneType.Hand);
        assertEquals(hand.getCMC(), 0);
        addCardToZone("Lightning Bolt", b, ZoneType.Hand);
        addCardToZone("Swamp", a, ZoneType.Library);
        addCardToZone("Plains", b, ZoneType.Library);
        var activationLands = addCards("Swamp", 2, a);
        addCard("Forest", b);
        var lands = new ArrayList<Card>();
        w.getAsJsonArray("sources").forEach(source ->
                lands.add(addCard(source.getAsJsonArray().get(0).getAsString(), a)));
        w.getAsJsonArray("caster_battlefield").forEach(card -> addCard(card.getAsString(), a));
        w.getAsJsonArray("opponent_battlefield").forEach(card -> addCard(card.getAsString(), b));
        settle(game);
        if (w.has("cast_first")) {
            var first = addCardToZone(w.get("cast_first").getAsString(), a, ZoneType.Hand);
            play(game, a, spell(first), ignored -> {});
            resolve(game);
        }
        for (var land : lands) tap(game, a, land);
        var x = w.get("x").getAsInt();
        var stacked = play(game, a, spell(hand), announced -> announced.setXManaCostPaid(x));
        var stackCard = stacked.getHostCard();
        var stackStamp = stackCard.getGameTimestamp();
        assertTrue(stackCard.isInZone(ZoneType.Stack));
        assertFalse(a.getCardsIn(ZoneType.Hand).contains(hand));
        assertTrue(stacked.isSpell());
        var cast = new JsonObject();
        cast.addProperty("x", stacked.getXManaCostPaid());
        cast.addProperty("mana_value", stackCard.getCMC());
        cast.addProperty("mana_paid", stacked.getPayingMana().size());
        cast.addProperty("life", a.getLife());
        cast.add("zones", zones(a, b));
        resolve(game);
        var entered = game.getCardState(hand);
        assertTrue(entered.isInZone(ZoneType.Battlefield));
        assertNotEquals(entered.getGameTimestamp(), stackStamp);
        var entry = new JsonObject();
        entry.addProperty("charge", entered.getCounters(CounterEnumType.CHARGE));
        entry.addProperty("mana_value", entered.getCMC());
        entry.addProperty("tapped", entered.isTapped());
        entry.add("zones", zones(a, b));
        for (var land : activationLands) tap(game, a, land);
        var ability = entered.getSpellAbilities().stream()
                .filter(sa -> !sa.isSpell() && sa.getApi() == ApiType.DestroyAll)
                .findFirst().orElseThrow();
        var activated = play(game, a, ability, ignored -> {});
        assertFalse(game.getCardState(hand).isInZone(ZoneType.Battlefield));
        assertFalse(activated.isSpell());
        var activation = new JsonObject();
        activation.addProperty("targets", activated.getTargets().size());
        activation.addProperty("stack_size", game.getStack().size());
        activation.add("zones", zones(a, b));
        resolve(game);
        assertTrue(game.getStack().isEmpty());
        var result = new JsonObject();
        result.add("cast", cast);
        result.add("entry", entry);
        result.add("activation", activation);
        result.add("final", zones(a, b));
        Files.writeString(Path.of(System.getProperty("magicai.explosives.output"),
                w.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
