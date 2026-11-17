package org.mage.test.magicai;

import com.google.gson.*;
import mage.constants.*;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.StackObject;
import org.junit.Test;
import org.mage.test.cards.battle.BattleDuelTest;
import org.mage.test.player.TestPlayer;
import java.nio.file.*;
import java.util.*;

/** Calls the pinned original bodies unchanged. Records real priority boundaries,
 * including companion tokens, protectors and the actual transformed back face.
 * These native results alone do not qualify a Rust translation or any card. */
public class MagicAiM03CCombatTraceTest extends BattleDuelTest {
    private JsonArray checkpoints;
    private JsonObject previous;
    private String failureMessage;
    private Game lastGame;
    private String seat(UUID id) {
        if (id == null) return "none";
        if (id.equals(playerA.getId())) return "One";
        if (id.equals(playerB.getId())) return "Two";
        throw new AssertionError("unknown player");
    }
    private void capture(Game game) { capture(game, "priority"); }
    private void capture(Game game, String phase) {
        if (checkpoints == null || game.isSimulation()) return;
        lastGame = game;
        JsonObject row = new JsonObject();
        row.addProperty("phase", phase);
        row.addProperty("sequence", checkpoints.size());
        row.addProperty("turn", game.getTurnNum());
        row.addProperty("step", game.getTurnStepType().toString());
        JsonArray permanents = new JsonArray();
        List<Permanent> sorted = new ArrayList<>(game.getBattlefield().getAllActivePermanents());
        sorted.sort(Comparator.comparing(Permanent::getName).thenComparing(p -> seat(p.getControllerId())));
        for (Permanent p : sorted) {
            JsonObject o = new JsonObject();
            o.addProperty("id", p.getId().toString());
            o.addProperty("name", p.getName()); o.addProperty("owner", seat(p.getOwnerId()));
            o.addProperty("controller", seat(p.getControllerId()));
            o.addProperty("protector", seat(p.getProtectorId()));
            o.addProperty("defense", p.getCounters(game).getCount(CounterType.DEFENSE));
            o.addProperty("loyalty", p.getCounters(game).getCount(CounterType.LOYALTY));
            o.addProperty("damage", p.getDamage()); o.addProperty("tapped", p.isTapped());
            o.addProperty("power", p.getPower().getValue()); o.addProperty("toughness", p.getToughness().getValue());
            permanents.add(o);
        }
        row.add("battlefield", permanents);
        JsonArray life = new JsonArray(); life.add(game.getPlayer(playerA.getId()).getLife()); life.add(game.getPlayer(playerB.getId()).getLife()); row.add("life", life);
        JsonArray groups = new JsonArray();
        JsonArray legalBlocks = new JsonArray();
        for (mage.game.combat.CombatGroup group : game.getCombat().getGroups()) {
            JsonObject g = new JsonObject();
            g.addProperty("destination", group.getDefenderId() == null ? "none" : group.getDefenderId().toString());
            g.addProperty("defender", seat(group.getDefendingPlayerId()));
            g.add("attackers", new Gson().toJsonTree(group.getAttackers()));
            g.add("blockers", new Gson().toJsonTree(group.getBlockers())); groups.add(g);
            for (Permanent blocker : sorted) {
                if (!blocker.isCreature(game) || blocker.isTapped() || !group.canBlock(blocker, game)) continue;
                for (UUID attacker : group.getAttackers()) {
                    JsonObject pair = new JsonObject(); pair.addProperty("blocker", blocker.getId().toString());
                    pair.addProperty("attacker", attacker.toString()); legalBlocks.add(pair);
                }
            }
        }
        row.add("groups", groups); row.add("legal_blocks", legalBlocks);
        JsonArray legalAttacks = new JsonArray();
        for (Permanent attacker : sorted) {
            if (!attacker.isCreature(game) || !attacker.getControllerId().equals(game.getActivePlayerId())) continue;
            for (Permanent destination : sorted) {
                if (!(destination.isBattle(game) || destination.isPlaneswalker(game))) continue;
                JsonObject pair = new JsonObject(); pair.addProperty("attacker", attacker.getId().toString());
                pair.addProperty("destination", destination.getId().toString());
                pair.addProperty("allowed", attacker.canAttack(destination.getId(), game)); legalAttacks.add(pair);
            }
        }
        row.add("attack_legality", legalAttacks);
        JsonArray stack = new JsonArray();
        for (StackObject item : game.getStack()) {
            JsonObject o = new JsonObject(); o.addProperty("name", item.getName());
            o.addProperty("controller", seat(item.getControllerId()));
            o.addProperty("kind", item.getStackAbility().getClass().getSimpleName()); stack.add(o);
        }
        row.add("stack", stack);
        JsonArray graves = new JsonArray();
        for (UUID actor : Arrays.asList(playerA.getId(), playerB.getId())) {
            List<String> names = new ArrayList<>();
            for (mage.cards.Card card : game.getPlayer(actor).getGraveyard().getCards(game)) names.add(card.getName());
            Collections.sort(names); graves.add(new Gson().toJsonTree(names));
        }
        row.add("graveyards", graves);
        JsonObject candidates = new JsonObject();
        for (String name : Arrays.asList("Lightning Bolt", "Unholy Heat", "Stifle", "Explosive Impact")) {
            mage.cards.Card card = game.getCards().stream().filter(c -> c.getName().equals(name)).findFirst().orElse(null);
            if (card == null) continue;
            mage.abilities.Ability ability = card.getSpellAbility().copy(); ability.setControllerId(card.getOwnerId()); ability.getTargets().clearChosen();
            mage.target.Target target = ability.getTargets().get(0);
            List<String> legal = new ArrayList<>();
            for (UUID player : Arrays.asList(playerA.getId(), playerB.getId())) if (target.canTarget(ability.getControllerId(), player, ability, game)) legal.add("Player:" + seat(player));
            for (Permanent permanent : game.getBattlefield().getAllActivePermanents()) if (target.canTarget(ability.getControllerId(), permanent.getId(), ability, game)) legal.add(permanent.getName());
            for (StackObject item : game.getStack()) if (target.canTarget(ability.getControllerId(), item.getId(), ability, game)) legal.add("Stack:" + item.getName());
            Collections.sort(legal); candidates.add(name, new Gson().toJsonTree(legal));
        }
        row.add("candidates", candidates);
        if (!row.equals(previous)) { checkpoints.add(row); previous = row; }
    }
    private static class CombatWatcher extends mage.watchers.Watcher {
        private final MagicAiM03CCombatTraceTest trace;
        CombatWatcher(MagicAiM03CCombatTraceTest trace) { super(WatcherScope.GAME); this.trace = trace; }
        @Override public CombatWatcher copy() { return new CombatWatcher(trace); }
        @Override public void watch(mage.game.events.GameEvent event, Game game) {
            if (game.isSimulation()) return;
            if (event.getType() == mage.game.events.GameEvent.EventType.COMBAT_DAMAGE_STEP_PRE) trace.capture(game, "pre_damage");
            if (event.getType() == mage.game.events.GameEvent.EventType.COMBAT_DAMAGE_STEP_PRIORITY) trace.capture(game, "pre_sba");
            if (event instanceof mage.game.events.DamagedEvent && ((mage.game.events.DamagedEvent) event).isCombatDamage()) {
                trace.capture(game, "damage_event");
                JsonObject row = trace.checkpoints.get(trace.checkpoints.size()-1).getAsJsonObject();
                JsonObject damage = new JsonObject(); damage.addProperty("source", event.getSourceId().toString());
                damage.addProperty("recipient", event.getTargetId().toString()); damage.addProperty("amount", event.getAmount());
                row.add("damage", damage);
            }
        }
    }
    private static class RecordingPlayer extends TestPlayer {
        private final MagicAiM03CCombatTraceTest trace;
        RecordingPlayer(String name, RangeOfInfluence range, MagicAiM03CCombatTraceTest trace) {
            super(new org.mage.test.player.TestComputerPlayer(name, range)); this.trace = trace;
        }
        RecordingPlayer(RecordingPlayer p) { super(p); trace = p.trace; }
        @Override public TestPlayer copy() { return new RecordingPlayer(this); }
        @Override public void selectAttackers(Game game, UUID attackingPlayerId) {
            game.getState().addWatcher(new CombatWatcher(trace));
            trace.capture(game, "pre_attack");
            try { super.selectAttackers(game, attackingPlayerId); }
            finally { trace.capture(game, "post_attack"); }
        }
        @Override public void selectBlockers(mage.abilities.Ability source, Game game, UUID defendingPlayerId) {
            trace.capture(game, "pre_block"); super.selectBlockers(source, game, defendingPlayerId); trace.capture(game, "post_block");
        }
        @Override public boolean priority(Game game) {
            trace.capture(game); boolean result = super.priority(game); trace.capture(game); return result;
        }
    }
    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) { return new RecordingPlayer(name, range, this); }
    private void save(String method, boolean passed) throws Exception {
        JsonObject result = new JsonObject(); result.addProperty("original_method", method);
        result.addProperty("original_assertions_passed", passed);
        result.addProperty("strict_failure", failureMessage); result.add("checkpoints", checkpoints);
        Path out = Paths.get(System.getProperty("magicai.output")); Files.createDirectories(out);
        Files.write(out.resolve(method + ".json"), new GsonBuilder().setPrettyPrinting().create().toJson(result).getBytes(java.nio.charset.StandardCharsets.UTF_8), StandardOpenOption.CREATE_NEW);
    }
    @Test public void recordAttack() throws Exception {
        checkpoints = new JsonArray(); previous = null; boolean passed = false;
        try { super.testAttackBattle(); passed = true; } finally { save("testAttackBattle", passed); }
    }
    @Test public void recordBlocked() throws Exception {
        checkpoints = new JsonArray(); previous = null; boolean passed = false;
        try { super.testAttackBattleBlock(); passed = true; } finally { save("testAttackBattleBlock", passed); }
    }
    @Test public void recordProtector() throws Exception {
        checkpoints = new JsonArray(); previous = null; boolean passed = false;
        try { super.testCantAttackBattleYouProtect(); passed = true; }
        catch (AssertionError failure) {
            String message = failure.getMessage();
            if (message == null || !message.contains("Missing ATTACKER def for turn 2")
                    || !message.contains("select attackers must use attack command but don't")) throw failure;
            failureMessage = message;
            capture(lastGame, "strict_rejection");
        } finally { save("testCantAttackBattleYouProtect", passed); }
        org.junit.Assert.assertFalse("Illegal scripted attack unexpectedly passed original assertions", passed);
        org.junit.Assert.assertNotNull("Expected narrowly matched strict-mode rejection", failureMessage);
    }
}
