package forge.ai.simulation;

import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.ComputerUtilCost;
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
import java.util.stream.Stream;

import static org.testng.Assert.*;

public class MagicAiNullRodTest extends AITest {
    private static final String ROD = "Null Rod";
    private static final String PETAL = "Lotus Petal";
    private static final String CRYPT = "Tormod's Crypt";
    private static final String LATTICE = "Mycosynth Lattice";

    @DataProvider
    public Object[][] windows() throws Exception {
        var input = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.nullrod.input")))).getAsJsonArray();
        return input.asList().stream().flatMap(window ->
                Stream.of(new Object[] {window.getAsJsonObject(), 0},
                          new Object[] {window.getAsJsonObject(), 1})).toArray(Object[][]::new);
    }

    @Test(dataProvider = "windows")
    public void nullRod(JsonObject input, int seat) throws Exception {
        var game = initAndCreateGame();
        var actor = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, actor);
        prepare(actor, input.getAsJsonArray("actor"));
        prepare(opponent, input.getAsJsonArray("opponent"));
        settle(game);
        String name = input.get("name").getAsString();
        JsonObject result = switch (name) {
            case "cast-and-departure" -> castAndDeparture(game, actor, opponent);
            case "current-artifact-type" -> currentType(game, actor);
            default -> throw new IllegalArgumentException(name);
        };
        Files.writeString(Path.of(System.getProperty("magicai.nullrod.output"),
                name + (seat == 0 ? "-One.json" : "-Two.json")), result.toString());
    }

    private void prepare(Player player, JsonArray objects) {
        player.setLife(20, null);
        for (var entry : objects) {
            var object = entry.getAsJsonObject();
            int count = object.has("count") ? object.get("count").getAsInt() : 1;
            for (int i = 0; i < count; i++) {
                addCardToZone(object.get("card").getAsString(), player,
                        ZoneType.valueOf(object.get("zone").getAsString()));
            }
        }
    }

    private static Card find(Player player, String name, ZoneType zone) {
        return player.getCardsIn(zone).stream().filter(card -> card.getName().equals(name))
                .findFirst().orElseThrow();
    }

    private static Card permanent(Player player, String name) {
        return find(player, name, ZoneType.Battlefield);
    }

    private static SpellAbility activation(Card card, Player player, boolean mana) {
        return card.getSpellAbilities().stream().filter(SpellAbility::isActivatedAbility)
                .filter(ability -> ability.isManaAbility() == mana)
                .findFirst().orElseThrow().copy(player);
    }

    private static boolean canActivate(Card card, Player player, boolean mana) {
        var ability = activation(card, player, mana);
        return ability.canPlay() && ability.checkRestrictions(player);
    }

    private static JsonObject artifacts(Player player, String land, boolean expected) {
        var result = new JsonObject();
        boolean petal = canActivate(permanent(player, PETAL), player, true);
        boolean crypt = canActivate(permanent(player, CRYPT), player, false);
        boolean basic = canActivate(permanent(player, land), player, true);
        assertEquals(petal, expected);
        assertEquals(crypt, expected);
        assertTrue(basic);
        result.addProperty("petal_mana", petal);
        result.addProperty("crypt_activation", crypt);
        result.addProperty("basic_mana", basic);
        return result;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
    }

    private static SpellAbility spell(Player player, String name) {
        var spell = find(player, name, ZoneType.Hand).getFirstSpellAbility();
        spell.setActivatingPlayer(player);
        return spell;
    }

    private static SpellAbility cast(Game game, Player player, SpellAbility spell, Card target) {
        game.getPhaseHandler().setPriority(player);
        assertTrue(spell.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, spell, playing -> {
            if (target != null) {
                assertTrue(playing.canTarget(target));
                playing.getTargets().add(target);
            }
        }));
        return game.getStack().peekAbility();
    }

    private static void green(Game game, Player player, int count) {
        var forests = player.getCardsIn(ZoneType.Battlefield).stream()
                .filter(card -> card.getName().equals("Forest")).toList();
        assertEquals(forests.size(), count);
        for (var forest : forests) {
            var ability = activation(forest, player, true);
            assertTrue(ability.canPlay() && ability.checkRestrictions(player));
            assertTrue(ComputerUtil.playNoStack(player, ability, game, false));
        }
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static JsonObject castAndDeparture(Game game, Player actor, Player opponent) {
        var result = new JsonObject();
        result.add("hand", artifacts(actor, "Island", true));
        var original = find(actor, ROD, ZoneType.Hand);
        green(game, actor, 2);
        var announced = cast(game, actor, spell(actor, ROD), null);
        var onStack = announced.getHostCard();
        assertEquals(onStack.getId(), original.getId());
        assertNotSame(onStack, original);
        assertTrue(onStack.isInZone(ZoneType.Stack));
        var stack = new JsonObject();
        stack.addProperty("mana_value", onStack.getCMC());
        stack.addProperty("colorless", onStack.isColorless());
        stack.addProperty("artifact", onStack.isArtifact());
        stack.addProperty("mana_paid", announced.getPayingMana().size());
        stack.add("available", artifacts(actor, "Island", true));
        result.add("stack", stack);
        long stackTimestamp = onStack.getGameTimestamp();
        resolve(game);

        var rod = permanent(actor, ROD);
        long battlefieldTimestamp = rod.getGameTimestamp();
        assertNotEquals(battlefieldTimestamp, stackTimestamp);
        result.add("battlefield", artifacts(actor, "Island", false));
        result.add("battlefield_opponent", artifacts(opponent, "Plains", false));
        var bolt = spell(actor, "Lightning Bolt");
        assertFalse(ComputerUtilCost.canPayCost(bolt, actor, false));
        for (var player : new Player[] {actor, opponent}) {
            var crypt = permanent(player, CRYPT);
            var petal = permanent(player, PETAL);
            var prevented = activation(crypt, player, false);
            prevented.getTargets().add(player == actor ? opponent : actor);
            game.getPhaseHandler().setPriority(player);
            assertFalse(ComputerUtil.playStack(prevented, player, game));
            assertFalse(crypt.isTapped());
            assertFalse(petal.isTapped());
            assertTrue(game.getCardState(crypt).isInPlay());
            assertTrue(game.getCardState(petal).isInPlay());
            assertTrue(game.getStack().isEmpty());
            assertEquals(player.getManaPool().totalMana(), 0);
        }
        cast(game, opponent, spell(opponent, "Disenchant"), rod);
        resolve(game);
        assertNotEquals(find(actor, ROD, ZoneType.Graveyard).getGameTimestamp(), battlefieldTimestamp);
        game.getPhaseHandler().setPriority(actor);
        result.add("removed", artifacts(actor, "Island", true));

        var crypt = activation(permanent(actor, CRYPT), actor, false);
        assertTrue(crypt.canTarget(opponent));
        crypt.getTargets().add(opponent);
        assertTrue(ComputerUtil.playStack(crypt, actor, game));
        resolve(game);
        assertTrue(ComputerUtilCost.canPayCost(bolt, actor, false));
        cast(game, actor, bolt, permanent(opponent, "Grizzly Bears"));
        resolve(game);

        var effects = new JsonObject();
        effects.addProperty("rod_graveyard", find(actor, ROD, ZoneType.Graveyard).isInZone(ZoneType.Graveyard));
        effects.addProperty("crypt_paid", find(actor, CRYPT, ZoneType.Graveyard).isInZone(ZoneType.Graveyard));
        effects.addProperty("petal_paid", find(actor, PETAL, ZoneType.Graveyard).isInZone(ZoneType.Graveyard));
        effects.addProperty("grave_exiled", find(opponent, "Ponder", ZoneType.Exile).isInZone(ZoneType.Exile));
        effects.addProperty("creature_destroyed", find(opponent, "Grizzly Bears", ZoneType.Graveyard).isInZone(ZoneType.Graveyard));
        result.add("effects", effects);
        return result;
    }

    private static JsonObject lands(Player actor, boolean artifact) {
        var island = permanent(actor, "Island");
        var waste = permanent(actor, "Wasteland");
        var result = new JsonObject();
        assertTrue(island.isLand() && waste.isLand());
        assertEquals(island.isArtifact(), artifact);
        assertEquals(waste.isArtifact(), artifact);
        result.addProperty("island_is_artifact", island.isArtifact());
        result.addProperty("wasteland_is_artifact", waste.isArtifact());
        boolean islandMana = canActivate(island, actor, true);
        boolean wasteMana = canActivate(waste, actor, true);
        boolean wasteDestroy = canActivate(waste, actor, false);
        assertEquals(islandMana, !artifact);
        assertEquals(wasteMana, !artifact);
        assertEquals(wasteDestroy, !artifact);
        result.addProperty("island_mana", islandMana);
        result.addProperty("wasteland_mana", wasteMana);
        result.addProperty("wasteland_activation", wasteDestroy);
        return result;
    }

    private static JsonObject currentType(Game game, Player actor) {
        var result = new JsonObject();
        result.add("before_lattice", lands(actor, false));
        green(game, actor, 6);
        cast(game, actor, spell(actor, LATTICE), null);
        resolve(game);
        result.add("with_lattice", lands(actor, true));
        return result;
    }
}
