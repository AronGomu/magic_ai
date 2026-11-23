package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.TriggeredAbility;
import mage.cards.Card;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackAbility;
import mage.game.stack.StackObject;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.file.Files;
import java.nio.file.Paths;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiPowderKegTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.keg.";
    private static final String KEG = "Powder Keg";
    private static final String UPKEEP_RULE = "At the beginning of your upkeep";
    private static final String SWEEP_RULE = "{T}, Sacrifice {this}: Destroy each artifact and creature";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final PhaseStep UPKEEP = PhaseStep.UPKEEP;

    private final JsonObject input;
    private final boolean mirrored;
    private final JsonArray plans;
    private final JsonObject cast = new JsonObject();
    private final JsonArray upkeep = new JsonArray();
    private JsonObject activation;
    private TestPlayer owner;
    private TestPlayer opponent;
    private UUID source;
    private int stackStamp;
    private int battlefieldStamp;

    public MagicAiPowderKegTest(String name, JsonObject input, boolean mirrored) {
        this.input = input;
        this.mirrored = mirrored;
        this.plans = cards(input, "upkeep");
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        byte[] inputBytes = Files.readAllBytes(Paths.get(System.getProperty(IO + "input")));
        JsonParser.parseString(new String(inputBytes, StandardCharsets.UTF_8))
                .getAsJsonArray().forEach(entry -> {
                    JsonObject input = entry.getAsJsonObject();
                    for (boolean mirrored : new boolean[]{false, true}) {
                        rows.add(new Object[]{input.get("name").getAsString(), input, mirrored});
                    }
                });
        return rows;
    }

    private static JsonArray cards(JsonObject input, String key) {
        return input.has(key) ? input.getAsJsonArray(key) : new JsonArray();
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
            if (source == null || !source.equals(ability.getSourceId()) || !(ability instanceof TriggeredAbility)) {
                return super.chooseUse(outcome, message, ability, game);
            }
            int index = (game.getTurnNum() - 3) / 2;
            assertEquals(UPKEEP, game.getTurnStepType());
            assertEquals(owner.getId(), getId());
            assertEquals(owner.getId(), game.getActivePlayerId());
            assertEquals(upkeep.size(), index + 1);
            JsonObject state = upkeep.get(index).getAsJsonObject();
            assertFalse(state.has("choice"));
            String plan = plans.get(index).getAsString();
            boolean put = plan.equals("put") || (plan.equals("activate")
                    && "accept-absent".equals(System.getProperty(IO + "mode")));
            state.addProperty("choice", put);
            return put;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private JsonObject board(Game game) {
        List<List<String>> battlefield = new ArrayList<>();
        List<List<String>> graveyard = new ArrayList<>();
        List<List<String>> exile = new ArrayList<>();
        for (TestPlayer seat : Arrays.asList(owner, opponent)) {
            battlefield.add(game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getOwnerId().equals(seat.getId()))
                    .map(Permanent::getName).sorted().collect(Collectors.toList()));
            graveyard.add(game.getPlayer(seat.getId()).getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            exile.add(game.getExile().getCardsOwned(game, seat.getId()).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
        }
        JsonObject state = new JsonObject();
        state.add("battlefield", JSON.toJsonTree(battlefield));
        state.add("graveyard", JSON.toJsonTree(graveyard));
        state.add("exile", JSON.toJsonTree(exile));
        return state;
    }

    private int fuses(Game game, Permanent permanent) {
        return permanent.getCounters(game).getCount(CounterType.FUSE);
    }

    private void capture(Game game) {
        StackObject top = game.getStack().getFirstOrNull();
        int turn = game.getTurnNum();
        PhaseStep step = game.getTurnStepType();
        if (source == null && turn == 1 && step == MAIN && top instanceof Spell && KEG.equals(top.getName())) {
            assertEquals(owner.getId(), top.getControllerId());
            assertEquals(1, game.getStack().size());
            source = top.getSourceId();
            stackStamp = game.getState().getZoneChangeCounter(source);
            cast.addProperty("mana_value", top.getManaValue());
            cast.addProperty("mana_paid", top.getStackAbility().getManaCostsToPay().getPayment().count());
        }
        if (source == null) return;
        Permanent permanent = game.getPermanent(source);
        if (!cast.has("entry") && permanent != null) {
            battlefieldStamp = permanent.getZoneChangeCounter(game);
            assertNotEquals(stackStamp, battlefieldStamp);
            assertEquals(owner.getId(), permanent.getControllerId());
            JsonObject entry = new JsonObject();
            entry.addProperty("mana_value", permanent.getManaValue());
            entry.addProperty("fuse", fuses(game, permanent));
            entry.addProperty("tapped", permanent.isTapped());
            cast.add("entry", entry);
        }

        if (top instanceof StackAbility && source.equals(top.getSourceId())) {
            assertEquals(owner.getId(), top.getControllerId());
            if (top.getStackAbility() instanceof TriggeredAbility) {
                assertEquals(UPKEEP, step);
                assertEquals(owner.getId(), game.getActivePlayerId());
                int index = (turn - 3) / 2;
                assertTrue(turn >= 3 && index < plans.size());
                if (upkeep.size() == index) {
                    assertNotNull(permanent);
                    JsonObject state = new JsonObject();
                    state.addProperty("fuse_before", fuses(game, permanent));
                    state.addProperty("targets", top.getStackAbility().getTargets().size());
                    state.addProperty("stack_size", game.getStack().size());
                    upkeep.add(state);
                }
            } else if (activation == null) {
                assertNull(permanent);
                assertNotEquals(battlefieldStamp, game.getState().getZoneChangeCounter(source));
                activation = new JsonObject();
                activation.addProperty("targets", top.getStackAbility().getTargets().size());
                activation.addProperty("stack_size", game.getStack().size());
                activation.add("board", board(game));
            }
        }

        if (step == UPKEEP && turn % 2 == 1 && turn >= 3 && top == null) {
            int index = (turn - 3) / 2;
            assertEquals(index + 1, upkeep.size());
            JsonObject state = upkeep.get(index).getAsJsonObject();
            if (!state.has("fuse_after")) {
                state.add("fuse_after", permanent == null ? JsonNull.INSTANCE : JSON.toJsonTree(fuses(game, permanent)));
                if (!state.has("choice")) state.add("choice", JsonNull.INSTANCE);
            }
        }
    }

    @Test public void powderKeg() throws Exception {
        owner = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = owner;
        skipInitShuffling();
        for (TestPlayer seat : Arrays.asList(owner, opponent)) {
            removeAllCardsFromLibrary(seat);
            addCard(Zone.LIBRARY, seat, "Forest", 2);
        }
        addCard(Zone.HAND, owner, KEG);
        addCard(Zone.HAND, owner, "Lightning Bolt");
        addCard(Zone.HAND, opponent, "Stifle");
        addCard(Zone.BATTLEFIELD, owner, "Island", 2);
        addCard(Zone.BATTLEFIELD, opponent, "Island");
        cards(input, "own").forEach(name -> addCard(Zone.BATTLEFIELD, owner, name.getAsString()));
        cards(input, "opponent").forEach(name -> addCard(Zone.BATTLEFIELD, opponent, name.getAsString()));

        castSpell(1, MAIN, owner, KEG);
        waitStackResolved(1, MAIN, owner);
        boolean activatedInResponse = false;
        for (int index = 0; index < plans.size(); index++) {
            int turn = 2 * index + 3;
            String plan = plans.get(index).getAsString();
            if (plan.equals("activate")) {
                activateAbility(turn, UPKEEP, owner, SWEEP_RULE, TestPlayer.NO_TARGET, UPKEEP_RULE);
                activatedInResponse = true;
            } else if (plan.equals("counter")) {
                castSpell(turn, UPKEEP, opponent, "Stifle", "stack ability (" + UPKEEP_RULE);
            }
            waitStackResolved(turn, UPKEEP, owner);
        }

        String timing = input.has("activation") ? input.get("activation").getAsString() : "normal";
        int turn = timing.equals("opposing") ? 2 : 1 + 2 * plans.size();
        PhaseStep step = turn == 1 ? MAIN : UPKEEP;
        if (timing.equals("blocked")) {
            runCode("activation prohibited", turn, step, owner, (info, player, game) -> {
                assertNotNull(game.getPermanent(source));
                assertTrue(player.getPlayable(game, false).stream().noneMatch(a -> source.equals(a.getSourceId())));
            });
        } else if (!activatedInResponse) {
            activateAbility(turn, step, owner, SWEEP_RULE);
            if (timing.equals("countered")) {
                castSpell(turn, step, opponent, "Stifle", "stack ability (" + SWEEP_RULE, SWEEP_RULE);
            }
            waitStackResolved(turn, step, owner);
        }
        setStrictChooseMode(true);
        setStopAt(turn, turn == 1 ? PhaseStep.BEGIN_COMBAT : PhaseStep.DRAW);
        execute();
        assertTrue(currentGame.getStack().isEmpty());
        assertTrue("entry never observed", cast.has("entry"));
        assertEquals(plans.size(), upkeep.size());
        for (JsonElement row : upkeep) assertTrue(row.getAsJsonObject().has("fuse_after"));
        assertEquals(timing.equals("blocked"), activation == null);
        JsonObject result = new JsonObject();
        result.add("cast", cast);
        result.add("upkeep", upkeep);
        result.add("activation", activation == null ? JsonNull.INSTANCE : activation);
        result.add("final", board(currentGame));
        Files.write(Paths.get(System.getProperty(IO + "output"),
                input.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json")),
                result.toString().getBytes(StandardCharsets.UTF_8));
    }
}
