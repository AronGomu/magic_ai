package org.mage.test.magicai;

import com.google.gson.*;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.constants.*;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.target.Target;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;

import static org.junit.Assert.*;

/** Project-original priority script against the pinned XMage card implementations. */
@RunWith(Parameterized.class)
public class MagicAiRedDamageTest extends CardTestPlayerBase {
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final Gson GSON = new Gson();
    private final JsonObject input;
    private final JsonArray checkpoints = new JsonArray();
    private JsonArray candidates;
    private UUID targetId;
    private int originalGeneration;
    private boolean flashQueued;

    @Parameterized.Parameters(name = "{0}")
    public static Collection<Object[]> cases() throws Exception {
        byte[] bytes = Files.readAllBytes(Paths.get(System.getProperty("magicai.redDamage.input")));
        JsonArray inputs = new JsonParser().parse(new String(bytes, StandardCharsets.UTF_8)).getAsJsonArray();
        List<Object[]> cases = new ArrayList<>();
        for (JsonElement entry : inputs) {
            JsonObject input = entry.getAsJsonObject();
            cases.add(new Object[]{field(input, "id"), input});
        }
        return cases;
    }

    public MagicAiRedDamageTest(String id, JsonObject input) {
        this.input = input;
    }

    private static String field(JsonObject object, String field) {
        return object.get(field).getAsString();
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) {
            super(new TestComputerPlayer(name, range));
        }

        Observer(Observer other) {
            super(other);
        }

        @Override public TestPlayer copy() {
            return new Observer(this);
        }

