package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.DelayedTriggeredAbilities;
import mage.abilities.TriggeredAbility;
import mage.abilities.keyword.FlyingAbility;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackObject;
import mage.players.Player;
import mage.target.Target;
import mage.watchers.common.SpellsCastWatcher;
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
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

/** Authored interaction scripts over unmodified XMage card definitions and rules. */
@RunWith(Parameterized.class)
public class MagicAiChannelerBaubleTest extends CardTestPlayerBase {
    private static final String CHANNELER = "Dragon's Rage Channeler";
    private static final String BAUBLE = "Mishra's Bauble";
    private static final String CONSIGN = "Consign to Memory";
    private static final Gson JSON = new GsonBuilder().serializeNulls().setPrettyPrinting().create();

    @Parameterized.Parameters(name = "{0}")
    public static Object[] cases() {
        return new String[]{"keep-draw", "mill-counter", "copy"};
    }

    private final String branch;
    private final Map<String, JsonElement> trace = new LinkedHashMap<>();
    private final Map<UUID, String> seen = new LinkedHashMap<>();
    private int paymentRequests;

    public MagicAiChannelerBaubleTest(String branch) {
        this.branch = branch;
    }

    private boolean copy() {
        return branch.equals("copy");
    }

    private boolean mill() {
        return branch.equals("mill-counter");
    }

    private String seat(UUID id) {
        if (id.equals(playerA.getId())) {
            return "One";
        }
        assertEquals(playerB.getId(), id);
        return "Two";
    }

    private String label(StackObject item, Game game) {
        String name;
        String kind;
        if (item instanceof Spell) {
            name = item.getName();
            kind = item.isCopy() ? "copy" : "spell";
        } else {
            name = game.getObject(item.getSourceId()).getName();
            if (name.equals(CHANNELER)) {
                kind = "surveil";
            } else if (name.equals(CONSIGN)) {
                kind = "replicate";
            } else {
                assertEquals(BAUBLE, name);
                kind = item.getStackAbility() instanceof TriggeredAbility ? "draw" : "look";
            }
        }
        String label = name + "|" + seat(item.getControllerId()) + "|" + kind;
        seen.put(item.getId(), label);
        return label;
    }

    private String targetLabel(UUID id, Game game) {
        if (game.getPlayer(id) != null) {
            return seat(id);
        }
        StackObject item = game.getStack().getStackObject(id);
        if (item != null) {
            return label(item, game);
        }
        assertTrue("Unknown stack object " + id, seen.containsKey(id));
        return seen.get(id);
    }

    private List<String> candidates(Target target, Ability source, Game game) {
        return target.possibleTargets(source.getControllerId(), source, game).stream()
                .map(id -> targetLabel(id, game)).sorted().collect(Collectors.toList());
    }

    private void chooseConsignTarget(Target target, Ability source, Game game, String wanted) {
        UUID id = target.possibleTargets(source.getControllerId(), source, game).stream()
                .filter(candidate -> targetLabel(candidate, game).equals(wanted))
                .findFirst().orElseThrow(() -> new AssertionError("Missing legal target " + wanted));
        target.addTarget(id, source, game);
    }

    private static class TracePlayer extends TestPlayer {
        private final MagicAiChannelerBaubleTest test;

        TracePlayer(String name, RangeOfInfluence range, MagicAiChannelerBaubleTest test) {
            super(new TestComputerPlayer(name, range));
            this.test = test;
        }

        TracePlayer(TracePlayer player) {
            super(player);
            this.test = player.test;
        }

        @Override
        public TestPlayer copy() {
            return new TracePlayer(this);
        }

        @Override
        public boolean priority(Game game) {
            // At entry the native engine has applied continuous effects for this priority window.
            test.capture(game);
            return super.priority(game);
        }

