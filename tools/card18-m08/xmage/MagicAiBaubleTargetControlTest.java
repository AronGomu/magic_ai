package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.ActivatedAbility;
import mage.abilities.TriggeredAbility;
import mage.abilities.effects.common.DrawCardSourceControllerEffect;
import mage.abilities.keyword.HexproofAbility;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.WatcherScope;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.events.GameEvent;
import mage.game.permanent.Permanent;
import mage.game.stack.SpellStack;
import mage.game.stack.Spell;
import mage.game.stack.StackObject;
import mage.players.Player;
import mage.watchers.Watcher;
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
import java.util.Arrays;
import java.util.Collections;
import java.util.Iterator;
import java.util.List;
import java.util.Locale;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

/** Submits named actions with native validation and observes the resulting priority windows. */
@RunWith(Parameterized.class)
public class MagicAiBaubleTargetControlTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String BAUBLE = "Mishra's Bauble";
    private static final String INVOKE = "Invoke the Winds";
    private static final String STOLEN = "@stolen";

    private final boolean mirrored;
    private final String scenario;
    private final JsonObject points = new JsonObject();
    private final JsonObject pending = new JsonObject();
    private final JsonArray looks = new JsonArray();
    private JsonArray initialTargets;
    private JsonArray responseTargets;
    private TestPlayer caster;
    private TestPlayer owner;
    private UUID stolen;
    private UUID spare;
    private int battlefieldZcc;

    public MagicAiBaubleTargetControlTest(boolean mirrored, String scenario) {
        this.mirrored = mirrored;
        this.scenario = scenario;
    }

    @Parameterized.Parameters(name = "mirrored={0}, {1}")
    public static Object[][] cases() {
        return new Object[][] {
            {false, "unprotected"}, {false, "hexproof"}, {false, "veil"},
            {true, "unprotected"}, {true, "hexproof"}, {true, "veil"}
        };
    }

    private String seat(UUID player) {
        if (playerA.getId().equals(player)) return "One";
        assertEquals(playerB.getId(), player);
        return "Two";
    }

    private JsonObject bauble(Game game, UUID id) {
        Card card = game.getCard(id);
        Zone zone = game.getState().getZone(id);
        JsonObject row = new JsonObject();
        row.addProperty("owner", seat(card.getOwnerId()));
        if (zone == Zone.BATTLEFIELD) {
            Permanent permanent = game.getPermanent(id);
            if (id.equals(stolen)) assertEquals(battlefieldZcc, permanent.getZoneChangeCounter(game));
            row.addProperty("zone", "Battlefield");
            row.addProperty("controller", seat(permanent.getControllerId()));
            row.addProperty("tapped", permanent.isTapped());
        } else {
            assertEquals(stolen, id);
            assertEquals(Zone.GRAVEYARD, zone);
            assertNotEquals(battlefieldZcc, card.getZoneChangeCounter(game));
            row.addProperty("zone", "Graveyard");
        }
        return row;
    }

    private JsonObject stackEntry(StackObject item) {
        Ability ability = item.getStackAbility();
        JsonObject row = new JsonObject();
        row.addProperty("controller", seat(ability.getControllerId()));
        if (item instanceof Spell) {
            if (INVOKE.equals(item.getName())) {
                assertEquals(stolen, ability.getFirstTarget());
                row.addProperty("kind", "control");
                row.addProperty("target", "stolen");
            } else {
                assertEquals(responseCard(), item.getName());
                row.addProperty("kind", "response");
                row.addProperty("card", item.getName());
            }
        } else {
            assertEquals(stolen, ability.getSourceId());
            row.addProperty("source", "stolen");
            if (ability instanceof ActivatedAbility) {
                row.addProperty("kind", "look");
                row.addProperty("target", seat(ability.getFirstTarget()));
            } else {
                assertTrue(ability instanceof TriggeredAbility);
                assertTrue(ability.getTargets().isEmpty());
                assertTrue(ability.getEffects().get(0) instanceof DrawCardSourceControllerEffect);
                row.addProperty("kind", "draw");
            }
        }
        return row;
    }

    private void capture(String key, Game game) {
        if (points.has(key)) return;
        JsonObject point = new JsonObject();
        point.addProperty("turn", game.getTurnNum());
        point.addProperty("active", seat(game.getActivePlayerId()));
        point.addProperty("step", game.getTurnStepType() == PhaseStep.UPKEEP ? "Upkeep" : "PrecombatMain");
        JsonObject baubles = new JsonObject();
        baubles.add("stolen", bauble(game, stolen));
        baubles.add("spare", bauble(game, spare));
        point.add("baubles", baubles);

        JsonObject players = new JsonObject();
        for (Player player : game.getPlayers().values()) {
            JsonObject board = new JsonObject();
            board.addProperty("life", player.getLife());
            board.add("library", JSON.toJsonTree(player.getLibrary().getCards(game).stream()
                    .map(Card::getName).collect(Collectors.toList())));
            board.add("hand", names(player.getHand(), game));
            board.add("graveyard", names(player.getGraveyard(), game));
            board.add("battlefield", JSON.toJsonTree(game.getBattlefield()
                    .getAllActivePermanents(player.getId()).stream()
                    .map(c -> c.getName() + "|" + c.isTapped()).sorted().collect(Collectors.toList())));
            players.add(seat(player.getId()), board);
        }
        point.add("players", players);
        JsonArray stack = new JsonArray();
        Iterator<StackObject> bottomToTop = game.getStack().descendingIterator();
        bottomToTop.forEachRemaining(item -> stack.add(stackEntry(item)));
        point.add("stack", stack);
        points.add(key, point);

        JsonArray delayed = new JsonArray();
        game.getState().getDelayed().forEach(ability -> {
            assertEquals(stolen, ability.getSourceId());
            delayed.add(seat(ability.getControllerId()));
        });
        pending.add(key, delayed);
    }

    private JsonArray names(Cards cards, Game game) {
        return JSON.toJsonTree(cards.getCards(game).stream().map(Card::getName).sorted()
                .collect(Collectors.toList())).getAsJsonArray();
    }

    private JsonArray targets(Game game, UUID id) {
        Permanent permanent = game.getPermanent(id);
        Ability ability = permanent.getAbilities(game).getActivatedAbilities(Zone.BATTLEFIELD)
                .stream().filter(a -> a.getTargets().size() == 1).findFirst()
                .orElseThrow(() -> new AssertionError("missing Bauble activation")).copy();
        ability.setControllerId(permanent.getControllerId());
        return JSON.toJsonTree(Arrays.asList(playerA, playerB).stream()
                .filter(p -> ability.getTargets().get(0).canTarget(p.getId(), ability, game))
                .map(p -> seat(p.getId())).collect(Collectors.toList())).getAsJsonArray();
    }

    private String responseCard() {
        switch (scenario) {
            case "hexproof": return "Lazotep Plating";
            case "veil": return "Veil of Summer";
            default: return null;
        }
    }

    private void readPriority(Game game) {
        PhaseStep step = game.getTurnStepType();
        SpellStack stack = game.getStack();
        if (game.getTurnNum() == 2 && step == PhaseStep.UPKEEP) {
            capture("upkeep", game);
            if (stack.isEmpty()) capture("upkeep_finished", game);
        }
        if (game.getTurnNum() != 1 || step != PhaseStep.PRECOMBAT_MAIN) return;
        if (!points.has("initial")) {
            List<Permanent> baubles = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(p -> p.getName().equals(BAUBLE)).collect(Collectors.toList());
            Permanent original = baubles.stream().filter(p -> p.getOwnerId().equals(owner.getId()))
                    .findFirst().orElseThrow(() -> new AssertionError("missing original Bauble"));
            stolen = original.getId();
            battlefieldZcc = original.getZoneChangeCounter(game);
            spare = baubles.stream().filter(p -> p.getOwnerId().equals(caster.getId()))
                    .findFirst().orElseThrow(() -> new AssertionError("missing spare Bauble")).getId();
            game.getState().addWatcher(new TapCapture(stolen));
            capture("initial", game);
        }
        if (stack.isEmpty()) {
            if (points.has("activated")) {
                capture("look_finished", game);
            } else if (points.has("control_cast") && !points.has("control_resolved")) {
                capture("control_resolved", game);
                initialTargets = targets(game, stolen);
            }
        } else if (INVOKE.equals(stack.peek().getName())) {
            capture("control_cast", game);
        } else if (stack.size() == 2) {
            capture("response_cast", game);
        } else if (points.has("response_cast")) {
            if (!points.has("response_resolved")) {
                capture("response_resolved", game);
                responseTargets = targets(game, spare);
                if (scenario.equals("hexproof")) {
                    Permanent army = game.getBattlefield().getAllActivePermanents(owner.getId()).stream()
                            .filter(p -> p.getName().equals("Zombie Army Token")).findFirst()
                            .orElseThrow(() -> new AssertionError("Plating did not amass"));
                    assertEquals(1, army.getPower().getValue());
                    assertEquals(1, army.getToughness().getValue());
                    assertTrue(army.getAbilities(game).contains(HexproofAbility.getInstance()));
                }
            }
        } else {
            capture("activated", game);
        }
    }

    public static final class TapCapture extends Watcher {
        private final UUID bauble;
        private final List<UUID> actors = new ArrayList<>();

        TapCapture(UUID bauble) {
            super(WatcherScope.GAME);
            this.bauble = bauble;
        }

        @Override
        public void watch(GameEvent event, Game game) {
            if (event.getType() == GameEvent.EventType.TAPPED && bauble.equals(event.getTargetId())) {
                actors.add(game.getPermanent(bauble).getControllerId());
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
        public void lookAtCards(String name, Cards cards, Game game) {
            assertTrue(name, name.contains(BAUBLE));
            assertEquals(1, cards.size());
            Card card = cards.getCards(game).iterator().next();
            JsonObject look = new JsonObject();
            look.addProperty("actor", seat(getId()));
            look.addProperty("player", seat(card.getOwnerId()));
            look.add("cards", JSON.toJsonTree(Collections.singletonList(card.getName())));
            looks.add(look);
            super.lookAtCards(name, cards, game);
        }
    }

    @Override
    protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    @Test
    public void changingControllerAndTarget() throws Exception {
        Path input = Paths.get(System.getProperty("magicai.bauble.input"));
        JsonObject fixture = JsonParser.parseString(
                new String(Files.readAllBytes(input), StandardCharsets.UTF_8)).getAsJsonObject();
        JsonObject setup = fixture.getAsJsonObject("setup");
        assertEquals("One", setup.get("active").getAsString());
        caster = mirrored ? playerB : playerA;
        owner = mirrored ? playerA : playerB;
        activePlayer = caster;
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
        JsonArray objects = setup.getAsJsonArray("objects").deepCopy();
        objects.addAll(fixture.getAsJsonObject("responses").getAsJsonArray(scenario));
        // XMage pushes each library card to the top.
        for (int i = objects.size() - 1; i >= 0; i--) {
            JsonObject row = objects.get(i).getAsJsonObject();
            TestPlayer player = row.get("owner").getAsString().equals("One") ? caster : owner;
            String name = row.get("card").getAsString();
            if (BAUBLE.equals(name) && player == owner) name += STOLEN;
            addCard(Zone.valueOf(row.get("zone").getAsString().toUpperCase(Locale.ROOT)), player, name);
        }
        setLife(caster, setup.getAsJsonArray("life").get(0).getAsInt());
        setLife(owner, setup.getAsJsonArray("life").get(1).getAsInt());
        PhaseStep main = PhaseStep.PRECOMBAT_MAIN;
        castSpell(1, main, caster, INVOKE, STOLEN, true);
        activateAbility(1, main, caster, STOLEN + " {T}, Sacrifice", owner);
        if (responseCard() != null) {
            castSpell(1, main, owner, responseCard(), TestPlayer.NO_TARGET, "{T}, Sacrifice");
        }
        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.UPKEEP);
        execute();

        assertTrue(points.has("upkeep_finished"));
        List<String> taps = currentGame.getState().getWatcher(TapCapture.class).actors.stream()
                .map(this::seat).collect(Collectors.toList());
        assertEquals(Collections.singletonList(seat(caster.getId())), taps);
        JsonObject trace = new JsonObject();
        trace.addProperty("caster", seat(caster.getId()));
        trace.addProperty("scenario", scenario);
        trace.add("points", points);
        trace.add("activation_targets", initialTargets);
        if (responseTargets != null) trace.add("response_targets", responseTargets);
        trace.add("private_looks", looks);
        trace.add("tap_actors", JSON.toJsonTree(taps));
        trace.add("pending", pending);
        Path output = Paths.get(System.getProperty("magicai.bauble.output"),
                scenario + "-" + seat(caster.getId()) + ".json");
        Files.write(output, (trace + "\n").getBytes(StandardCharsets.UTF_8));
    }
}
