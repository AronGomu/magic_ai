package org.mage.test.magicai;

import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import mage.MageObject;
import mage.abilities.Ability;
import mage.abilities.ActivatedAbility;
import mage.abilities.TriggeredAbility;
import mage.abilities.effects.common.DrawCardSourceControllerEffect;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.WatcherScope;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.events.GameEvent;
import mage.game.stack.StackObject;
import mage.players.Player;
import mage.target.Target;
import mage.watchers.Watcher;
import magicai.BaubleDrawRoutingTrace;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.util.ArrayList;
import java.util.Collection;
import java.util.Iterator;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.UUID;
import java.util.stream.Collectors;

import static magicai.BaubleDrawRoutingTrace.*;
import static org.junit.Assert.*;

/** Scripts the same choices in native TestPlayer priority callbacks. */
@RunWith(Parameterized.class)
public class MagicAiBaubleDrawRoutingTest extends CardTestPlayerBase {
    private final String scenario;
    private final boolean mirrored;
    private final List<UUID> sources = new ArrayList<>();
    private final JsonObject pending = new JsonObject();
    private final JsonArray redirectedAttempts = new JsonArray();
    private BaubleDrawRoutingTrace trace;
    private TestPlayer caster;
    private TestPlayer opponent;

    public MagicAiBaubleDrawRoutingTest(String scenario, boolean mirrored) {
        this.scenario = scenario;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={1}")
    public static Collection<Object[]> scenarios() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        for (String name : fixture().getAsJsonObject("cases").keySet()) {
            rows.add(new Object[]{name, false});
            rows.add(new Object[]{name, true});
        }
        return rows;
    }

    private String seat(UUID id) {
        if (playerA.getId().equals(id)) return "One";
        assertEquals(playerB.getId(), id);
        return "Two";
    }

    private static String step(Game game) {
        switch (game.getTurnStepType()) {
            case PRECOMBAT_MAIN: return "PrecombatMain";
            case UPKEEP: return "Upkeep";
            case DRAW: return "Draw";
            default: throw new AssertionError(game.getTurnStepType());
        }
    }

    private int source(Ability ability, Game game) {
        assertEquals(BAUBLE, game.getObject(ability.getSourceId()).getName());
        assertEquals(caster.getId(), ability.getControllerId());
        int ordinal = sources.indexOf(ability.getSourceId()) + 1;
        assertTrue(ordinal > 0);
        return ordinal;
    }

    private JsonObject entry(Ability ability, Game game) {
        JsonObject value = new JsonObject();
        value.addProperty("controller", seat(ability.getControllerId()));
        if (BOWMASTERS.equals(ability.getSourceObject(game).getName())) {
            assertTrue(ability instanceof TriggeredAbility);
            value.addProperty("source", BOWMASTERS);
            value.addProperty("kind", "observer");
            value.addProperty("target", seat(ability.getFirstTarget()));
        } else {
            value.addProperty("source", source(ability, game));
            if (ability instanceof ActivatedAbility) {
                value.addProperty("kind", "look");
                value.addProperty("target", seat(ability.getFirstTarget()));
            } else {
                assertTrue(ability instanceof TriggeredAbility);
                assertTrue(ability.getTargets().isEmpty());
                assertTrue(ability.getEffects().get(0) instanceof DrawCardSourceControllerEffect);
                value.addProperty("kind", "draw");
            }
        }
        return value;
    }

    private JsonArray names(Cards cards, Game game) {
        return JSON.toJsonTree(cards.getCards(game).stream().map(Card::getName)
                .sorted().collect(Collectors.toList())).getAsJsonArray();
    }

    private JsonObject point(Game game) {
        JsonObject point = new JsonObject();
        point.addProperty("turn", game.getTurnNum());
        point.addProperty("active", seat(game.getActivePlayerId()));
        point.addProperty("step", step(game));
        JsonObject players = new JsonObject();
        for (Player player : game.getPlayers().values()) {
            JsonObject board = new JsonObject();
            board.addProperty("life", player.getLife());
            board.add("library", JSON.toJsonTree(player.getLibrary().getCards(game).stream()
                    .map(Card::getName).collect(Collectors.toList())));
            board.add("hand", names(player.getHand(), game));
            board.add("graveyard", names(player.getGraveyard(), game));
            board.add("exile", JSON.toJsonTree(game.getExile().getExileZones().stream()
                    .flatMap(zone -> zone.getCards(game).stream()).filter(c -> c.isOwnedBy(player.getId()))
                    .map(Card::getName).sorted().collect(Collectors.toList())));
            board.add("battlefield", JSON.toJsonTree(game.getBattlefield().getAllActivePermanents(player.getId())
                    .stream().map(p -> p.getName() + "|" + p.isTapped()).sorted().collect(Collectors.toList())));
            board.add("armies", JSON.toJsonTree(game.getBattlefield().getAllActivePermanents(player.getId()).stream()
                    .filter(p -> p.hasSubtype(SubType.ARMY, game))
                    .map(p -> p.getCounters(game).getCount(CounterType.P1P1)).sorted().collect(Collectors.toList())));
            players.add(seat(player.getId()), board);
        }
        point.add("players", players);
        JsonArray stack = new JsonArray();
        Iterator<StackObject> bottomToTop = game.getStack().descendingIterator();
        bottomToTop.forEachRemaining(item -> stack.add(entry(item.getStackAbility(), game)));
        point.add("stack", stack);
        return point;
    }

