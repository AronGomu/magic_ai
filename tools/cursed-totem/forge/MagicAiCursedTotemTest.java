package forge.ai.simulation;

import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.ability.ApiType;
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
import java.util.function.Consumer;
import java.util.function.Predicate;

import static org.testng.Assert.*;

public class MagicAiCursedTotemTest extends AITest {
    private static final String TOTEM = "Cursed Totem";
    private static final String DRYAD = "Dryad Arbor";
    private static final String PETAL = "Lotus Petal";
    private static final String PASHALIK = "Pashalik Mons";
    private static final String SUPPLIER = "Stitcher's Supplier";
    private static final String HEARSE = "Unlicensed Hearse";

    @DataProvider
    public Object[][] windows() throws Exception {
        var fixture = Path.of(System.getProperty("magicai.totem.input"));
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(fixture)).getAsJsonArray().forEach(window -> {
            rows.add(new Object[]{window.getAsJsonObject(), 0});
            rows.add(new Object[]{window.getAsJsonObject(), 1});
        });
        return rows.toArray(Object[][]::new);
    }

    @Test(dataProvider = "windows")
    public void cursedTotem(JsonObject input, int seat) throws Exception {
        var game = initAndCreateGame();
        var actor = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, actor, 1);
        prepare(actor, input.getAsJsonArray("actor"));
        prepare(opponent, input.getAsJsonArray("opponent"));
        settle(game);
        String name = input.get("name").getAsString();
        var projection = switch (name) {
            case "cast-and-departure" -> castAndDeparture(game, actor, opponent);
            case "current-creature-type" -> currentType(game, actor, opponent);
            default -> throw new IllegalArgumentException(name);
        };
        Files.writeString(Path.of(System.getProperty("magicai.totem.output"),
                name + (seat == 0 ? "-One.json" : "-Two.json")), projection.toString());
    }

    private void prepare(Player player, JsonArray objects) {
        player.setLife(20, null);
        for (var entry : objects) {
            var row = entry.getAsJsonObject();
            var zone = ZoneType.valueOf(row.get("zone").getAsString());
            int count = row.has("count") ? row.get("count").getAsInt() : 1;
            for (int i = 0; i < count; i++) {
                var card = addCardToZone(row.get("card").getAsString(), player, zone);
                if (zone == ZoneType.Battlefield) {
                    card.setSickness(false);
                }
            }
        }
    }

    private static List<Card> cards(Player player, String name, ZoneType zone) {
        return player.getCardsIn(zone).stream().filter(c -> c.getName().equals(name)).toList();
    }

    private static Card find(Player player, String name, ZoneType zone) {
        return cards(player, name, zone).get(0);
    }

    private static Card permanent(Player player, String name) {
        return find(player, name, ZoneType.Battlefield);
    }

    private static SpellAbility activation(Card card, Player player, Predicate<SpellAbility> selector) {
        return card.getSpellAbilities().stream().filter(SpellAbility::isActivatedAbility)
                .filter(selector).findFirst().orElseThrow().copy(player);
    }

    private static SpellAbility mana(Card card, Player player) {
        return activation(card, player, SpellAbility::isManaAbility);
    }

    private static SpellAbility pashalik(Player player) {
        return activation(permanent(player, PASHALIK), player, a -> a.getApi() == ApiType.Token);
    }

    private static SpellAbility crew(Card hearse, Player player) {
        return activation(hearse, player, a -> a.isKeyword(Keyword.CREW));
    }

    private static SpellAbility exile(Card hearse, Player player) {
        return activation(hearse, player, a -> a.getApi() == ApiType.ChangeZone);
    }

    private static boolean canActivate(SpellAbility ability, Player player) {
        return ability.canPlay() && ability.checkRestrictions(player);
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility play(Player player, SpellAbility ability, Consumer<SpellAbility> announce) {
        var game = player.getGame();
        game.getPhaseHandler().setPriority(player);
        ability.setActivatingPlayer(player);
        int depth = game.getStack().size();
        assertTrue(ability.canPlay(), ability.toString());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability, announce), ability.toString());
        settle(game);
        assertEquals(game.getStack().size(), depth + 1);
        return game.getStack().peekAbility();
    }

    private static SpellAbility cast(Player player, String name, Card target) {
        return play(player, find(player, name, ZoneType.Hand).getFirstSpellAbility(), a -> {
            if (target != null) {
                assertTrue(a.canTarget(target));
                a.getTargets().add(target);
            }
        });
    }

    private static void tapForMana(Card card, Player player) {
        var ability = mana(card, player);
        assertTrue(canActivate(ability, player));
        assertTrue(ComputerUtil.playNoStack(player, ability, player.getGame(), false));
    }

    private static JsonObject sources(Player player, boolean blocked, boolean petalPresent) {
        var dryad = permanent(player, DRYAD);
        assertTrue(dryad.isCreature() && dryad.isLand() && !dryad.isTapped());
        boolean dryadMana = canActivate(mana(dryad, player), player);
        boolean pashalik = canActivate(pashalik(player), player);
        boolean basic = canActivate(mana(permanent(player, "Island"), player), player);
        var petals = cards(player, PETAL, ZoneType.Battlefield);
        boolean petal = !petals.isEmpty() && canActivate(mana(petals.get(0), player), player);
        assertEquals(dryadMana, !blocked);
        assertEquals(pashalik, !blocked);
        assertTrue(basic);
        assertEquals(petal, petalPresent);
        var state = new JsonObject();
        state.addProperty("dryad_mana", dryadMana);
        state.addProperty("pashalik_activation", pashalik);
        state.addProperty("basic_mana", basic);
        state.addProperty("petal_mana", petal);
        return state;
    }

    private static JsonObject castAndDeparture(Game game, Player actor, Player opponent) {
        var projection = new JsonObject();
        projection.add("hand", sources(actor, false, true));
        var inHand = find(actor, TOTEM, ZoneType.Hand);
        cards(actor, "Forest", ZoneType.Battlefield).forEach(land -> tapForMana(land, actor));
        var announced = cast(actor, TOTEM, null);
        var onStack = announced.getHostCard();
        assertEquals(onStack.getId(), inHand.getId());
        assertNotSame(onStack, inHand);
        assertTrue(onStack.isInZone(ZoneType.Stack));
        var stack = new JsonObject();
        stack.addProperty("mana_value", onStack.getCMC());
        stack.addProperty("artifact", onStack.isArtifact());
        stack.addProperty("colorless", onStack.isColorless());
        stack.addProperty("mana_paid", announced.getPayingMana().size());
        stack.add("available", sources(actor, false, true));
        projection.add("stack", stack);
        long stackTimestamp = onStack.getGameTimestamp();
        resolve(game);
        var totem = permanent(actor, TOTEM);
        assertNotEquals(totem.getGameTimestamp(), stackTimestamp);
        projection.add("battlefield", sources(actor, true, true));
        projection.add("battlefield_opponent", sources(opponent, true, true));
        for (var player : List.of(actor, opponent)) {
            game.getPhaseHandler().setPriority(player);
            assertFalse(ComputerUtil.playStack(pashalik(player), player, game));
            assertEquals(player.getManaPool().totalMana(), 0);
            assertFalse(permanent(player, DRYAD).isTapped());
            assertTrue(permanent(player, PASHALIK).isInPlay());
            assertTrue(game.getStack().isEmpty());
        }

        cast(actor, SUPPLIER, null);
        resolve(game);
        assertEquals(game.getStack().size(), 1);
        assertEquals(game.getStack().peekAbility().getHostCard().getName(), SUPPLIER);
        resolve(game);
        var trigger = new JsonObject();
        trigger.addProperty("creature_entered", permanent(actor, SUPPLIER).isCreature());
        trigger.addProperty("milled", cards(actor, "Ponder", ZoneType.Graveyard).size());
        trigger.addProperty("petal_sacrificed", find(actor, PETAL, ZoneType.Graveyard).isInZone(ZoneType.Graveyard));
        projection.add("trigger", trigger);

        long battlefieldTimestamp = totem.getGameTimestamp();
        cast(opponent, "Disenchant", totem);
        resolve(game);
        assertNotEquals(find(actor, TOTEM, ZoneType.Graveyard).getGameTimestamp(), battlefieldTimestamp);
        game.getPhaseHandler().setPriority(actor);
        projection.add("removed", sources(actor, false, false));
        tapForMana(permanent(actor, DRYAD), actor);
        projection.addProperty("restored_mana", actor.getManaPool().totalMana());
        return projection;
    }

    private static JsonObject hearseState(Game game, Player actor, Card hearse) {
        hearse = game.getCardState(hearse);
        var projection = new JsonObject();
        projection.addProperty("creature", hearse.isCreature());
        projection.addProperty("artifact", hearse.isArtifact());
        projection.addProperty("tapped", hearse.isTapped());
        projection.addProperty("power", hearse.isCreature() ? hearse.getNetPower() : 0);
        projection.addProperty("crew_legal", canActivate(crew(hearse, actor), actor));
        projection.addProperty("exile_legal", canActivate(exile(hearse, actor), actor));
        projection.addProperty("exiled_targets", game.getCardsIn(ZoneType.Exile).size());
        projection.addProperty("ready_pilots", List.of("Grizzly Bears", PASHALIK).stream()
                .filter(name -> !permanent(actor, name).isTapped()).count());
        projection.addProperty("stack_size", game.getStack().size());
        return projection;
    }

    private static void advanceThroughCleanup(Game game, Player active, int turn, PhaseType destination) {
        var phase = game.getPhaseHandler();
        // Skip unused combat. Cleanup and the next turn's untap still run.
        phase.devModeSet(PhaseType.MAIN2, active, turn);
        assertTrue(phase.devAdvanceThroughTurnEnd(destination, () -> assertTrue(game.getStack().isEmpty())));
        assertEquals(phase.getPlayerTurn(), game.getNextPlayerAfter(active));
    }

    private static JsonObject currentType(Game game, Player actor, Player opponent) {
        var hearse = permanent(actor, HEARSE);
        var projection = new JsonObject();
        projection.add("initial", hearseState(game, actor, hearse));
        play(actor, exile(hearse, actor), a -> {
            for (String name : List.of("Ponder", "Preordain")) {
                var target = find(opponent, name, ZoneType.Graveyard);
                assertTrue(a.canTarget(target));
                a.getTargets().add(target);
            }
        });
        resolve(game);
        advanceThroughCleanup(game, actor, 1, PhaseType.MAIN1);
        advanceThroughCleanup(game, opponent, 2, PhaseType.MAIN1);
        game.getPhaseHandler().setPriority(actor);
        projection.add("before_crew", hearseState(game, actor, hearse));
        play(actor, crew(hearse, actor), a -> {});
        projection.add("crew_on_stack", hearseState(game, actor, hearse));
        resolve(game);
        projection.add("crewed", hearseState(game, actor, hearse));
        assertTrue(hearse.isCreature() && !hearse.isTapped());
        assertFalse(canActivate(crew(hearse, actor), actor));
        assertFalse(canActivate(exile(hearse, actor), actor));
        advanceThroughCleanup(game, actor, 3, PhaseType.UPKEEP);
        game.getPhaseHandler().setPriority(actor);
        projection.add("after_cleanup", hearseState(game, actor, hearse));
        return projection;
    }
}
