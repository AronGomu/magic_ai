package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.keyword.CrewAbility;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.StackAbility;
import mage.game.stack.StackObject;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiUnlicensedHearseTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String HEARSE = "Unlicensed Hearse";
    private static final String PILOT = "Pashalik Mons";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private final JsonObject window;
    private final boolean mirrored;
    private TestPlayer a;
    private TestPlayer b;
    private UUID hearse;
    private JsonObject announcement;
    private JsonObject afterExile;
    private JsonObject crewAnnouncement;
    private JsonObject afterCrew;

    public MagicAiUnlicensedHearseTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty("magicai.hearse.input"))),
                StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(input).getAsJsonArray().forEach(row -> {
            JsonObject window = row.getAsJsonObject();
            for (boolean mirrored : new boolean[]{false, true}) {
                rows.add(new Object[]{window.get("name").getAsString(), window, mirrored});
            }
        });
        return rows;
    }

    private boolean enabled(String key) {
        return window.has(key) && window.get(key).getAsBoolean();
    }

    private JsonObject state(Game game) {
        JsonObject result = new JsonObject();
        List<List<String>> graveyards = new ArrayList<>();
        List<List<String>> exile = new ArrayList<>();
        for (TestPlayer p : Arrays.asList(a, b)) {
            graveyards.add(game.getPlayer(p.getId()).getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            exile.add(game.getExile().getAllCards(game).stream()
                    .filter(card -> card.getOwnerId().equals(p.getId()))
                    .map(Card::getName).sorted().collect(Collectors.toList()));
        }
        Permanent current = game.getPermanent(hearse);
        JsonObject vehicle = null;
        if (current != null) {
            vehicle = new JsonObject();
            vehicle.addProperty("tapped", current.isTapped());
            vehicle.addProperty("artifact", current.isArtifact(game));
            vehicle.addProperty("vehicle", current.hasSubtype(SubType.VEHICLE, game));
            vehicle.addProperty("creature", current.isCreature(game));
            vehicle.add("stats", JSON.toJsonTree(current.isCreature(game)
                    ? Arrays.asList(current.getPower().getValue(), current.getToughness().getValue()) : null));
        }
        Permanent pilot = game.getBattlefield().getAllActivePermanents().stream()
                .filter(p -> p.getName().equals(PILOT)).findFirst().orElseThrow(AssertionError::new);
        result.add("hearse", vehicle);
        result.addProperty("pilot_tapped", pilot.isTapped());
        result.addProperty("stack_size", game.getStack().size());
        result.add("graveyard", JSON.toJsonTree(graveyards));
        result.add("exile", JSON.toJsonTree(exile));
        return result;
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        StackObject top = game.getStack().getFirstOrNull();
        if (top == null && announcement != null) {
            if (crewAnnouncement == null) {
                afterExile = state(game);
            } else {
                afterCrew = state(game);
            }
        }
        if (!(top instanceof StackAbility) || !top.getControllerId().equals(a.getId())) return;
        Card card = game.getCard(top.getSourceId());
        if (card == null || !card.getName().equals(HEARSE)) return;
        hearse = card.getId();
        Ability ability = top.getStackAbility();
        if (ability instanceof CrewAbility) {
            if (crewAnnouncement == null) crewAnnouncement = state(game);
        } else if (announcement == null) {
            assertEquals(1, game.getStack().size());
            JsonObject value = new JsonObject();
            List<String> targets = ability.getTargets().get(0).getTargets().stream()
                    .map(game::getCard).map(Card::getName).sorted().collect(Collectors.toList());
            value.add("targets", JSON.toJsonTree(targets));
            value.add("state", state(game));
            announcement = value;
        }
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }
        @Override public boolean priority(Game game) {
            capture(game);
            boolean acted = super.priority(game);
            capture(game);
            return acted;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    @Test public void unlicensedHearse() throws Exception {
        a = mirrored ? playerB : playerA;
        b = mirrored ? playerA : playerB;
        activePlayer = a;
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Mountain", 4);
        addCard(Zone.LIBRARY, b, "Forest", 4);
        addCard(Zone.BATTLEFIELD, a, HEARSE);
        addCard(Zone.BATTLEFIELD, a, PILOT);
        if (!enabled("empty_graveyards")) {
            addCard(Zone.GRAVEYARD, a, "Preordain");
            addCard(Zone.GRAVEYARD, b, "Ornithopter");
            addCard(Zone.GRAVEYARD, b, "Ponder");
        }
        String[] targets = JSON.fromJson(window.getAsJsonArray("targets"), String[].class);
        String exile = "{T}: Exile up to two target cards";
        if (targets.length == 0) {
            activateAbility(1, MAIN, a, exile);
            addTarget(a, TestPlayer.TARGET_SKIP);
        } else {
            activateAbility(1, MAIN, a, exile, targets);
        }
        String response = window.has("response") ? window.get("response").getAsString() : "";
        switch (response) {
            case "vacuum":
                addCard(Zone.BATTLEFIELD, b, "Ghost Vacuum");
                activateAbility(1, MAIN, b, "{T}: Exile target card", "Ornithopter");
                break;
            case "crypt":
                addCard(Zone.BATTLEFIELD, b, "Tormod's Crypt");
                activateAbility(1, MAIN, b, "{T}, Sacrifice", b);
                break;
            case "destroy":
                addCard(Zone.BATTLEFIELD, b, "Plains", 2);
                addCard(Zone.HAND, b, "Disenchant");
                castSpell(1, MAIN, b, "Disenchant", HEARSE);
                break;
            default: break;
        }
        if (enabled("crew")) {
            waitStackResolved(1, MAIN, a);
            activateAbility(1, MAIN, a, "Crew 2");
            setChoice(a, PILOT);
        }
        setStrictChooseMode(true);
        if (enabled("cleanup")) {
            setStopAt(2, PhaseStep.UPKEEP);
        } else {
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
        }
        execute();
        assertNotNull(announcement);
        assertNotNull(afterExile);
        if (enabled("crew")) {
            assertNotNull(crewAnnouncement);
            assertNotNull(afterCrew);
        }
        assertTrue(currentGame.getStack().isEmpty());
        JsonObject trace = new JsonObject();
        trace.add("exile_announcement", announcement);
        trace.add("after_exile", afterExile);
        trace.add("crew_announcement", crewAnnouncement);
        trace.add("final", enabled("crew") ? afterCrew : afterExile);
        trace.add("after_cleanup", enabled("cleanup") ? state(currentGame) : null);
        Files.write(Paths.get(System.getProperty("magicai.hearse.output"),
                window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json")),
                trace.toString().getBytes(StandardCharsets.UTF_8));
    }
}