        @Override
        public boolean chooseUse(Outcome outcome, String message, Ability source, Game game) {
            if (source.getSourceObject(game) != null
                    && source.getSourceObject(game).getName().equals(CONSIGN)) {
                if (message.startsWith("Pay ") && message.contains("Replicate")) {
                    return test.paymentRequests++ == 0 && test.copy();
                }
                if (message.startsWith("Change this ")) {
                    assertTrue(test.copy());
                    Target fresh = source.getTargets().get(0).copy();
                    fresh.clearChosen();
                    List<String> targets = test.candidates(fresh, source, game);
                    assertNull(test.trace.put("copy_targets", JSON.toJsonTree(targets)));
                    return true;
                }
            }
            return super.chooseUse(outcome, message, source, game);
        }

        @Override
        public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            if (source.getSourceObject(game) != null
                    && source.getSourceObject(game).getName().equals(CONSIGN)) {
                if (!test.trace.containsKey("cast_targets")) {
                    test.trace.put("cast_targets", JSON.toJsonTree(test.candidates(target, source, game)));
                    String wanted = test.copy() ? CHANNELER + "|One|surveil" : BAUBLE + "|One|draw";
                    test.chooseConsignTarget(target, source, game, wanted);
                } else {
                    assertTrue(test.copy());
                    test.chooseConsignTarget(target, source, game, BAUBLE + "|One|spell");
                }
                return true;
            }
            return super.chooseTarget(outcome, target, source, game);
        }

        @Override
        public Player.SurveilResult doSurveil(int count, Ability source, Game game) {
            assertEquals(1, count);
            assertEquals(test.copy() ? "Two" : "One", test.seat(getId()));
            Card top = getLibrary().getFromTop(game);
            JsonObject choice = new JsonObject();
            choice.addProperty("actor", test.seat(getId()));
            choice.addProperty("card", top.getName());
            Player.SurveilResult result = super.doSurveil(count, source, game);
            assertTrue(result.hasSurveilled());
            assertEquals(count, result.getNumberPutInGraveyard() + result.getNumberPutOnTop());
            choice.addProperty("mill", result.getNumberPutInGraveyard() == 1);
            assertNull("Unexpected additional surveil", test.trace.put("surveil", choice));
            return result;
        }

