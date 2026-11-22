package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.ActivatedAbility;
import mage.cards.Card;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.WatcherScope;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.events.GameEvent;
import mage.game.permanent.Permanent;
import mage.game.stack.StackAbility;
import mage.game.stack.StackObject;
import mage.players.Player;
import mage.watchers.Watcher;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

/** Records the printed abilities at native priority and payment boundaries. */
@RunWith(Parameterized.class)
public class MagicAiNihilSpellbombTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.spellbomb.";
    private static final String CARD = "Nihil Spellbomb";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject trace = new JsonObject();
    private final Map<UUID, Integer> targetedGraveyard = new LinkedHashMap<>();
    private final List<Boolean> decisions = new ArrayList<>();
    private TestPlayer a;
    private TestPlayer b;
    private TestPlayer target;
    private UUID source;
    private int battlefieldStamp;

    public MagicAiNihilSpellbombTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))),
                StandardCharsets.UTF_8);
        JsonParser.parseString(input).getAsJsonArray().forEach(entry -> {
            JsonObject window = entry.getAsJsonObject();
            for (boolean mirrored : new boolean[]{false, true}) {
                rows.add(new Object[]{window.get("name").getAsString(), window, mirrored});
            }
        });
        return rows;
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

        @Override public boolean chooseUse(Outcome outcome, String message, Ability ability, Game game) {
            if (source != null && source.equals(ability.getSourceId())) {
                assertEquals(a.getId(), getId());
                assertTrue(message, message.contains("{B}"));
                assertTrue(trace.has("queued"));
                boolean choice = super.chooseUse(outcome, message, ability, game);
                decisions.add(choice);
                return choice;
            }
            return super.chooseUse(outcome, message, ability, game);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    public static final class TapTrace extends Watcher {
        private final UUID source;
        private int count;

        TapTrace(UUID source) { super(WatcherScope.GAME); this.source = source; }

        @Override public void watch(GameEvent event, Game game) {
            if (event.getType() == GameEvent.EventType.TAPPED && source.equals(event.getTargetId())) count++;
        }
    }

    private boolean flag(String key) {
        return window.has(key) && window.get(key).getAsBoolean();
    }

    private boolean triggerExpected() {
        return !window.get("payment").getAsString().equals("None");
    }

    private static List<String> names(Iterable<Card> cards) {
        List<String> names = new ArrayList<>();
        cards.forEach(card -> names.add(card.getName()));
        names.sort(null);
        return names;
    }

    private JsonObject state(Game game) {
        JsonObject row = new JsonObject();
        List<Player> players = Arrays.asList(game.getPlayer(a.getId()), game.getPlayer(b.getId()));
        List<String> labels = new ArrayList<>();
        for (StackObject entry : game.getStack()) {
            assertTrue(entry instanceof StackAbility);
            assertEquals(source, entry.getSourceId());
            assertEquals(a.getId(), entry.getControllerId());
            Ability ability = entry.getStackAbility();
            if (ability instanceof ActivatedAbility) {
                assertEquals(target.getId(), ability.getFirstTarget());
                assertEquals(0, ability.getManaCostsToPay().getPayment().count());
                labels.add(target == a ? "ExileSelf" : "ExileOpponent");
            } else {
                assertTrue(ability.getTargets().isEmpty());
                labels.add("Draw");
            }
        }
        row.add("stack_top_first", JSON.toJsonTree(labels));
        row.add("graveyards", JSON.toJsonTree(players.stream().map(p -> names(p.getGraveyard().getCards(game)))
                .collect(Collectors.toList())));
        row.add("exile", JSON.toJsonTree(players.stream().map(p -> game.getExile().getAllCards(game).stream()
                .filter(c -> c.getOwnerId().equals(p.getId())).map(Card::getName).sorted()
                .collect(Collectors.toList())).collect(Collectors.toList())));
        row.add("hand_sizes", JSON.toJsonTree(players.stream().map(p -> p.getHand().size())
                .collect(Collectors.toList())));
        row.add("library_sizes", JSON.toJsonTree(players.stream().map(p -> p.getLibrary().size())
                .collect(Collectors.toList())));
        row.addProperty("swamp_tapped", game.getBattlefield().getAllActivePermanents().stream()
                .anyMatch(p -> p.getControllerId().equals(a.getId()) && p.getName().equals("Swamp") && p.isTapped()));
        return row;
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        StackObject top = game.getStack().getFirstOrNull();
        if (!trace.has("before") && top == null) {
            Permanent permanent = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(p -> p.getName().equals(CARD)).findFirst().orElseThrow(AssertionError::new);
            source = permanent.getId();
            battlefieldStamp = permanent.getZoneChangeCounter(game);
            assertEquals(a.getId(), permanent.getControllerId());
            assertFalse(permanent.isTapped());
            if (target != null) {
                Ability ability = permanent.getAbilities(game).getActivatedAbilities(Zone.BATTLEFIELD).stream()
                        .filter(activated -> activated.getTargets().size() == 1)
                        .findFirst().orElseThrow(AssertionError::new).copy();
                ability.setControllerId(a.getId());
                assertTrue(ability.getTargets().get(0).canTarget(a.getId(), ability, game));
                assertTrue(ability.getTargets().get(0).canTarget(b.getId(), ability, game));
            }
            game.getState().addWatcher(new TapTrace(source));
            trace.add("before", state(game));
        }
        if (!trace.has("queued") && top instanceof StackAbility && source.equals(top.getSourceId())) {
            if (triggerExpected() && top.getStackAbility() instanceof ActivatedAbility) {
                // The action returned before XMage's next priority-boundary trigger check.
                assertEquals(1, game.getStack().size());
                return;
            }
            assertNull(game.getPermanent(source));
            assertEquals(flag("leyline") ? Zone.EXILED : Zone.GRAVEYARD, game.getState().getZone(source));
            assertNotEquals(battlefieldStamp, game.getState().getZoneChangeCounter(source));
            assertNotEquals(source, top.getId());
            assertEquals((target == null ? 0 : 1) + (triggerExpected() ? 1 : 0), game.getStack().size());
            assertTrue(decisions.isEmpty());
            trace.add("queued", state(game));
            if (target != null) {
                game.getPlayer(target.getId()).getGraveyard().getCards(game).forEach(c ->
                        targetedGraveyard.put(c.getId(), c.getZoneChangeCounter(game)));
            }
        }
        if (trace.has("queued") && triggerExpected() && !trace.has("after_payment")
                && game.getStack().size() == (target == null ? 0 : 1)) {
            trace.add("after_payment", state(game));
        }
    }

    @Test public void spellbomb() throws Exception {
        a = mirrored ? playerB : playerA;
        b = mirrored ? playerA : playerB;
        activePlayer = a;
        boolean destroy = window.get("move").getAsString().equals("Destroy");
        if (!destroy) target = window.get("target").getAsString().equals("Activator") ? a : b;
        String payment = window.get("payment").getAsString();
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.BATTLEFIELD, a, CARD);
        addCard(Zone.LIBRARY, a, "Forest");
        addCard(Zone.LIBRARY, b, "Island");
        addCard(Zone.HAND, a, "Mountain");
        addCard(Zone.HAND, b, "Swamp");
        addCard(Zone.GRAVEYARD, a, "Brainstorm");
        if (!flag("empty_opponent")) {
            addCard(Zone.GRAVEYARD, b, "Ponder");
            addCard(Zone.GRAVEYARD, b, "Grizzly Bears");
        }
        if (payment.equals("Pay") || payment.equals("Decline")) addCard(Zone.BATTLEFIELD, a, "Swamp");
        if (flag("leyline")) addCard(Zone.BATTLEFIELD, b, "Leyline of the Void");
        if (destroy) {
            addCard(Zone.HAND, b, "Disenchant");
            addCard(Zone.BATTLEFIELD, b, "Plains", 2);
            castSpell(1, MAIN, b, "Disenchant", CARD);
        } else {
            activateAbility(1, MAIN, a, "{T}, Sacrifice", target);
        }
        if (triggerExpected()) setChoice(a, payment.equals("Pay"));
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(trace.has("before") && trace.has("queued"));
        assertEquals(triggerExpected(), trace.has("after_payment"));
        assertEquals(triggerExpected() ? Collections.singletonList(payment.equals("Pay")) : Collections.emptyList(),
                decisions);
        Game game = currentGame;
        assertTrue(game.getStack().isEmpty());
        assertEquals(destroy ? 0 : 1, game.getState().getWatcher(TapTrace.class).count);
        assertHandCount(a, "Forest", payment.equals("Pay") ? 1 : 0);
        targetedGraveyard.forEach((id, stamp) -> {
            assertEquals(Zone.EXILED, game.getState().getZone(id));
            assertNotEquals(stamp.intValue(), game.getState().getZoneChangeCounter(id));
        });
        trace.add("final", state(game));
        String name = window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Path output = Paths.get(System.getProperty(IO + "output"), name);
        Files.write(output, JSON.toJson(trace).getBytes(StandardCharsets.UTF_8));
    }
}
