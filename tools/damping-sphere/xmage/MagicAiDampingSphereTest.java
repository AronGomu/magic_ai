package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonElement;
import com.google.gson.JsonParser;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.stack.Spell;
import mage.players.Player;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiDampingSphereTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String SPHERE = "Damping Sphere";
    private static final String BOLT = "Lightning Bolt";

    private final String name;
    private final int copies;
    private final boolean mirrored;
    private final Map<String, Object> result = new LinkedHashMap<>();

    public MagicAiDampingSphereTest(String name, int copies, boolean mirrored) {
        this.name = name;
        this.copies = copies;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        Path path = Paths.get(System.getProperty("magicai.damping-sphere.input"));
        var rows = new ArrayList<Object[]>();
        for (JsonElement entry : JsonParser.parseString(new String(
                Files.readAllBytes(path), StandardCharsets.UTF_8)).getAsJsonArray()) {
            var row = entry.getAsJsonObject();
            for (boolean mirrored : new boolean[]{false, true}) {
                rows.add(new Object[]{row.get("name").getAsString(), row.get("copies").getAsInt(), mirrored});
            }
        }
        return rows;
    }

    private void tap(TestPlayer actor, String alias, String mana, String label) {
        activateManaAbility(1, MAIN, actor, alias + " {T}: Add " + mana);
        runCode(label, 1, MAIN, actor, (info, player, game) -> {
            var source = game.getPermanent(((TestPlayer) player).getAliasByName(alias));
            assertNotNull(source);
            var pool = player.getManaPool();
            result.put(label, Map.of(
                    "red", pool.getRed(), "colorless", pool.getColorless(), "life", player.getLife(),
                    "tapped", source.isTapped(), "stack_size", game.getStack().size()));
        });
    }

    @Test
    public void manaAndSpellCosts() throws Exception {
        TestPlayer a = mirrored ? playerB : playerA;
        TestPlayer b = mirrored ? playerA : playerB;
        activePlayer = a;
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Island");
        addCard(Zone.LIBRARY, b, "Island");
        addCard(Zone.BATTLEFIELD, a, "Ancient Tomb@tomb");
        addCard(Zone.BATTLEFIELD, a, "Sol Ring@ring");
        addCard(Zone.BATTLEFIELD, a, "Mountain@peak");
        addCard(Zone.BATTLEFIELD, a, "Mountain", 7);
        for (int i = 0; i < copies; i++) addCard(Zone.BATTLEFIELD, i == 0 ? b : a, SPHERE);
        addCard(Zone.HAND, a, BOLT, 4);

        tap(a, "@tomb", "{C}{C}", "after_tomb");
        tap(a, "@ring", "{C}{C}", "after_artifact");
        tap(a, "@peak", "{R}", "after_mountain");
        var paid = new ArrayList<Integer>();
        for (int i = 0; i < 3; i++) {
            castSpell(1, MAIN, a, BOLT, b);
            runCode("observe cast " + i, 1, MAIN, a, (info, player, game) -> {
                assertEquals(1, game.getStack().size());
                var spell = (Spell) game.getStack().peek();
                assertEquals(BOLT, spell.getName());
                assertEquals(player.getId(), spell.getControllerId());
                assertEquals(1, spell.getManaValue());
                paid.add(spell.getStackAbility().getManaCostsToPay().getPayment().count());
            });
            waitStackResolved(1, MAIN, a);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        Player actor = game.getPlayer(a.getId());
        Player other = game.getPlayer(b.getId());
        assertEquals(3, paid.size());
        result.put("paid", paid);
        result.put("settled", Map.of(
                "life", Arrays.asList(actor.getLife(), other.getLife()),
                "spheres", game.getBattlefield().getAllActivePermanents().stream()
                        .filter(card -> card.getName().equals(SPHERE)).count(),
                "bolts_in_graveyard", actor.getGraveyard().getCards(game).stream()
                        .filter(card -> card.getName().equals(BOLT)).count(),
                "stack_size", game.getStack().size()));
        Files.write(Paths.get(System.getProperty("magicai.damping-sphere.output"),
                name + (mirrored ? "-Two.json" : "-One.json")),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