        @Override
        public void lookAtCards(String name, Cards cards, Game game) {
            assertFalse(test.copy());
            assertEquals("One", test.seat(getId()));
            assertEquals(1, cards.size());
            Card card = cards.getCards(game).iterator().next();
            JsonObject look = new JsonObject();
            look.addProperty("actor", test.seat(getId()));
            look.addProperty("player", test.seat(card.getOwnerId()));
            look.addProperty("card", card.getName());
            assertNull(test.trace.put("look", look));
            assertTrue(game.getState().getDelayed().isEmpty());
            super.lookAtCards(name, cards, game);
        }
    }

    @Override
    protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new TracePlayer(name, range, this);
    }

    private List<StackObject> stack(Game game) {
        List<StackObject> ordered = new ArrayList<>(game.getStack());
        Collections.reverse(ordered);
        return ordered;
    }

    private void capture(Game game) {
        List<StackObject> stack = stack(game);
        List<String> labels = stack.stream().map(s -> label(s, game)).collect(Collectors.toList());
        PhaseStep step = game.getStep().getType();
        if (game.getTurnNum() == 1 && step == PhaseStep.PRECOMBAT_MAIN) {
            if (labels.size() == 2 && labels.get(1).equals(CHANNELER + "|One|surveil")) {
                point("cast", game);
            }
            if (copy()) {
                if (labels.size() == 5 && labels.get(4).equals(CONSIGN + "|Two|replicate")) {
                    point("ordered_cast", game);
                }
                if (labels.size() == 5 && labels.get(4).equals(CONSIGN + "|Two|copy")) {
                    point("copy_created", game);
                }
                if (trace.containsKey("copy_created")
                        && labels.equals(Arrays.asList(CHANNELER + "|One|surveil", CONSIGN + "|Two|spell",
                        CHANNELER + "|Two|surveil"))) {
                    point("artifact_countered", game);
                }
                if (trace.containsKey("artifact_countered") && labels.isEmpty()) {
                    point("finished", game);
                }
            } else {
                if (trace.containsKey("surveil") && labels.equals(Arrays.asList(BAUBLE + "|One|spell"))) {
                    point("surveil_resolved", game);
                }
                if (labels.equals(Arrays.asList(BAUBLE + "|One|look"))) {
                    assertTrue(game.getState().getDelayed().isEmpty());
                    point("activated", game);
                    if (!trace.containsKey("activation_counter_targets")) {
                        Player responder = game.getPlayer(playerB.getId());
                        Card consign = responder.getHand().getCards(game).stream()
                                .filter(card -> card.getName().equals(CONSIGN)).findFirst().orElseThrow(() -> new AssertionError("Consign missing from hand"));
                        Ability spell = consign.getSpellAbility();
                        List<String> targets = spell.getTargets().get(0)
                                .possibleTargets(responder.getId(), spell, game).stream()
                                .map(id -> targetLabel(id, game)).sorted().collect(Collectors.toList());
                        assertTrue(targets.isEmpty());
                        trace.put("activation_counter_targets", JSON.toJsonTree(targets));
                    }
                }
                if (trace.containsKey("look") && labels.isEmpty()) {
                    DelayedTriggeredAbilities delayed = game.getState().getDelayed();
                    assertEquals(1, delayed.size());
                    Ability draw = delayed.iterator().next();
                    assertEquals(playerA.getId(), draw.getControllerId());
                    assertEquals(BAUBLE, game.getObject(draw.getSourceId()).getName());
                    point("look_resolved", game);
                }
            }
        }
        if (!copy() && game.getTurnNum() == 2 && step == PhaseStep.UPKEEP) {
            if (!trace.containsKey("upkeep_pending") && labels.equals(Arrays.asList(BAUBLE + "|One|draw"))) {
                point("upkeep_pending", game);
            }
            if (labels.equals(Arrays.asList(BAUBLE + "|One|draw", CONSIGN + "|Two|spell"))) {
                point("upkeep_response", game);
            }
            if (trace.containsKey("upkeep_pending") && labels.isEmpty()) {
                point("finished", game);
            }
        }
    }

    private void point(String name, Game game) {
        if (trace.containsKey(name)) {
            return;
        }
        List<StackObject> stack = stack(game);
        JsonObject result = new JsonObject();
        result.addProperty("turn", game.getTurnNum());
        result.addProperty("active", seat(game.getActivePlayerId()));
        result.addProperty("step", game.getStep().getType() == PhaseStep.UPKEEP ? "Upkeep" : "PrecombatMain");
        Player one = game.getPlayer(playerA.getId());
        Player two = game.getPlayer(playerB.getId());
        SpellsCastWatcher cast = game.getState().getWatcher(SpellsCastWatcher.class);
        result.add("spells_cast", JSON.toJsonTree(Arrays.asList(cast.getCount(one.getId()), cast.getCount(two.getId()))));
        result.add("life", JSON.toJsonTree(Arrays.asList(one.getLife(), two.getLife())));
        result.add("library_sizes", JSON.toJsonTree(Arrays.asList(one.getLibrary().size(), two.getLibrary().size())));
        result.add("players", JSON.toJsonTree(Arrays.asList(playerState(one, game), playerState(two, game))));
        result.add("stack", JSON.toJsonTree(stack.stream().map(s -> label(s, game)).collect(Collectors.toList())));
        List<List<String>> targets = new ArrayList<>();
        for (StackObject item : stack) {
            UUID target = item.getStackAbility().getFirstTarget();
            if (target != null) {
                targets.add(Arrays.asList(label(item, game), targetLabel(target, game)));
            }
        }
        result.add("targets", JSON.toJsonTree(targets));
        trace.put(name, result);
    }

    private JsonObject playerState(Player player, Game game) {
        JsonObject state = new JsonObject();
        state.add("hand", JSON.toJsonTree(player.getHand().getCards(game).stream()
                .map(Card::getName).sorted().collect(Collectors.toList())));
        state.add("graveyard", JSON.toJsonTree(player.getGraveyard().getCards(game).stream()
                .map(Card::getName).sorted().collect(Collectors.toList())));
        List<String> battlefield = new ArrayList<>();
        List<Object> channeler = null;
        for (Permanent permanent : game.getBattlefield().getAllActivePermanents(player.getId())) {
            battlefield.add(permanent.getName() + "|" + permanent.isTapped());
            if (permanent.getName().equals(CHANNELER)) {
                channeler = Arrays.asList(permanent.getPower().getValue(), permanent.getToughness().getValue(),
                        permanent.hasAbility(FlyingAbility.getInstance(), game));
            }
        }
        Collections.sort(battlefield);
        state.add("battlefield", JSON.toJsonTree(battlefield));
        state.add("channeler", JSON.toJsonTree(channeler));
        return state;
    }

    @Test
    public void registeredInteraction() throws Exception {
        JsonObject input = JsonParser.parseString(new String(Files.readAllBytes(Paths.get(
                System.getProperty("magicai.channeler.bauble.input"))), StandardCharsets.UTF_8)).getAsJsonObject();
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
        JsonArray objects = input.getAsJsonObject("setup").getAsJsonArray("objects");
        if (copy()) {
            objects.add(input.get("copy_extra"));
        }
        // The XMage harness adds each library object on top.
        for (int i = objects.size() - 1; i >= 0; i--) {
            JsonObject object = objects.get(i).getAsJsonObject();
            TestPlayer owner = object.get("owner").getAsString().equals("One") ? playerA : playerB;
            addCard(Zone.valueOf(object.get("zone").getAsString().toUpperCase(Locale.ROOT)),
                    owner, object.get("card").getAsString());
        }
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BAUBLE);
        if (copy()) {
            activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {U}");
            activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {R}");
            castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, CONSIGN, TestPlayer.NO_TARGET,
                    BAUBLE, StackClause.WHILE_ON_STACK);
            setChoice(playerB, "Whenever you cast a noncreature spell");
            addTarget(playerB, TestPlayer.TARGET_SKIP);
        } else {
            addTarget(playerA, mill() ? "Gilded Drake" : TestPlayer.TARGET_SKIP);
            activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Sacrifice",
                    "targetPlayer=" + playerB.getName(), BAUBLE, StackClause.WHILE_NOT_ON_STACK);
            if (mill()) {
                activateAbility(2, PhaseStep.UPKEEP, playerB, "{T}: Add {U}");
                castSpell(2, PhaseStep.UPKEEP, playerB, CONSIGN);
            }
        }
        setStrictChooseMode(true);
        setStopAt(copy() ? 1 : 2, copy() ? PhaseStep.BEGIN_COMBAT : PhaseStep.UPKEEP);
        execute();
        assertTrue(trace.keySet().containsAll(Arrays.asList("cast", "surveil", "finished")));
        if (copy()) {
            assertTrue(trace.keySet().containsAll(Arrays.asList("cast_targets", "ordered_cast", "copy_targets",
                    "copy_created", "artifact_countered")));
        } else {
            assertTrue(trace.keySet().containsAll(Arrays.asList("surveil_resolved", "activated", "look",
                    "look_resolved", "upkeep_pending")));
            if (mill()) {
                assertTrue(trace.keySet().containsAll(Arrays.asList("cast_targets", "upkeep_response")));
            }
        }
        Path output = Paths.get(System.getProperty("magicai.channeler.bauble.output"));
        Files.write(output.resolve(branch + ".json"), (JSON.toJson(trace) + "\n").getBytes(StandardCharsets.UTF_8));
    }
}
