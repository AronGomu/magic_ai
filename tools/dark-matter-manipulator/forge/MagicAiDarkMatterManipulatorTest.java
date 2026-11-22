package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CounterType;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.spellability.WrappedAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiDarkMatterManipulatorTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.manipulator.";
    private static final String CARD = "Dark Matter Manipulator";
    private static final String CRYPT = "Tormod's Crypt";
    private static final String INVOKE = "Invoke the Winds";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(window -> {
                    for (int seat : new int[]{0, 1}) rows.add(new Object[]{window.getAsJsonObject(), seat});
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

    private static void tap(Player player, Card land) {
        var ability = land.getManaAbilities().getFirst().copy(player);
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.playNoStack(player, ability, player.getGame(), false));
        assertTrue(land.isTapped());
    }

    private static SpellAbility play(Player player, SpellAbility ability, java.util.function.Consumer<SpellAbility> announce) {
        var game = player.getGame();
        game.getPhaseHandler().setPriority(player);
        ability.setActivatingPlayer(player);
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability, announce));
        settle(game);
        assertEquals(game.getStack().size(), 1);
        var stacked = game.getStack().peekAbility();
        assertSame(stacked.getActivatingPlayer(), player);
        assertEquals(stacked.getHostCard().getId(), ability.getHostCard().getId());
        return stacked;
    }

    private static SpellAbility spell(Card hand) {
        return hand.getSpellAbilities().stream().filter(SpellAbility::isSpell).findFirst().orElseThrow();
    }

    private static JsonObject state(Player a, Player b, Card card) {
        var result = new JsonObject();
        result.add("stats", JSON.toJsonTree(List.of(card.getNetPower(), card.getNetToughness())));
        result.addProperty("controller", card.getController() == a ? "caster" : "opponent");
        result.addProperty("stack_size", a.getGame().getStack().size());
        var players = List.of(a, b);
        result.add("library_sizes", JSON.toJsonTree(players.stream().map(p -> p.getCardsIn(ZoneType.Library).size()).toList()));
        result.add("graveyards", JSON.toJsonTree(players.stream().map(p -> p.getCardsIn(ZoneType.Graveyard)
                .stream().map(Card::getName).sorted().toList()).toList()));
        result.add("exile", JSON.toJsonTree(players.stream().map(p -> p.getCardsIn(ZoneType.Exile)
                .stream().filter(c -> c.getOwner() == p).sorted(Comparator.comparing(Card::getName))
                .map(c -> List.of(c.getName(), c.getCounters(CounterType.getType("VOID")))).toList()).toList()));
        return result;
    }

    private static void printed(Card card) {
        assertEquals(card.getName(), CARD);
        assertTrue(card.isCreature() && card.getColor().hasBlack() && card.getColor().isMonoColor());
        assertTrue(card.getType().hasSubtype("Human") && card.getType().hasSubtype("Warlock"));
        assertEquals(card.getCMC(), 1);
        assertEquals(card.getNetPower(), 1);
        assertEquals(card.getNetToughness(), 2);
    }

    @Test(dataProvider = "windows")
    public void manipulator(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a);
        game.getPhaseHandler().setPriority(a);
        a.setLife(20, null);
        b.setLife(20, null);
        var hand = addCardToZone(CARD, a, ZoneType.Hand);
        var swamp = addCard("Swamp", a);
        var island = addCard("Island", a);
        addCardToZone("Swamp", b, ZoneType.Library);
        addCardToZone("Brainstorm", b, ZoneType.Hand);
        for (int i = 0; i < window.get("graveyard").getAsInt(); i++) addCardToZone("Forest", a, ZoneType.Graveyard);
        for (int i = 0; i < window.get("opponent_graveyard").getAsInt(); i++) addCardToZone("Forest", b, ZoneType.Graveyard);
        window.getAsJsonArray("library").forEach(c -> addCardToZone(c.getAsString(), a, ZoneType.Library));
        var crypt = window.has("crypt") ? addCard(CRYPT, b) : null;
        if (window.has("voidwalker")) addCard("Dauthi Voidwalker", b);
        var invoke = window.has("change_controller") ? addCardToZone(INVOKE, b, ZoneType.Hand) : null;
        var islands = invoke == null ? List.<Card>of() : addCards("Island", 5, b);
        settle(game);

        printed(hand);
        tap(a, swamp);
        var stacked = play(a, spell(hand), ability -> {});
        assertTrue(stacked.isSpell() && stacked.getTargets().isEmpty());
        assertEquals(stacked.getPayingMana().size(), 1);
        assertEquals(stacked.getPayingMana().getFirst().getColor(), MagicColor.BLACK);
        assertFalse(island.isTapped());
        var onStack = stacked.getHostCard();
        assertTrue(onStack.isInZone(ZoneType.Stack));
        assertFalse(a.getCardsIn(ZoneType.Hand).contains(hand));
        printed(onStack);
        var row = new JsonObject();
        row.add("cast", state(a, b, onStack));

        long spellStamp = onStack.getGameTimestamp();
        resolve(game);
        var permanent = game.getCardState(onStack);
        assertTrue(permanent.isInZone(ZoneType.Battlefield));
        assertNotEquals(permanent.getGameTimestamp(), spellStamp);
        assertEquals(permanent.getId(), hand.getId());
        assertEquals(game.getStack().size(), 1);
        var trigger = (WrappedAbility) game.getStack().peekAbility();
        assertEquals(trigger.getWrappedAbility().getApi(), ApiType.Mill);
        assertEquals(trigger.getHostCard().getId(), permanent.getId());
        assertSame(trigger.getActivatingPlayer(), a);
        assertTrue(trigger.getTargets().isEmpty());
        row.add("entry", state(a, b, permanent));

        resolve(game);
        assertTrue(game.getStack().isEmpty());
        assertFalse(game.isGameOver());
        row.add("mill", state(a, b, permanent));

        if (crypt != null) {
            var ability = crypt.getSpellAbilities().stream().filter(sa -> sa.getApi() == ApiType.ChangeZoneAll)
                    .findFirst().orElseThrow();
            var activated = play(b, ability, sa -> { assertTrue(sa.canTarget(a)); sa.getTargets().add(a); });
            assertSame(activated.getTargets().getFirstTargetedPlayer(), a);
            assertTrue(game.getCardState(crypt).isInZone(ZoneType.Graveyard));
            row.add("crypt_pending", state(a, b, permanent));
            resolve(game);
            row.add("crypt_resolved", state(a, b, permanent));
        }
        if (invoke != null) {
            var stamp = permanent.getGameTimestamp();
            game.getPhaseHandler().devModeSet(PhaseType.MAIN1, b);
            game.getPhaseHandler().setPriority(b);
            assertEquals(b.drawCards(1).size(), 1);
            islands.forEach(land -> tap(b, land));
            play(b, spell(invoke), sa -> { assertTrue(sa.canTarget(permanent)); sa.getTargets().add(permanent); });
            resolve(game);
            assertSame(permanent.getController(), b);
            assertSame(permanent.getOwner(), a);
            assertEquals(permanent.getGameTimestamp(), stamp);
            row.add("control_resolved", state(a, b, permanent));
        }
        String file = window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty(IO + "output"), file), JSON.toJson(row));
    }
}