    private void readPriority(Game game) {
        int turn = game.getTurnNum();
        PhaseStep step = game.getTurnStepType();
        if (trace.expectUpkeepDrawLoss && turn >= 2) {
            assertTrue("unexpected priority in the losing upkeep or afterward",
                    turn == 2 && step == PhaseStep.UPKEEP && !game.getStack().isEmpty());
        }
        if (turn == 1 && step == PhaseStep.PRECOMBAT_MAIN) {
            if (!trace.points.has("initial")) game.getState().addWatcher(new DrawCapture());
            StackObject top = game.getStack().peek();
            if (top != null) {
                UUID id = top.getSourceId();
                assertEquals(BAUBLE, game.getObject(id).getName());
                if (!sources.contains(id)) sources.add(id);
            }
        } else if (!((turn == 2 && (step == PhaseStep.UPKEEP || step == PhaseStep.DRAW))
                || (turn == 3 && step == PhaseStep.DRAW))) return;
        int knownPoints = trace.points.size();
        trace.priority(point(game), sources.size());
        if (trace.points.size() > knownPoints) {
            String key = new ArrayList<>(trace.points.keySet()).get(knownPoints);
            pending.add(key, JSON.toJsonTree(game.getState().getDelayed().stream()
                    .map(ability -> source(ability, game)).collect(Collectors.toList())));
        }
    }

    public static final class DrawCapture extends Watcher {
        private final List<UUID> drawers = new ArrayList<>();
        private final List<UUID> cards = new ArrayList<>();

        DrawCapture() {
            super(WatcherScope.GAME);
        }

        @Override
        public void watch(GameEvent event, Game game) {
            if (event.getType() == GameEvent.EventType.DREW_CARD) {
                drawers.add(event.getPlayerId());
                cards.add(event.getTargetId());
            }
        }
    }

