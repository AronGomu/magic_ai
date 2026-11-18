package org.mage.test.magicai;

import com.google.gson.*;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.StackAbility;
import mage.game.stack.StackObject;
import mage.players.ManaPool;
import mage.players.Player;
import mage.target.Target;
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.Collections;
import java.util.List;
import java.util.Set;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

public class MagicAiFallsTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().create();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String FALLS = "Thundering Falls";
    private static final String CONSIGN = "Consign to Memory";
    private static final String TOP = "Gilded Drake";
    private final JsonObject result = new JsonObject();
    private UUID triggerId;
    private UUID sourceId;

    private class TracePlayer extends TestPlayer {
        TracePlayer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        TracePlayer(TracePlayer other) { super(other); }
        @Override public TestPlayer copy() { return new TracePlayer(this); }

        @Override public boolean priority(Game game) {
            capture(game);
            boolean response = super.priority(game);
            capture(game);
            return response;
        }

        @Override public boolean chooseUse(Outcome outcome, String message, Ability source, Game game) {
            if (source.getSourceObject(game) != null && CONSIGN.equals(source.getSourceObject(game).getName())
                    && message.startsWith("Pay ") && message.contains("Replicate")) {
                return false;
            }
            return super.chooseUse(outcome, message, source, game);
        }

        @Override public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            if (source.getSourceObject(game) != null && CONSIGN.equals(source.getSourceObject(game).getName())) {
                Set<UUID> candidates = target.possibleTargets(getId(), source, game);
                assertEquals(playerB.getId(), getId());
                assertEquals(1, candidates.size());
                UUID id = candidates.iterator().next();
                StackObject ability = game.getStack().getStackObject(id);
                assertTrue(ability instanceof StackAbility);
                assertEquals(triggerId, id);
                assertEquals(FALLS, game.getPermanent(ability.getSourceId()).getName());
                target.addTarget(id, source, game);
                result.addProperty("consign_target", FALLS);
                return true;
            }
            return super.chooseTarget(outcome, target, source, game);
        }

        @Override public Player.SurveilResult doSurveil(int count, Ability source, Game game) {
            assertFalse(result.has("surveil"));
            assertEquals(playerA.getId(), getId());
            assertEquals(sourceId, source.getSourceId());
            assertEquals(1, count);
            List<String> cards = getLibrary().getCards(game).stream().limit(count)
                    .map(Card::getName).collect(Collectors.toList());
            assertEquals(Collections.singletonList(TOP), cards);
            Player.SurveilResult choice = super.doSurveil(count, source, game);
            assertTrue(choice.hasSurveilled());
            JsonObject prompt = new JsonObject();
            prompt.add("cards", JSON.toJsonTree(cards));
            prompt.add("graveyard", JSON.toJsonTree(choice.getCardsPutInGraveyard()
                    .getCards(game).stream().map(Card::getName).collect(Collectors.toList())));
            prompt.add("top", JSON.toJsonTree(choice.getCardsPutOnTop()
                    .getCards(game).stream().map(Card::getName).collect(Collectors.toList())));
            result.add("surveil", prompt);
            return choice;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new TracePlayer(name, range);
    }

    private Permanent permanent(Game game, TestPlayer owner, String name) {
        return game.getBattlefield().getAllActivePermanents(owner.getId()).stream()
                .filter(card -> name.equals(card.getName())).findFirst().orElse(null);
    }

    private JsonObject checkpoint(Game game) {
        JsonObject row = new JsonObject();
        Player one = game.getPlayer(playerA.getId());
        Player two = game.getPlayer(playerB.getId());
        Permanent land = permanent(game, playerA, FALLS);
        row.addProperty("falls", land == null ? "graveyard" : land.isTapped() ? "tapped" : "untapped");
        if (land == null) assertTrue(one.getGraveyard().getCards(game).stream().anyMatch(c -> FALLS.equals(c.getName())));
        row.addProperty("orb", permanent(game, playerB, "Torpor Orb") != null);
        row.addProperty("stack", game.getStack().size());
        row.addProperty("library", one.getLibrary().size());
        row.addProperty("power", permanent(game, playerA, "Dragon's Rage Channeler").getPower().getValue());
        row.addProperty("drake_grave", one.getGraveyard().getCards(game).stream().anyMatch(c -> TOP.equals(c.getName())));
        row.addProperty("consign_grave", two.getGraveyard().getCards(game).stream().anyMatch(c -> CONSIGN.equals(c.getName())));
        row.addProperty("wasteland_grave", two.getGraveyard().getCards(game).stream().anyMatch(c -> "Wasteland".equals(c.getName())));
        return row;
    }

    private void capture(Game game) {
        Permanent land = permanent(game, playerA, FALLS);
        if (game.getTurnNum() == 3 && land != null && land.isTapped()) {
            ManaPool pool = game.getPlayer(playerA.getId()).getManaPool();
            if (pool.getBlue() + pool.getRed() > 0 && !result.has("mana")) {
                assertEquals(1, pool.getBlue() + pool.getRed());
                assertEquals(0, game.getStack().size());
                result.addProperty("mana", pool.getBlue() == 1 ? "Blue" : "Red");
            }
        }
        if (game.getTurnNum() != 1 || game.getStep().getType() != MAIN) return;
        int size = game.getStack().size();
        if (size == 1 && land != null && !result.has("entry")) {
            assertTrue(land.isTapped());
            assertFalse(result.has("surveil"));
            StackObject trigger = game.getStack().getFirstOrNull();
            assertTrue(trigger instanceof StackAbility);
            assertEquals(playerA.getId(), trigger.getControllerId());
            assertEquals(land.getId(), trigger.getSourceId());
            triggerId = trigger.getId();
            sourceId = land.getId();
            result.add("entry", checkpoint(game));
        }
        if (!result.has("entry")) return;
        if (size == 2 && !result.has("response")) result.add("response", checkpoint(game));
        if (size == 1 && land == null && !result.has("source_gone")) {
            assertEquals(triggerId, game.getStack().getFirstOrNull().getId());
            result.add("source_gone", checkpoint(game));
        }
        if (size == 0 && !result.has("resolved")) result.add("resolved", checkpoint(game));
    }

    @Test public void keep() throws Exception { run("keep"); }
    @Test public void mill() throws Exception { run("mill"); }
    @Test public void sourceLoss() throws Exception { run("source-loss"); }
    @Test public void consign() throws Exception { run("consign"); }

    private void run(String branch) throws Exception {
        String name = "falls-" + branch + "-One-human-play.json";
        Path input = Paths.get(System.getProperty("magicai.scenarios"), name);
        JsonArray objects = JsonParser.parseString(new String(Files.readAllBytes(input), StandardCharsets.UTF_8)).getAsJsonObject()
                .getAsJsonObject("case").getAsJsonObject("setup").getAsJsonArray("objects");
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
        for (int i = objects.size() - 1; i >= 0; i--) {
            JsonObject object = objects.get(i).getAsJsonObject();
            addCard(Zone.valueOf(object.get("zone").getAsString().toUpperCase(java.util.Locale.ROOT)),
                    "One".equals(object.get("owner").getAsString()) ? playerA : playerB,
                    object.get("card").getAsString());
        }
        playLand(1, MAIN, playerA, FALLS);
        if ("source-loss".equals(branch)) activateAbility(1, MAIN, playerB, "{T}, Sacrifice", FALLS);
        if ("consign".equals(branch)) {
            castSpell(1, MAIN, playerB, CONSIGN, TestPlayer.NO_TARGET,
                    "surveil 1", StackClause.WHILE_ON_STACK);
        } else {
            addTarget(playerA, "keep".equals(branch) ? TestPlayer.TARGET_SKIP : TOP);
        }
        if ("source-loss".equals(branch)) {
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
        } else {
            activateManaAbility(3, MAIN, playerA, "{T}: Add {" + ("mill".equals(branch) ? "R" : "U") + "}");
            setStopAt(3, PhaseStep.BEGIN_COMBAT);
        }
        setStrictChooseMode(true);
        execute();
        assertTrue(result.has("entry"));
        assertTrue(result.has("resolved"));
        assertEquals(!"consign".equals(branch), result.has("surveil"));
        assertEquals(!"source-loss".equals(branch), result.has("mana"));
        Files.write(Paths.get(System.getProperty("magicai.output"), name), JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
