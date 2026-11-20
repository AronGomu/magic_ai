package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.ActivatedAbility;
import mage.abilities.TriggeredAbility;
import mage.abilities.effects.common.DrawCardSourceControllerEffect;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.stack.StackObject;
import mage.players.Player;
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Iterator;
import java.util.List;
import java.util.Locale;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

/** Records the native priority, trigger choice, draw and state-based loss callbacks. */
public class MagicAiBaubleDrawLossTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String BAUBLE = "Mishra's Bauble";
    private final List<UUID> sources = new ArrayList<>();
    private final JsonObject points = new JsonObject();
    private final JsonObject ordering = new JsonObject();
    private final JsonObject diagnostics = new JsonObject();
    private final JsonArray emptyLooks = new JsonArray();
    private final JsonArray drawAttempts = new JsonArray();
    private final JsonArray upkeepPasses = new JsonArray();
    private final JsonObject pending = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private int upkeepStep = -1;
    private int upkeep;

    private String seat(UUID id) {
        if (id.equals(playerA.getId())) return "One";
        assertEquals(playerB.getId(), id);
        return "Two";
    }

    private int source(Ability ability, Game game) {
        assertEquals(BAUBLE, game.getObject(ability.getSourceId()).getName());
        assertEquals(caster.getId(), ability.getControllerId());
        int ordinal = sources.indexOf(ability.getSourceId()) + 1;
        assertTrue(ordinal > 0);
        return ordinal;
    }

    private JsonObject entry(Ability ability, Game game) {
        JsonObject entry = new JsonObject();
        entry.addProperty("source", source(ability, game));
        entry.addProperty("controller", seat(ability.getControllerId()));
        if (ability instanceof ActivatedAbility) {
            entry.addProperty("kind", "look");
            entry.addProperty("target", seat(ability.getFirstTarget()));
        } else {
            assertTrue(ability instanceof TriggeredAbility);
            assertTrue(ability.getTargets().isEmpty());
            assertTrue(ability.getEffects().get(0) instanceof DrawCardSourceControllerEffect);
            entry.addProperty("kind", "draw");
        }
        return entry;
    }

    private JsonObject point(Game game) {
        JsonObject point = new JsonObject();
        point.addProperty("turn", game.getTurnNum());
        point.addProperty("active", seat(game.getActivePlayerId()));
        PhaseStep step = game.getTurnStepType();
        if (step == PhaseStep.UPKEEP) {
            point.addProperty("step", "Upkeep");
            point.addProperty("upkeep", upkeep);
        } else {
            assertEquals(PhaseStep.PRECOMBAT_MAIN, step);
            point.addProperty("step", "PrecombatMain");
        }
        String progress = "Active";
        if (game.hasEnded()) {
            progress = game.getPlayers().values().stream().filter(Player::hasWon).findFirst()
                    .map(winner -> "Winner:" + seat(winner.getId())).orElse("Draw");
        }
        point.addProperty("progress", progress);

        JsonObject players = new JsonObject();
        for (Player player : game.getPlayers().values()) {
            JsonObject board = new JsonObject();
            board.addProperty("life", player.getLife());
            board.add("library", JSON.toJsonTree(player.getLibrary().getCards(game).stream()
                    .map(Card::getName).collect(Collectors.toList())));
            board.add("battlefield", JSON.toJsonTree(game.getBattlefield().getAllActivePermanents(player.getId()).stream()
                    .map(p -> p.getName() + "|" + p.isTapped()).sorted().collect(Collectors.toList())));
            board.add("hand", names(player.getHand(), game));
            board.add("graveyard", names(player.getGraveyard(), game));
            board.add("exile", JSON.toJsonTree(game.getExile().getExileZones().stream()
                    .flatMap(zone -> zone.getCards(game).stream()).filter(c -> c.isOwnedBy(player.getId()))
                    .map(Card::getName).sorted().collect(Collectors.toList())));
            players.add(seat(player.getId()), board);
        }
        point.add("players", players);

        JsonArray stack = new JsonArray();
        Iterator<StackObject> bottomToTop = game.getStack().descendingIterator();
        bottomToTop.forEachRemaining(item -> stack.add(entry(item.getStackAbility(), game)));
        point.add("stack", stack);
        return point;
    }

    private JsonArray names(Cards cards, Game game) {
        return JSON.toJsonTree(cards.getCards(game).stream().map(Card::getName)
                .sorted().collect(Collectors.toList())).getAsJsonArray();
    }

    private void capture(String key, Game game) {
        if (points.has(key)) return;
        points.add(key, point(game));
        pending.add(key, JSON.toJsonTree(game.getState().getDelayed().stream()
                .map(ability -> source(ability, game)).collect(Collectors.toList())));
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
            PhaseStep step = game.getTurnStepType();
            StackObject top = game.getStack().peek();
            if (game.getTurnNum() == 1 && step == PhaseStep.PRECOMBAT_MAIN) {
                if (top != null) {
                    UUID source = top.getSourceId();
                    if (!sources.contains(source)) sources.add(source);
                    capture("activation_" + sources.size(), game);
                } else {
                    capture(sources.isEmpty() ? "initial" : "look_resolved_" + sources.size(), game);
                }
            }
            if (game.getTurnNum() == 2) {
                assertEquals("priority continued past the losing upkeep", PhaseStep.UPKEEP, step);
                int stepNumber = game.getState().getStepNum();
                if (stepNumber != upkeepStep) {
                    upkeepStep = stepNumber;
                    upkeep++;
                }
                assertNotNull(top);
                int size = game.getStack().size();
                assertTrue(size == 2 || size == 1);
                capture(size == 2 ? "upkeep_ordered" : "after_first_draw", game);
                JsonObject pass = new JsonObject();
                pass.addProperty("actor", seat(getId()));
                pass.addProperty("top", source(top.getStackAbility(), game));
                upkeepPasses.add(pass);
            }
            return super.priority(game);
        }

        @Override
        public TriggeredAbility chooseTriggeredAbility(List<TriggeredAbility> abilities, Game game) {
            assertEquals(caster.getId(), getId());
            assertEquals(2, abilities.size());
            assertFalse(ordering.has("actor"));
            ordering.addProperty("actor", seat(getId()));
            ordering.add("offered", JSON.toJsonTree(abilities.stream()
                    .map(ability -> source(ability, game)).collect(Collectors.toList())));
            return abilities.stream().filter(ability -> source(ability, game) == 1).findFirst().get();
        }

        @Override
        public void lookAtCards(String name, Cards cards, Game game) {
            assertTrue(name, name.contains(BAUBLE));
            assertEquals(caster.getId(), getId());
            assertTrue(cards.isEmpty());
            emptyLooks.add(source(game.getStack().peek().getStackAbility(), game));
            super.lookAtCards(name, cards, game);
        }

        @Override
        public int drawCards(int count, Ability ability, Game game) {
            assertEquals("an ordinary draw occurred before the loss", PhaseStep.UPKEEP, game.getTurnStepType());
            assertEquals(caster.getId(), getId());
            int drawn = super.drawCards(count, ability, game);
            JsonObject attempt = new JsonObject();
            attempt.addProperty("source", source(ability, game));
            attempt.addProperty("requested", count);
            attempt.addProperty("drawn", drawn);
            attempt.addProperty("empty_draw", getLibrary().isEmptyDraw());
            drawAttempts.add(attempt);
            return drawn;
        }

        @Override
        public boolean lost(Game game) {
            assertEquals(caster.getId(), getId());
            assertTrue(getLibrary().isEmptyDraw());
            assertFalse(diagnostics.has("before_loss"));
            diagnostics.add("before_loss", point(game));
            return super.lost(game);
        }
    }

    @Override
    protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private void run(boolean mirrored) throws Exception {
        JsonObject fixture = JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.bauble.input"))), StandardCharsets.UTF_8)).getAsJsonObject();
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = caster;
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
        assertEquals("One", fixture.get("active").getAsString());
        for (int i = 0; i < fixture.getAsJsonArray("objects").size(); i++) {
            JsonObject item = fixture.getAsJsonArray("objects").get(i).getAsJsonObject();
            TestPlayer owner = "One".equals(item.get("owner").getAsString()) ? caster : opponent;
            addCard(Zone.valueOf(item.get("zone").getAsString().toUpperCase(Locale.ROOT)),
                    owner, item.get("card").getAsString());
        }
        setLife(caster, fixture.getAsJsonArray("life").get(0).getAsInt());
        setLife(opponent, fixture.getAsJsonArray("life").get(1).getAsInt());
        PhaseStep main = PhaseStep.PRECOMBAT_MAIN;
        activateAbility(1, main, caster, "{T}, Sacrifice", opponent);
        waitStackResolved(1, main, caster);
        activateAbility(1, main, caster, "{T}, Sacrifice", opponent);
        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.DRAW);
        execute();

        assertTrue(currentGame.hasEnded());
        assertResult(opponent, GameResult.WON);
        assertResult(caster, GameResult.LOST);
        capture("terminal", currentGame);
        diagnostics.add("empty_looks", emptyLooks);
        diagnostics.add("draw_attempts", drawAttempts);
        diagnostics.add("pending", pending);
        diagnostics.addProperty("loser_has_left", currentGame.getPlayer(caster.getId()).hasLeft());
        JsonObject trace = new JsonObject();
        trace.addProperty("caster", seat(caster.getId()));
        trace.add("points", points);
        trace.add("ordering", ordering);
        trace.add("upkeep_passes", upkeepPasses);
        trace.add("diagnostics", diagnostics);
        Files.write(Paths.get(System.getProperty("magicai.bauble.output"), seat(caster.getId()) + ".json"),
                (trace.toString() + "\n").getBytes(StandardCharsets.UTF_8));
    }

    @Test public void casterInOne() throws Exception { run(false); }
    @Test public void casterInTwo() throws Exception { run(true); }
}