    private final class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) {
            super(new TestComputerPlayer(name, range));
        }

        Observer(Observer other) {
            super(other);
        }

        @Override
        public TestPlayer copy() {
            return new Observer(this);
        }

        @Override
        public boolean priority(Game game) {
            readPriority(game);
            boolean result = super.priority(game);
            readPriority(game);
            return result;
        }

        @Override
        public TriggeredAbility chooseTriggeredAbility(List<TriggeredAbility> abilities, Game game) {
            assertEquals(caster.getId(), getId());
            assertEquals(2, abilities.size());
            trace.orderedDraws(seat(getId()), abilities.stream().map(a -> source(a, game))
                    .collect(Collectors.toList()));
            return abilities.stream().filter(a -> source(a, game) == 1).findFirst().get();
        }

        @Override
        public boolean chooseTarget(Outcome outcome, Target target, Ability ability, Game game) {
            if (ability == null || !BOWMASTERS.equals(ability.getSourceObject(game).getName())) {
                return super.chooseTarget(outcome, target, ability, game);
            }
            assertEquals(ability.getControllerId(), getId());
            assertFalse(target.isNotTarget());
            UUID selected = getId().equals(caster.getId()) ? opponent.getId() : caster.getId();
            Set<UUID> candidates = target.possibleTargets(getId(), ability, game);
            List<String> offered = candidates.stream().filter(id -> game.getPlayer(id) != null)
                    .map(MagicAiBaubleDrawRoutingTest.this::seat).collect(Collectors.toList());
            assertTrue(target.canTarget(getId(), selected, ability, game));
            trace.target(seat(getId()), offered, seat(selected));
            target.addTarget(selected, ability, game);
            assertTrue(target.getTargets().contains(selected));
            return true;
        }

        @Override
        public void lookAtCards(String name, Cards cards, Game game) {
            assertTrue(name, name.contains(BAUBLE));
            assertEquals(caster.getId(), getId());
            assertEquals(1, cards.size());
            Card card = cards.getCards(game).iterator().next();
            trace.look(seat(getId()), seat(card.getOwnerId()), source(game.getStack().peek().getStackAbility(), game),
                    card.getName());
            super.lookAtCards(name, cards, game);
        }

        @Override
        public int chooseReplacementEffect(Map<String, String> effects, Map<String, MageObject> objects, Game game) {
            List<String> offered = effects.keySet().stream().map(id -> objects.get(id).getName())
                    .collect(Collectors.toList());
            return trace.orderReplacement(game.getTurnNum(), step(game), seat(getId()), offered);
        }

        @Override
        public boolean chooseUse(Outcome outcome, String message, Ability ability, Game game) {
            if (ability != null && FAMILIAR.equals(ability.getSourceObject(game).getName())) {
                assertEquals(ability.getControllerId(), getId());
                return trace.confirmSkip(game.getTurnNum(), step(game), seat(getId()), message);
            }
            return super.chooseUse(outcome, message, ability, game);
        }

        @Override
        public int drawCards(int count, Ability ability, Game game, GameEvent original) {
            int drawn = super.drawCards(count, ability, game, original);
            if (trace.expectUpkeepDrawLoss) {
                assertEquals(2, game.getTurnNum());
                assertEquals(PhaseStep.UPKEEP, game.getTurnStepType());
                assertEquals(opponent.getId(), getId());
                assertEquals(getId(), ability.getControllerId());
                assertEquals(THIEF, ability.getSourceObject(game).getName());
                assertEquals(GameEvent.EventType.DRAW_CARD, original.getType());
                assertEquals(caster.getId(), original.getPlayerId());
                int bauble = sources.indexOf(original.getSourceId()) + 1;
                assertTrue(bauble > 0);
                JsonObject attempt = new JsonObject();
                attempt.addProperty("bauble", bauble);
                attempt.addProperty("recipient", seat(getId()));
                attempt.addProperty("requested", count);
                attempt.addProperty("drawn", drawn);
                attempt.addProperty("empty_draw", getLibrary().isEmptyDraw());
                redirectedAttempts.add(attempt);
            }
            return drawn;
        }

        @Override
        public boolean lost(Game game) {
            if (trace.expectUpkeepDrawLoss) {
                assertEquals(opponent.getId(), getId());
                assertTrue(getLibrary().isEmptyDraw());
                assertFalse(game.getPlayer(caster.getId()).getLibrary().isEmptyDraw());
                assertFalse(trace.diagnostics.has("before_loss"));
                trace.diagnostics.add("before_loss", point(game));
            }
            return super.lost(game);
        }
    }

    @Override
    protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    @Test
    public void drawRouting() throws Exception {
        trace = new BaubleDrawRoutingTrace(fixture(), scenario);
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = caster;
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
        for (int i = trace.objects.size() - 1; i >= 0; i--) {
            JsonObject row = trace.objects.get(i);
            TestPlayer owner = "One".equals(row.get("owner").getAsString()) ? caster : opponent;
            Zone zone = Zone.valueOf(row.get("zone").getAsString().toUpperCase(Locale.ROOT));
            addCard(zone, owner, row.get("card").getAsString());
        }
        setLife(caster, trace.setup.getAsJsonArray("life").get(0).getAsInt());
        setLife(opponent, trace.setup.getAsJsonArray("life").get(1).getAsInt());
        for (int i = 0; i < trace.baubles; i++) {
            if (i > 0) waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, caster);
            activateAbility(1, PhaseStep.PRECOMBAT_MAIN, caster, "{T}, Sacrifice", opponent);
        }
        setStrictChooseMode(true);
        setStopAt(trace.throughTurnThree ? 3 : 2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        trace.diagnostics.add("pending", pending);
        DrawCapture watcher = currentGame.getState().getWatcher(DrawCapture.class);
        JsonArray draws = new JsonArray();
        for (int i = 0; i < watcher.cards.size(); i++) {
            JsonObject draw = new JsonObject();
            draw.addProperty("player", seat(watcher.drawers.get(i)));
            draw.addProperty("card", currentGame.getCard(watcher.cards.get(i)).getName());
            draws.add(draw);
        }
        trace.diagnostics.add("drawn_events", draws);
        trace.diagnostics.addProperty("game_over", currentGame.hasEnded());
        assertEquals(trace.expectUpkeepDrawLoss, currentGame.hasEnded());
        if (trace.expectUpkeepDrawLoss) {
            assertResult(caster, GameResult.WON);
            assertResult(opponent, GameResult.LOST);
            JsonObject terminal = point(currentGame);
            terminal.addProperty("winner", seat(caster.getId()));
            trace.points.add("terminal", terminal);
            trace.diagnostics.add("redirected_attempts", redirectedAttempts);
            trace.diagnostics.addProperty("loser_has_left", currentGame.getPlayer(opponent.getId()).hasLeft());
        }
        trace.write(seat(caster.getId()));
        assertTrue(trace.points.toString(), trace.points.has(trace.lastPoint()));
    }
}
