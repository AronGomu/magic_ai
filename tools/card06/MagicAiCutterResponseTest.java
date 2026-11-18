package org.mage.test.magicai;

import com.google.gson.*;
import mage.abilities.Ability;
import mage.abilities.Mode;
import mage.abilities.Modes;
import mage.abilities.keyword.HasteAbility;
import mage.abilities.keyword.ProwessAbility;
import mage.abilities.keyword.TrampleAbility;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.watchers.common.CastSpellLastTurnWatcher;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.Arrays;
import java.util.List;
import java.util.Locale;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

/** Authored response branches using the pinned native definitions and turn script. */
@RunWith(Parameterized.class)
public class MagicAiCutterResponseTest extends CardTestPlayerBase {
    private static final String CUTTER = "Cori-Steel Cutter";
    private static final String BOLT = "Lightning Bolt";
    private static final Gson JSON = new GsonBuilder().serializeNulls().setPrettyPrinting().create();
    private final String branch;
    private final JsonObject trace = new JsonObject();

    @Parameterized.Parameters(name = "{0}")
    public static Object[] cases() {
        return new String[]{"destroy", "counter"};
    }

    public MagicAiCutterResponseTest(String branch) {
        this.branch = branch;
    }

    private static class TracePlayer extends TestPlayer {
        private final MagicAiCutterResponseTest test;

        TracePlayer(String name, RangeOfInfluence range, MagicAiCutterResponseTest test) {
            super(new TestComputerPlayer(name, range));
            this.test = test;
        }

        TracePlayer(TracePlayer other) {
            super(other);
            test = other.test;
        }

        @Override
        public TestPlayer copy() {
            return new TracePlayer(this);
        }

        @Override
        public boolean priority(Game game) {
            test.capture(game);
            return super.priority(game);
        }

        @Override
        public Mode chooseMode(Modes modes, Ability source, Game game) {
            assertEquals(test.playerB.getId(), getId());
            assertEquals("Abrade", source.getSourceObject(game).getName());
            Mode selected = modes.getAvailableModes(source, game).stream()
                    .filter(mode -> mode.getId().equals(modes.getModeId(2)))
                    .findFirst().orElseThrow(() -> new AssertionError("Abrade artifact mode unavailable"));
            assertFalse(test.trace.has("mode"));
            test.trace.add("mode", JSON.toJsonTree(Arrays.asList("Two", 1)));
            return selected;
        }

        @Override
        public boolean chooseUse(Outcome outcome, String message, Ability source, Game game) {
            if (message.startsWith("Attach ")) {
                assertEquals(test.playerA.getId(), getId());
                assertEquals(CUTTER, source.getSourceObject(game).getName());
                List<Permanent> monks = test.monks(game);
                assertEquals(1, monks.size());
                assertFalse(test.trace.has("attach"));
                test.trace.add("attach", JSON.toJsonTree(Arrays.asList("One", CUTTER, monks.get(0).getName(), true)));
                return true;
            }
            return super.chooseUse(outcome, message, source, game);
        }

        @Override
        public boolean chooseUse(Outcome outcome, String message, String second, String yes,
                                 String no, Ability source, Game game) {
            if (message.equals("Pay {1}?")) {
                assertEquals(test.playerA.getId(), getId());
                assertFalse(test.trace.has("tax"));
                test.trace.add("tax", JSON.toJsonTree(Arrays.asList("One", 1, false)));
                return false;
            }
            return super.chooseUse(outcome, message, second, yes, no, source, game);
        }
    }

