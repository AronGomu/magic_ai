package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.Arrays;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiGrafdiggersCageTest extends CardTestPlayerBase {
    private static final String CAGE = "Grafdigger's Cage";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private final boolean mirrored;

    public MagicAiGrafdiggersCageTest(boolean mirrored) {
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "mirrored={0}")
    public static Iterable<Object[]> seats() {
        return Arrays.asList(new Object[] {false}, new Object[] {true});
    }

    private TestPlayer prepare() {
        TestPlayer actor = mirrored ? playerB : playerA;
        activePlayer = actor;
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        return actor;
    }

    @Test public void castAndGraveyardEntry() throws Exception {
        TestPlayer actor = prepare();
        TestPlayer opponent = mirrored ? playerA : playerB;
        addCard(Zone.LIBRARY, actor, "Lightning Bolt");
        addCard(Zone.LIBRARY, opponent, "Forest");
        addCard(Zone.BATTLEFIELD, actor, "Future Sight");
        addCard(Zone.BATTLEFIELD, actor, "Swamp", 2);
        addCard(Zone.BATTLEFIELD, actor, "Mountain", 2);
        addCard(Zone.BATTLEFIELD, actor, "Silvercoat Lion");
        addCard(Zone.GRAVEYARD, actor, "Cabal Therapy");
        addCard(Zone.GRAVEYARD, opponent, "Craw Wurm");
        addCard(Zone.HAND, actor, CAGE);
        addCard(Zone.HAND, actor, "Reanimate");

        checkPlayableAbility("flashback ordinarily legal", 1, MAIN, actor, "Flashback", true);
        checkPlayableAbility("Future Sight ordinarily legal", 1, MAIN, actor, "Cast Lightning Bolt", true);
        castSpell(1, MAIN, actor, CAGE);
        waitStackResolved(1, MAIN, actor);
        checkPlayableAbility("no graveyard casting", 1, MAIN, actor, "Flashback", false);
        checkPlayableAbility("no library casting", 1, MAIN, actor, "Cast Lightning Bolt", false);
        castSpell(1, MAIN, actor, "Reanimate", "Craw Wurm");
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(actor, CAGE, 1);
        assertPermanentCount(actor, "Silvercoat Lion", 1);
        assertPermanentCount(actor, "Craw Wurm", 0);
        assertGraveyardCount(opponent, "Craw Wurm", 1);
        assertGraveyardCount(actor, "Cabal Therapy", 1);
        assertLibraryCount(actor, "Lightning Bolt", 1);
        assertLife(actor, 14);
        JsonObject result = new JsonObject();
        result.add("before_cage", casts(true));
        result.add("with_cage", casts(false));
        result.addProperty("graveyard_creature", "Graveyard");
        result.addProperty("reanimator_life", currentGame.getPlayer(actor.getId()).getLife());
        write("origins", result);
    }

    @Test public void libraryEntry() throws Exception {
        TestPlayer actor = prepare();
        TestPlayer opponent = mirrored ? playerA : playerB;
        addCard(Zone.LIBRARY, actor, "Dryad Arbor");
        addCard(Zone.LIBRARY, actor, "Forest");
        addCard(Zone.LIBRARY, actor, "Mountain");
        addCard(Zone.LIBRARY, opponent, "Mountain");
        addCard(Zone.BATTLEFIELD, opponent, CAGE);
        addCard(Zone.BATTLEFIELD, actor, "Misty Rainforest", 2);
        activateAbility(1, MAIN, actor, "{T}, Pay 1 life, Sacrifice");
        addTarget(actor, "Dryad Arbor");
        addTarget(actor, TestPlayer.TARGET_SKIP);
        waitStackResolved(1, MAIN, actor);
        activateAbility(1, MAIN, actor, "{T}, Pay 1 life, Sacrifice");
        addTarget(actor, "Forest");
        addTarget(actor, TestPlayer.TARGET_SKIP);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(actor, "Dryad Arbor", 0);
        assertPermanentCount(actor, "Forest", 1);
        assertLibraryCount(actor, "Dryad Arbor", 1);
        assertLibraryCount(actor, "Forest", 0);
        assertGraveyardCount(actor, "Misty Rainforest", 2);
        assertLife(actor, 18);
        assertTrue(currentGame.getStack().isEmpty());
        JsonObject result = new JsonObject();
        result.addProperty("library_creature", "Library");
        result.addProperty("library_noncreature", "Battlefield");
        result.addProperty("fetch_life", currentGame.getPlayer(actor.getId()).getLife());
        write("library-entry", result);
    }

    private static JsonObject casts(boolean legal) {
        JsonObject result = new JsonObject();
        result.addProperty("graveyard_cast", legal);
        result.addProperty("library_cast", legal);
        return result;
    }

    private void write(String test, JsonObject result) throws Exception {
        Files.write(Paths.get(System.getProperty("magicai.cage.output"),
                test + (mirrored ? "-Two.json" : "-One.json")),
                new Gson().toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
