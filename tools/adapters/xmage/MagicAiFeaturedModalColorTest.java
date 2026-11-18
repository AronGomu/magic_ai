package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import mage.abilities.Ability;
import mage.abilities.Mode;
import mage.abilities.Modes;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackObject;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Collection;
import java.util.Locale;
import java.util.UUID;
import java.util.function.Consumer;

import static org.junit.Assert.*;

/** Project-original color cases. Run original cards, modes and target validation. */
@RunWith(Parameterized.class)
public class MagicAiFeaturedModalColorTest extends CardTestPlayerBase {
    private static final String PAINTER = "Painter's Servant";
    private static final String BAUBLE = "Mishra's Bauble";
    private final String blast;
    private final int mode;
    private final boolean removePainter;
    private final String targetName;
    private final JsonObject projection = new JsonObject();
    private UUID targetId;
    private boolean matchedBeforeResolution;

    @Parameterized.Parameters(name = "{0}-{1}-remove:{2}")
    public static Collection<Object[]> cases() {
        Collection<Object[]> cases = new ArrayList<>();
        for (String card : new String[]{"Hydroblast", "Pyroblast"}) {
            for (int mode = 0; mode <= 1; mode++) {
                for (boolean remove : new boolean[]{false, true}) {
                    cases.add(new Object[]{card, mode, remove});
                }
            }
        }
        return cases;
    }

    public MagicAiFeaturedModalColorTest(String blast, int mode, boolean removePainter) {
        this.blast = blast;
        this.mode = mode;
        this.removePainter = removePainter;
        this.targetName = mode == 0 ? BAUBLE : "Forest";
    }

    private interface SelectMode {
        Mode choose(Modes modes, Ability source, Game game);
    }

    private static final class TracePlayer extends TestPlayer {
        private final Consumer<Game> capture;
        private final SelectMode select;

        TracePlayer(String name, RangeOfInfluence range, Consumer<Game> capture, SelectMode select) {
            super(new TestComputerPlayer(name, range));
            this.capture = capture;
            this.select = select;
        }

        TracePlayer(TracePlayer player) {
            super(player);
            this.capture = player.capture;
            this.select = player.select;
        }

        @Override public boolean priority(Game game) {
            capture.accept(game);
            boolean acted = super.priority(game);
            capture.accept(game);
            return acted;
        }

        @Override public Mode chooseMode(Modes modes, Ability source, Game game) {
            return select.choose(modes, source, game);
        }

        @Override public TestPlayer copy() {
            return new TracePlayer(this);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new TracePlayer(name, range, this::capture, this::chooseMode);
    }

    private Mode chooseMode(Modes modes, Ability source, Game game) {
        assertEquals(blast, game.getCard(source.getSourceId()).getName());
        assertEquals(playerB.getId(), source.getControllerId());
        UUID wanted = modes.getModeId(mode + 1);
        for (Mode candidate : modes.getAvailableModes(source, game)) {
            if (candidate.getId().equals(wanted)) {
                projection.addProperty("actor", "Two");
                projection.addProperty("mode", mode);
                return candidate;
            }
        }
        throw new AssertionError("Expected native mode " + mode);
    }

    private void capture(Game game) {
        for (StackObject object : game.getStack()) {
            if (!(object instanceof Spell) || !object.getName().equals(blast)) {
                continue;
            }
            Spell cast = (Spell) object;
            UUID selected = cast.getSpellAbility().getFirstTarget();
            if (selected == null) {
                continue;
            }
            mage.MageObject target = mode == 0 ? game.getStack().getSpell(selected) : game.getPermanent(selected);
            assertNotNull(target);
            assertEquals(targetName, target.getName());
            boolean matches = blast.equals("Hydroblast") ? target.getColor(game).isRed() : target.getColor(game).isBlue();
            if (targetId == null) {
                targetId = selected;
                projection.addProperty("target", target.getName());
                projection.addProperty("matched_at_cast", matches);
                String fundingLand = blast.equals("Hydroblast") ? "Island" : "Mountain";
                boolean spent = false;
                for (Permanent permanent : game.getBattlefield().getAllActivePermanents(playerB.getId())) {
                    spent |= permanent.getName().equals(fundingLand) && permanent.isTapped();
                }
                assertTrue("Blast mana source tapped on cast", spent);
            } else {
                assertEquals(targetId, selected);
            }
            matchedBeforeResolution = matches;
        }
    }

    @Test public void colorIsCheckedDuringResolution() throws Exception {
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.BATTLEFIELD, playerB, blast.equals("Hydroblast") ? "Island" : "Mountain");
        addCard(Zone.HAND, playerA, PAINTER);
        addCard(Zone.HAND, playerA, "Swords to Plowshares");
        addCard(Zone.HAND, playerB, blast);
        addCard(mode == 0 ? Zone.HAND : Zone.BATTLEFIELD, playerA, targetName);
        // Later turn guarantees the chosen-color effect is active before the
        // target and blast are announced.
        addCard(Zone.LIBRARY, playerA, "Plains", 8);
        addCard(Zone.LIBRARY, playerB, "Plains", 8);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, PAINTER);
        setChoice(playerA, blast.equals("Hydroblast") ? "Red" : "Blue");
        if (mode == 0) {
            castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, BAUBLE);
            castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerB, blast, BAUBLE, BAUBLE);
        } else {
            castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerB, blast, targetName);
        }
        if (removePainter) {
            castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Swords to Plowshares", PAINTER, blast);
        }
        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.BEGIN_COMBAT);
        execute();
        assertNotNull("Missed actual stack target", targetId);
        assertTrue(projection.get("matched_at_cast").getAsBoolean());
        assertEquals(!removePainter, matchedBeforeResolution);
        projection.addProperty("matched_at_resolution", matchedBeforeResolution);
        if (removePainter) {
            assertExileCount(playerA, PAINTER, 1);
            assertPermanentCount(playerA, targetName, 1);
        } else {
            assertGraveyardCount(playerA, targetName, 1);
        }
        assertGraveyardCount(playerB, blast, 1);
        assertLife(playerA, removePainter ? 21 : 20);
        assertLife(playerB, 20);
        projection.addProperty("painter_exiled", removePainter);
        projection.addProperty("target_zone", removePainter ? "Battlefield" : "Graveyard");
        projection.addProperty("blast_in_graveyard", true);
        projection.add("life", new Gson().toJsonTree(new int[]{currentGame.getPlayer(playerA.getId()).getLife(),
            currentGame.getPlayer(playerB.getId()).getLife()}));
        Path out = Paths.get(System.getProperty("magicai.output"));
        String name = blast.toLowerCase(Locale.ROOT) + "-" + mode + (removePainter ? "-lose-color" : "-keep-color");
        Files.write(out.resolve(name + ".projection.json"), new Gson().toJson(projection).getBytes(StandardCharsets.UTF_8));
    }
}
