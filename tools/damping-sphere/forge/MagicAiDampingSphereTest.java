package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.card.MagicColor;
import forge.card.mana.ManaAtom;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

import static org.testng.Assert.*;

public class MagicAiDampingSphereTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String SPHERE = "Damping Sphere";
    private static final String BOLT = "Lightning Bolt";

    @DataProvider
    public Object[][] windows() throws Exception {
        var path = Path.of(System.getProperty("magicai.damping-sphere.input"));
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(path)).getAsJsonArray().forEach(entry -> {
            var row = entry.getAsJsonObject();
            for (int seat = 0; seat < 2; seat++) {
                rows.add(new Object[]{row.get("name").getAsString(), row.get("copies").getAsInt(), seat});
            }
        });
        return rows.toArray(Object[][]::new);
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static Map<String, Object> tap(Game game, Player player, Card source) {
        var ability = source.getManaAbilities().getFirst();
        game.getPhaseHandler().setPriority(player);
        ability.setActivatingPlayer(player);
        assertTrue(ComputerUtil.playNoStack(player, ability, game, false));
        settle(game);
        var pool = player.getManaPool();
        int red = pool.getAmountOfColor(MagicColor.RED);
        int colorless = pool.getAmountOfColor((byte) ManaAtom.COLORLESS);
        assertEquals(pool.totalMana(), red + colorless);
        return Map.of(
                "red", red,
                "colorless", colorless,
                "life", player.getLife(),
                "tapped", source.isTapped(),
                "stack_size", game.getStack().size());
    }

    @Test(dataProvider = "windows")
    public void manaAndSpellCosts(String name, int copies, int seat) throws Exception {
        var game = initAndCreateGame();
        Player actor = game.getRegisteredPlayers().get(seat);
        Player other = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, actor);
        actor.setLife(20, null);
        other.setLife(20, null);

        var tomb = addCard("Ancient Tomb", actor);
        var ring = addCard("Sol Ring", actor);
        var mountain = addCard("Mountain", actor);
        for (int i = 1; i < 8; i++) addCard("Mountain", actor);
        for (int i = 0; i < copies; i++) addCard(SPHERE, i == 0 ? other : actor);
        var bolts = new ArrayList<Card>();
        for (int i = 0; i < 4; i++) bolts.add(addCardToZone(BOLT, actor, ZoneType.Hand));
        settle(game);

        var result = new LinkedHashMap<String, Object>();
        result.put("after_tomb", tap(game, actor, tomb));
        result.put("after_artifact", tap(game, actor, ring));
        result.put("after_mountain", tap(game, actor, mountain));
        var paid = new ArrayList<Integer>();
        for (var bolt : bolts.subList(0, 3)) {
            var ability = bolt.getFirstSpellAbility();
            game.getPhaseHandler().setPriority(actor);
            ability.setActivatingPlayer(actor);
            assertTrue(ability.canPlay(), ability.getDescription());
            assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, sa -> {
                assertTrue(sa.canTarget(other));
                sa.getTargets().add(other);
            }));
            settle(game);
            var cast = game.getStack().peekAbility();
            assertEquals(game.getStack().size(), 1);
            assertSame(cast.getActivatingPlayer(), actor);
            assertEquals(cast.getHostCard().getId(), bolt.getId());
            assertEquals(cast.getHostCard().getCMC(), 1);
            paid.add(cast.getPayingMana().size());
            game.getStack().resolveStack();
            settle(game);
            assertTrue(game.getStack().isEmpty());
        }
        result.put("paid", paid);
        result.put("settled", Map.of(
                "life", List.of(actor.getLife(), other.getLife()),
                "spheres", game.getCardsIn(ZoneType.Battlefield).stream()
                        .filter(card -> card.getName().equals(SPHERE)).count(),
                "bolts_in_graveyard", actor.getCardsIn(ZoneType.Graveyard).stream()
                        .filter(card -> card.getName().equals(BOLT)).count(),
                "stack_size", game.getStack().size()));
        Files.writeString(Path.of(System.getProperty("magicai.damping-sphere.output"),
                name + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