        @Override public boolean priority(Game game) {
            capture(game);
            if (!game.isSimulation() && !flashQueued && "reenter".equals(field(input, "response"))
                    && getId().equals(playerB.getId()) && game.getTurnNum() == 1
                    && game.getTurnStepType() == MAIN && game.getStack().size() == 1
                    && getHand().getCards(game).stream().anyMatch(c -> field(input, "target").equals(c.getName()))) {
                // The scripted ability does not exist until Unsummon resolves.
                castSpell(1, MAIN, this, field(input, "target"));
                flashQueued = true;
            }
            boolean result = super.priority(game);
            capture(game);
            return result;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private void capture(Game game) {
        if (game.isSimulation() || game.getTurnStepType() != MAIN || game.getTurnNum() != 1) {
            return;
        }
        UUID one = playerA.getId();
        UUID two = playerB.getId();
        String spellName = field(input, "spell");
        String targetName = field(input, "target");
        List<Permanent> battlefield = game.getBattlefield().getAllActivePermanents();
        if (candidates == null) {
            Card card = game.getPlayer(one).getHand().getCards(game).stream()
                    .filter(c -> spellName.equals(c.getName())).findFirst().orElseThrow(AssertionError::new);
            Ability announcement = card.getSpellAbility().copy();
            announcement.setControllerId(one);
            Target target = announcement.getTargets().get(0);
            List<String> names = new ArrayList<>();
            if (target.canTarget(one, one, announcement, game)) names.add("Player:One");
            if (target.canTarget(one, two, announcement, game)) names.add("Player:Two");
            for (Permanent permanent : battlefield) {
                if (target.canTarget(one, permanent.getId(), announcement, game)) names.add(permanent.getName());
                if (targetName.equals(permanent.getName())) {
                    targetId = permanent.getId();
                    originalGeneration = permanent.getZoneChangeCounter(game);
                }
            }
            Collections.sort(names);
            candidates = GSON.toJsonTree(names).getAsJsonArray();
        }

        JsonObject point = new JsonObject();
        point.add("life", GSON.toJsonTree(new int[]{game.getPlayer(one).getLife(), game.getPlayer(two).getLife()}));
        point.addProperty("stack_size", game.getStack().size());
        point.addProperty("red_paid", battlefield.stream().anyMatch(p ->
                "Mountain".equals(p.getName()) && one.equals(p.getControllerId()) && p.isTapped()));
        JsonArray graves = new JsonArray();
        for (UUID seat : Arrays.asList(one, two)) {
            List<String> names = new ArrayList<>();
            for (Card card : game.getPlayer(seat).getGraveyard().getCards(game)) names.add(card.getName());
            Collections.sort(names);
            graves.add(GSON.toJsonTree(names));
        }
        point.add("graveyards", graves);
        Card selected = targetId == null ? null : game.getCard(targetId);
        if (selected != null) {
            point.addProperty("target_zone", game.getState().getZone(targetId).name().toLowerCase(Locale.ROOT));
            Permanent permanent = game.getPermanent(targetId);
            if (permanent != null) {
                point.addProperty("original_object", originalGeneration == permanent.getZoneChangeCounter(game));
                point.addProperty("damage", permanent.getDamage());
                point.addProperty("toughness", permanent.isCreature(game) ? permanent.getToughness().getValue() : 0);
                point.addProperty("loyalty", permanent.getCounters(game).getCount(CounterType.LOYALTY));
                point.addProperty("defense", permanent.getCounters(game).getCount(CounterType.DEFENSE));
            }
        }
        for (mage.game.stack.StackObject item : game.getStack()) {
            if (item instanceof Spell && spellName.equals(item.getName())) {
                Ability announced = ((Spell) item).getSpellAbility();
                UUID chosen = announced.getTargets().getFirstTarget();
                assertEquals(targetId == null ? two : targetId, chosen);
            }
        }
        if (checkpoints.size() == 0 || !point.equals(checkpoints.get(checkpoints.size() - 1))) {
            checkpoints.add(point);
        }
    }

    @Test public void castAndResolve() throws Exception {
        String spell = field(input, "spell");
        String target = field(input, "target");
        String response = field(input, "response");
        for (JsonElement entry : input.getAsJsonObject("setup").getAsJsonArray("objects")) {
            JsonObject object = entry.getAsJsonObject();
            addCard(Zone.valueOf(field(object, "zone").toUpperCase(Locale.ROOT)),
                    "One".equals(field(object, "owner")) ? playerA : playerB, field(object, "card"));
        }
        if ("Player:Two".equals(target)) {
            castSpell(1, MAIN, playerA, spell, playerB);
        } else {
            castSpell(1, MAIN, playerA, spell, target);
        }
        switch (response) {
            case "none":
                break;
            case "bounce":
            case "reenter":
                castSpell(1, MAIN, playerA, "Unsummon", target, spell, StackClause.WHILE_ON_STACK);
                break;
            case "protect-red":
            case "protect-blue":
                castSpell(1, MAIN, playerB, "Brave the Elements", TestPlayer.NO_TARGET, spell, StackClause.WHILE_ON_STACK);
                setChoice(playerB, "protect-red".equals(response) ? "Red" : "Blue");
                break;
            case "shield":
                castSpell(1, MAIN, playerB, "Mending Hands", target, spell, StackClause.WHILE_ON_STACK);
                break;
            case "growth":
                castSpell(1, MAIN, playerB, "Giant Growth", target, spell, StackClause.WHILE_ON_STACK);
                break;
            case "bauble":
                activateAbility(1, MAIN, playerA, "{T}, Sacrifice {this}", playerB);
                break;
            case "extraction":
                castSpell(1, MAIN, playerB, "Surgical Extraction", "Mishra's Bauble", spell, StackClause.WHILE_ON_STACK);
                setChoice(playerB, false); // Pay black mana, rather than life.
                setChoice(playerB, "Mishra's Bauble");
                break;
            default:
                throw new AssertionError(response);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertNotNull(candidates);
        if ("reenter".equals(response)) assertTrue(flashQueued);
        assertTrue(checkpoints.size() >= 3);
        JsonObject output = new JsonObject();
        output.add("candidates", candidates);
        output.add("checkpoints", checkpoints);
        Path path = Paths.get(System.getProperty("magicai.redDamage.output"), field(input, "id") + ".json");
        Files.write(path, (GSON.toJson(output) + "\n").getBytes(StandardCharsets.UTF_8), StandardOpenOption.CREATE_NEW);
    }
}