    @Override
    protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new TracePlayer(name, range, this);
    }

    private List<Permanent> monks(Game game) {
        return game.getBattlefield().getAllActivePermanents().stream()
                .filter(Permanent::isToken)
                .collect(Collectors.toList());
    }

    private void capture(Game game) {
        if (game.getStep().getType() != PhaseStep.PRECOMBAT_MAIN) {
            return;
        }
        CastSpellLastTurnWatcher watcher = game.getState().getWatcher(CastSpellLastTurnWatcher.class);
        int casts = watcher.getAmountOfSpellsPlayerCastOnCurrentTurn(playerA.getId());
        int replies = watcher.getAmountOfSpellsPlayerCastOnCurrentTurn(playerB.getId());
        int size = game.getStack().size();
        if (casts != 2) {
            return;
        }
        String point;
        if (replies == 0 && size == 2) {
            point = "flurry";
        } else if (replies == 1 && size == 3) {
            point = "response";
        } else if (replies == 1 && size == (branch.equals("destroy") ? 2 : 1) && monks(game).isEmpty()) {
            point = "response_resolved";
        } else if (replies == 1 && size == 0 && !monks(game).isEmpty()) {
            point = "finished";
        } else {
            return;
        }
        if (trace.has(point)) {
            return;
        }
        JsonObject state = new JsonObject();
        state.add("counts", JSON.toJsonTree(Arrays.asList(casts, replies)));
        state.add("life", JSON.toJsonTree(Arrays.asList(game.getPlayer(playerA.getId()).getLife(), game.getPlayer(playerB.getId()).getLife())));
        state.addProperty("stack_size", size);
        state.addProperty("cutter_on_board", game.getBattlefield().getAllActivePermanents().stream().anyMatch(p -> p.getName().equals(CUTTER)));
        state.addProperty("bolts_in_graveyard", game.getPlayer(playerA.getId()).getGraveyard().getCards(game).stream()
                .filter(c -> c.getName().equals(BOLT)).count());
        JsonArray tokenStates = new JsonArray();
        for (Permanent token : monks(game)) {
            assertEquals(playerA.getId(), token.getControllerId());
            assertEquals(playerA.getId(), token.getOwnerId());
            assertTrue(token.isCreature(game));
            assertTrue(token.getColor(game).isWhite());
            assertTrue(token.hasSubtype(SubType.MONK, game));
            boolean prowess = token.getAbilities().stream().anyMatch(ProwessAbility.class::isInstance);
            tokenStates.add(JSON.toJsonTree(Arrays.asList(token.getName(), token.getPower().getValue(),
                    token.getToughness().getValue(), prowess, token.hasAbility(HasteAbility.getInstance(), game),
                    token.hasAbility(TrampleAbility.getInstance(), game))));
        }
        state.add("tokens", tokenStates);
        trace.add(point, state);
    }

    @Test
    public void secondSpellResponses() throws Exception {
        JsonObject input = JsonParser.parseString(new String(Files.readAllBytes(Paths.get(
                System.getProperty("magicai.card06.input"))), StandardCharsets.UTF_8)).getAsJsonObject();
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
        JsonArray objects = input.getAsJsonObject("setup").getAsJsonArray("objects");
        objects.addAll(input.getAsJsonArray(branch));
        for (JsonElement row : objects) {
            JsonObject object = row.getAsJsonObject();
            addCard(Zone.valueOf(object.get("zone").getAsString().toUpperCase(Locale.ROOT)),
                    object.get("owner").getAsString().equals("One") ? playerA : playerB,
                    object.get("card").getAsString());
        }
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BOLT, playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BOLT, playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB, true);
        if (branch.equals("destroy")) {
            castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Abrade", CUTTER);
        } else {
            castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Daze", BOLT);
            setChoice(playerB, "Cast with alternative cost:");
            setChoice(playerB, "Island");
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        for (String key : Arrays.asList("flurry", "response", "response_resolved", "finished")) {
            assertTrue("Missing " + key + " in " + trace, trace.has(key));
        }
        assertEquals(branch.equals("counter"), trace.has("attach"));
        assertEquals(branch.equals("counter"), trace.has("tax"));
        assertEquals(branch.equals("destroy"), trace.has("mode"));
        Files.write(Paths.get(System.getProperty("magicai.card06.output"), branch + ".json"),
                (JSON.toJson(trace) + "\n").getBytes(StandardCharsets.UTF_8));
    }
}
