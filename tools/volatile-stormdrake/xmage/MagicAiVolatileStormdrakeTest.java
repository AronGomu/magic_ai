package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.keyword.FlyingAbility;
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
import mage.players.Player;
import mage.target.Target;
import mage.target.common.TargetOpponentsCreaturePermanent;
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
import java.util.Comparator;
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiVolatileStormdrakeTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String DRAKE = "Volatile Stormdrake";
    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private String responseCard;
    private UUID sourceId;
    private UUID targetId;
    private Integer sourceStamp;
    private Integer targetStamp;
    private boolean responseSeen;

    public MagicAiVolatileStormdrakeTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(
                System.getProperty("magicai.volatile-stormdrake.input"))), StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(input).getAsJsonArray().forEach(entry -> {
            JsonObject window = entry.getAsJsonObject();
            for (boolean mirrored : new boolean[] {false, true}) {
                rows.add(new Object[] {window.get("name").getAsString(), window, mirrored});
            }
        });
        return rows;
    }

    private String field(String key) {
        return window.has(key) ? window.get(key).getAsString() : "";
    }

    private String role(UUID player) {
        return player.equals(caster.getId()) ? "caster" : "opponent";
    }

    private JsonObject board(Game game) {
        List<List<String>> creatures = new ArrayList<>();
        for (Permanent p : game.getBattlefield().getAllActivePermanents()) {
            if (p.isCreature(game)) {
                creatures.add(Arrays.asList(p.getName(), role(p.getOwnerId()), role(p.getControllerId())));
            }
        }
        creatures.sort(Comparator.comparing(Object::toString));
        List<List<String>> graveyards = new ArrayList<>();
        List<List<String>> exile = new ArrayList<>();
        List<Integer> energy = new ArrayList<>();
        for (TestPlayer seat : Arrays.asList(caster, opponent)) {
            Player player = game.getPlayer(seat.getId());
            graveyards.add(player.getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            exile.add(game.getExile().getCardsOwned(game, player.getId()).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            energy.add(player.getCountersCount(CounterType.ENERGY));
        }
        JsonObject state = new JsonObject();
        state.add("creatures", JSON.toJsonTree(creatures));
        state.add("graveyards", JSON.toJsonTree(graveyards));
        state.add("exile", JSON.toJsonTree(exile));
        state.add("energy", JSON.toJsonTree(energy));
        state.addProperty("stack_size", game.getStack().size());
        return state;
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

        @Override public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            if (!(target instanceof TargetOpponentsCreaturePermanent) || !source.getSourceId().equals(sourceId)) {
                return super.chooseTarget(outcome, target, source, game);
            }
            assertEquals(caster.getId(), getId());
            assertEquals(1, target.getMinNumberOfTargets());
            assertEquals(1, target.getMaxNumberOfTargets());
            for (UUID id : target.possibleTargets(getId(), source, game)) {
                Permanent candidate = game.getPermanent(id);
                assertFalse(candidate.getControllerId().equals(getId()));
                if (candidate.getName().equals(field("target"))) {
                    target.addTarget(id, source, game);
                    return true;
                }
            }
            return false;
        }

        @Override public boolean chooseUse(Outcome outcome, String message, Ability ability, Game game) {
            if (!ability.getSourceId().equals(sourceId)) return super.chooseUse(outcome, message, ability, game);
            assertEquals(caster.getId(), getId());
            assertFalse(result.has("payment"));
            Permanent target = game.getPermanent(targetId);
            assertNotNull(target);
            assertEquals(target.getManaValue(), (message.length() - message.replace("{E}", "").length()) / 3);
            JsonObject decision = new JsonObject();
            decision.addProperty("amount", target.getManaValue());
            decision.addProperty("available", game.getPlayer(getId()).getCountersCount(CounterType.ENERGY));
            decision.addProperty("target_controller", role(target.getControllerId()));
            decision.addProperty("drake_controller", role(game.getPermanent(sourceId).getControllerId()));
            boolean pay = window.has("pay") && window.get("pay").getAsBoolean();
            decision.addProperty("pay", pay);
            result.add("payment", decision);
            return pay;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        mage.game.stack.StackObject top = game.getStack().getFirstOrNull();
        if (top instanceof Spell) {
            Spell spell = (Spell) top;
            if (DRAKE.equals(spell.getName())) {
                assertEquals(caster.getId(), spell.getControllerId());
                sourceId = spell.getSourceId();
                result.addProperty("mana_value", spell.getManaValue());
                result.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
            } else if (spell.getName().equals(responseCard)) {
                responseSeen = true;
                return;
            }
        }
        if (sourceId == null) return;
        Permanent drake = game.getPermanent(sourceId);
        if (sourceStamp == null && drake != null) {
            assertEquals(3, drake.getPower().getValue());
            assertEquals(2, drake.getToughness().getValue());
            assertTrue(drake.getAbilities(game).contains(FlyingAbility.getInstance()));
            sourceStamp = drake.getZoneChangeCounter(game);
        }
        if (top instanceof StackAbility) {
            StackAbility trigger = (StackAbility) top;
            if (trigger.getSourceId().equals(sourceId)) {
                assertEquals(caster.getId(), trigger.getControllerId());
                targetId = trigger.getTargets().get(0).getFirstTarget();
                if (!result.has("trigger_target")) {
                    Permanent target = game.getPermanent(targetId);
                    targetStamp = target.getZoneChangeCounter(game);
                    result.addProperty("trigger_target", target.getName());
                }
            }
        }
        if (responseSeen && !result.has("after_response")) {
            result.add("after_response", board(game));
        }
    }

    @Test public void stormdrake() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = caster;
        skipInitShuffling();
        for (TestPlayer player : Arrays.asList(caster, opponent)) {
            removeAllCardsFromLibrary(player);
            addCard(Zone.LIBRARY, player, "Plains", 8);
        }
        addCard(Zone.HAND, caster, DRAKE);
        addCard(Zone.BATTLEFIELD, caster, "Island", 2);
        addCard(Zone.BATTLEFIELD, caster, "Child of Night");
        String target = field("target");
        if (!target.isEmpty()) addCard(Zone.BATTLEFIELD, opponent, target);
        String support = field("support");
        if (!support.isEmpty()) addCard(Zone.BATTLEFIELD, opponent, support);
        castSpell(1, MAIN, caster, DRAKE);
        String response = field("response");
        if (!response.isEmpty()) {
            boolean steal = response.startsWith("steal_");
            TestPlayer responder = response.equals("steal_target") ? caster : opponent;
            responseCard = steal ? "Ray of Command" : response.equals("stifle") ? "Stifle" : "Lightning Bolt";
            addCard(Zone.HAND, responder, responseCard);
            addCard(Zone.BATTLEFIELD, responder, steal || response.equals("stifle") ? "Island" : "Mountain",
                    steal ? 4 : 1);
            if (response.equals("stifle")) {
                waitStackResolved(1, MAIN, responder, true);
                castSpell(1, MAIN, responder, responseCard, "stack ability (When {this} enters");
            } else {
                String selected = response.endsWith("_source") || response.equals("source_bolt") ? DRAKE : target;
                castSpell(1, MAIN, responder, responseCard, selected, "When");
            }
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        assertNotNull(sourceStamp);
        if (game.getPermanent(sourceId) != null)
            assertEquals(sourceStamp.intValue(), game.getPermanent(sourceId).getZoneChangeCounter(game));
        if (targetId != null && game.getPermanent(targetId) != null)
            assertEquals(targetStamp.intValue(), game.getPermanent(targetId).getZoneChangeCounter(game));
        assertTrue(game.getStack().isEmpty());
        result.add("final", board(game));
        Files.write(Paths.get(System.getProperty("magicai.volatile-stormdrake.output"),
                field("name") + (mirrored ? "-Two.json" : "-One.json")), JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
