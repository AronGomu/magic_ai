package forge.ai.simulation;

import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.LandAbility;
import forge.game.zone.ZoneType;
import org.apache.commons.lang3.tuple.ImmutablePair;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashSet;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiFallsTest extends AITest {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().create();
    private static final String FALLS = "Thundering Falls";
    private static final String CONSIGN = "Consign to Memory";
    private static final String TOP = "Gilded Drake";

    private static Card find(Player player, ZoneType zone, String name) {
        return player.getCardsIn(zone).stream().filter(c -> name.equals(c.getName())).findFirst().orElse(null);
    }

    private static void update(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static JsonObject checkpoint(Game game, Player one, Player two) {
        var row = new JsonObject();
        var land = find(one, ZoneType.Battlefield, FALLS);
        row.addProperty("falls", land == null ? "graveyard" : land.isTapped() ? "tapped" : "untapped");
        if (land == null) assertNotNull(find(one, ZoneType.Graveyard, FALLS));
        row.addProperty("orb", find(two, ZoneType.Battlefield, "Torpor Orb") != null);
        row.addProperty("stack", game.getStack().size());
        row.addProperty("library", one.getCardsIn(ZoneType.Library).size());
        row.addProperty("power", find(one, ZoneType.Battlefield, "Dragon's Rage Channeler").getNetPower());
        row.addProperty("drake_grave", find(one, ZoneType.Graveyard, TOP) != null);
        row.addProperty("consign_grave", find(two, ZoneType.Graveyard, CONSIGN) != null);
        row.addProperty("wasteland_grave", find(two, ZoneType.Graveyard, "Wasteland") != null);
        return row;
    }

    @DataProvider(name = "branches")
    public Object[][] branches() {
        return new Object[][] {{"keep"}, {"mill"}, {"source-loss"}, {"consign"}};
    }

    @Test(dataProvider = "branches")
    public void run(String branch) throws Exception {
        String name = "falls-" + branch + "-One-human-play.json";
        Path input = Path.of(System.getProperty("magicai.scenarios"), name);
        var objects = JsonParser.parseString(Files.readString(input)).getAsJsonObject()
                .getAsJsonObject("case").getAsJsonObject("setup").getAsJsonArray("objects");
        boolean destroys = branch.equals("source-loss");
        boolean counters = branch.equals("consign");
        boolean mill = destroys || branch.equals("mill");
        var result = new JsonObject();
        Game game = initAndCreateGame();
        Player one = game.getPlayers().get(0), two = game.getPlayers().get(1);
        one.setLife(20, null);
        two.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, one);
        one.dangerouslySetController(new PlayerControllerAi(game, one, one.getLobbyPlayer()) {
            @Override public ImmutablePair<CardCollection, CardCollection> arrangeForSurveil(CardCollection top) {
                assertFalse(result.has("surveil"));
                assertFalse(counters);
                assertEquals(top.size(), 1);
                assertEquals(top.get(0).getName(), TOP);
                var prompt = new JsonObject();
                prompt.add("cards", JSON.toJsonTree(List.of(TOP)));
                prompt.add("graveyard", JSON.toJsonTree(mill ? List.of(TOP) : List.of()));
                prompt.add("top", JSON.toJsonTree(mill ? List.of() : List.of(TOP)));
                result.add("surveil", prompt);
                return mill
                        ? new ImmutablePair<>(new CardCollection(), new CardCollection(top))
                        : new ImmutablePair<>(new CardCollection(top), new CardCollection());
            }
        });

        for (var element : objects) {
            var object = element.getAsJsonObject();
            addCardToZone(object.get("card").getAsString(),
                    "One".equals(object.get("owner").getAsString()) ? one : two,
                    ZoneType.valueOf(object.get("zone").getAsString()));
        }
        Card land = find(one, ZoneType.Hand, FALLS);
        var play = new LandAbility(land, land.getCurrentState());
        play.setActivatingPlayer(one);
        assertTrue(play.canPlay());
        play.resolve();
        update(game);
        assertEquals(game.getStack().size(), 1);
        var trigger = game.getStack().peekAbility();
        assertTrue(trigger.isTrigger());
        assertEquals(trigger.getHostCard().getName(), FALLS);
        assertSame(trigger.getActivatingPlayer(), one);
        land = find(one, ZoneType.Battlefield, FALLS);
        assertTrue(land.isTapped());
        assertFalse(result.has("surveil"));
        result.add("entry", checkpoint(game, one, two));

        if (destroys) {
            var waste = find(two, ZoneType.Battlefield, "Wasteland");
            var ability = waste.getSpellAbilities().stream().filter(a -> a.getApi() == ApiType.Destroy)
                    .findFirst().orElseThrow();
            ability.setActivatingPlayer(two);
            Card target = land;
            assertTrue(ability.canTarget(target));
            assertFalse(ability.canTarget(find(two, ZoneType.Battlefield, "Island")));
            assertTrue(ComputerUtil.handlePlayingSpellAbility(two, ability,
                    playing -> playing.getTargets().add(target)));
        } else if (counters) {
            var island = find(two, ZoneType.Battlefield, "Island").getManaAbilities().get(0);
            island.setActivatingPlayer(two);
            assertTrue(ComputerUtil.playNoStack(two, island, game, false));
            var spell = find(two, ZoneType.Hand, CONSIGN).getFirstSpellAbility();
            spell.setActivatingPlayer(two);
            assertTrue(spell.canTargetSpellAbility(trigger));
            assertTrue(ComputerUtil.handlePlayingSpellAbility(two, spell,
                    playing -> playing.getTargets().add(trigger)));
            result.addProperty("consign_target", trigger.getHostCard().getName());
        }
        if (destroys || counters) {
            assertEquals(game.getStack().size(), 2);
            result.add("response", checkpoint(game, one, two));
            game.getStack().resolveStack();
            update(game);
            if (destroys) {
                assertEquals(game.getStack().size(), 1);
                assertSame(game.getStack().peekAbility(), trigger);
                result.add("source_gone", checkpoint(game, one, two));
            }
        }
        GameSimulator.resolveStack(game, two);
        update(game);
        assertEquals(game.getStack().size(), 0);
        assertEquals(result.has("surveil"), !counters);
        result.add("resolved", checkpoint(game, one, two));

        if (!destroys) {
            // Stage the later turn boundary and use Forge's real untap and mana operations.
            game.getPhaseHandler().devModeSet(PhaseType.UNTAP, one, 3);
            game.getUntap().executeAt();
            assertFalse(land.isTapped());
            game.getPhaseHandler().devModeSet(PhaseType.MAIN1, one, 3);
            String color = mill ? "R" : "U";
            var mana = land.getManaAbilities().stream().filter(a -> a.canProduce(color)).findFirst().orElseThrow();
            mana.setActivatingPlayer(one);
            assertTrue(ComputerUtil.playNoStack(one, mana, game, false));
            assertEquals(one.getManaPool().totalMana(), 1);
            assertEquals(one.getManaPool().getAmountOfColor(mill ? MagicColor.RED : MagicColor.BLUE), 1);
            assertTrue(land.isTapped());
            assertEquals(game.getStack().size(), 0);
            result.addProperty("mana", mill ? "Red" : "Blue");
        }
        Files.writeString(Path.of(System.getProperty("magicai.output"), name), JSON.toJson(result));
    }
}
