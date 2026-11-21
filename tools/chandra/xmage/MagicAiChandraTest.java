package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.dynamicvalue.common.GetXValue;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.command.Emblem;
import mage.game.permanent.Permanent;
import mage.game.stack.StackAbility;
import mage.game.stack.StackObject;
import mage.players.ManaPool;
import mage.players.Player;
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
import java.util.List;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiChandraTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String CHANDRA = "Chandra, Chill of Compliance";
    private static final String CAGE = "Grafdigger's Cage";
    private static final String ORNITHOPTER = "Ornithopter";
    private static final String PLUS_MANA = "+1: Add {U}";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject trace = new JsonObject();
    private TestPlayer a;
    private TestPlayer b;

    public MagicAiChandraTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty("magicai.chandra.input"))),
                StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<Object[]>();
        JsonParser.parseString(input).getAsJsonArray().forEach(row -> {
            JsonObject window = row.getAsJsonObject();
            for (boolean mirrored : new boolean[]{false, true}) {
                rows.add(new Object[]{window.get("name").getAsString(), window, mirrored});
            }
        });
        return rows;
    }

    private String ability() {
        return window.get("ability").getAsString();
    }

    private static List<String> names(Iterable<Card> cards) {
        List<String> names = new ArrayList<String>();
        cards.forEach(card -> names.add(card.getName()));
        names.sort(null);
        return names;
    }

    private Permanent permanent(Game game, String name) {
        return game.getBattlefield().getAllActivePermanents().stream()
                .filter(p -> p.getName().equals(name)).findFirst().orElse(null);
    }

    private JsonObject state(Game game) {
        Player actor = game.getPlayer(a.getId());
        JsonObject state = new JsonObject();
        Permanent walker = permanent(game, CHANDRA);
        state.addProperty("loyalty", walker == null ? 0 : walker.getCounters(game).getCount(CounterType.LOYALTY));
        state.addProperty("stack", game.getStack().size());
        state.addProperty("library", actor.getLibrary().size());
        state.addProperty("emblems", game.getState().getCommand().stream()
                .filter(object -> object instanceof Emblem && object.getControllerId().equals(actor.getId())).count());
        state.add("hand", JSON.toJsonTree(names(actor.getHand().getCards(game))));
        state.add("graveyard", JSON.toJsonTree(names(actor.getGraveyard().getCards(game))));
        state.add("exile", JSON.toJsonTree(names(game.getExile().getAllCards(game).stream()
                .filter(card -> card.getOwnerId().equals(actor.getId())).collect(Collectors.toList()))));
        JsonObject targetState = null;
        if (window.has("target")) {
            Permanent target = permanent(game, window.get("target").getAsString());
            assertNotNull(target);
            targetState = new JsonObject();
            targetState.addProperty("tapped", target.isTapped());
            targetState.addProperty("stun", target.getCounters(game).getCount(CounterType.STUN));
        }
        state.add("target", targetState);
        return state;
    }

    private static int conditionalBlue(ManaPool pool) {
        return pool.getConditionalMana().stream().mapToInt(mana -> mana.getBlue()).sum();
    }

    private void capture(Game game) {
        boolean emblem = ability().equals("emblem");
        if (game.getTurnNum() != (emblem ? 7 : 1) || game.getTurnStepType() != MAIN) return;
        StackObject top = game.getStack().getFirstOrNull();
        if (!trace.has("activation")) {
            if (!(top instanceof StackAbility)) return;
            Card source = game.getCard(top.getSourceId());
            if (source == null || !CHANDRA.equals(source.getName())) return;
            trace.add("activation", state(game));
            if (ability().equals("stun")) {
                Ability activation = top.getStackAbility();
                trace.addProperty("x", GetXValue.instance.calculate(game, activation, null));
                assertEquals(window.get("target").getAsString(),
                        game.getPermanent(activation.getFirstTarget()).getName());
            }
            return;
        }
        if (ability().equals("mana")) {
            ManaPool pool = game.getPlayer(a.getId()).getManaPool();
            if (top == null && !trace.has("resolved_blue")) {
                int blue = conditionalBlue(pool);
                assertEquals(1, blue);
                assertEquals(0, pool.getBlue());
                trace.addProperty("resolved_blue", blue);
            } else if (top != null && top.getName().equals(CAGE) && !trace.has("cast")) {
                assertEquals(0, conditionalBlue(pool));
                trace.add("cast", state(game));
            }
        } else if (ability().equals("stun") && top == null && !trace.has("resolved")) {
            trace.add("resolved", state(game));
        } else if (emblem) {
            if (top == null && !trace.has("emblem")) {
                trace.add("emblem", state(game));
            } else if (game.getStack().size() == 2 && !trace.has("cast")) {
                assertTrue(top instanceof StackAbility);
                trace.add("cast", state(game));
            } else if (top != null && top.getName().equals(ORNITHOPTER) && trace.has("cast") && !trace.has("drawn")) {
                trace.add("drawn", state(game));
            }
        }
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override public boolean priority(Game game) {
            capture(game);
            return super.priority(game);
        }

        @Override public Player.SurveilResult doSurveil(int value, Ability source, Game game) {
            assertEquals(1, value);
            assertEquals(a.getId(), getId());
            assertFalse(trace.has("looked_at"));
            trace.addProperty("looked_at", getLibrary().getCards(game).get(0).getName());
            return super.doSurveil(value, source, game);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    @Test public void chandra() throws Exception {
        a = mirrored ? playerB : playerA;
        b = mirrored ? playerA : playerB;
        activePlayer = a;
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Forest", 8);
        addCard(Zone.LIBRARY, b, "Mountain", 8);
        addCard(Zone.BATTLEFIELD, a, CHANDRA);
        switch (ability()) {
            case "surveil":
                String top = window.get("top").getAsString();
                addCard(Zone.LIBRARY, a, top);
                addCard(Zone.GRAVEYARD, a, "Lightning Bolt");
                if (window.has("replacement")) addCard(Zone.BATTLEFIELD, b, "Dauthi Voidwalker");
                activateAbility(1, MAIN, a, "+1: Surveil 1");
                addTarget(a, window.get("bury").getAsBoolean() ? top : TestPlayer.TARGET_SKIP);
                setStopAt(1, PhaseStep.BEGIN_COMBAT);
                break;
            case "mana":
                addCard(Zone.HAND, a, CAGE);
                addCard(Zone.HAND, a, "Delver of Secrets");
                activateAbility(1, MAIN, a, PLUS_MANA);
                waitStackResolved(1, MAIN, a);
                castSpell(1, MAIN, a, CAGE);
                setStopAt(1, PhaseStep.BEGIN_COMBAT);
                break;
            case "stun":
                String target = window.get("target").getAsString();
                addCard(Zone.BATTLEFIELD, b, target);
                addCard(Zone.BATTLEFIELD, b, "Forest");
                activateAbility(1, MAIN, a, "-X: Tap target artifact or creature", target);
                setChoice(a, "X=" + window.get("x").getAsInt());
                setStopAt(2, PhaseStep.UPKEEP);
                break;
            case "emblem":
                addCard(Zone.HAND, a, ORNITHOPTER);
                for (int turn : new int[]{1, 3, 5}) activateAbility(turn, MAIN, a, PLUS_MANA);
                activateAbility(7, MAIN, a, "-6: You get an emblem");
                waitStackResolved(7, MAIN, a);
                castSpell(7, MAIN, a, ORNITHOPTER);
                setStopAt(7, PhaseStep.BEGIN_COMBAT);
                break;
            default: fail("unknown window");
        }
        setStrictChooseMode(true);
        execute();
        assertTrue(trace.has("activation"));
        trace.add(ability().equals("stun") ? "after_untap" : "final", state(currentGame));
        Files.write(Paths.get(System.getProperty("magicai.chandra.output"),
                window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json")),
                trace.toString().getBytes(StandardCharsets.UTF_8));
    }
}
