package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.ComputerUtilCost;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.GameActionUtil;
import forge.game.card.Card;
import forge.game.card.CounterType;
import forge.game.cost.CostAdjustment;
import forge.game.cost.CostExile;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.function.Consumer;

import static org.testng.Assert.*;

/** Runs pinned card scripts with in-process cast, payment and priority choices. */
public class MagicAiNegationCostExileTest extends AITest {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().serializeNulls().create();
    private static final String FORCE = "Force of Negation";
    private static final String BOLT = "Lightning Bolt";
    private static final String PONDER = "Ponder";
    private static final String FAMILIAR = "Stonebinder's Familiar";
    private static final List<ZoneType> ZONES = List.of(
            ZoneType.Hand, ZoneType.Battlefield, ZoneType.Graveyard, ZoneType.Exile);

    @DataProvider(name = "windows")
    public Object[][] windows() throws Exception {
        var specs = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.card11.costexile.input"))));
        var rows = new ArrayList<Object[]>();
        specs.getAsJsonArray().forEach(row -> rows.add(new Object[]{row.getAsJsonObject()}));
        return rows.toArray(Object[][]::new);
    }

    @Test(dataProvider = "windows")
    public void run(JsonObject spec) throws Exception {
        var window = new Window(initAndCreateGame(), spec);
        window.run();
        Files.writeString(Path.of(System.getProperty("magicai.card11.costexile.output"),
                spec.get("name").getAsString() + ".json"), JSON.toJson(window.trace));
    }

    private class Window {
        final Game game;
        final Player active;
        final Player caster;
        final String answerName;
        final boolean pitch;
        final JsonObject trace = new JsonObject();
        final JsonObject points = new JsonObject();
        final JsonObject payments = new JsonObject();
        final JsonObject probe = new JsonObject();
        final Map<Integer, Integer> stackIds = new HashMap<>();

        Window(Game game, JsonObject spec) {
            this.game = game;
            active = game.getPlayers().get(0);
            caster = game.getPlayers().get(1);
            active.setLife(20, null);
            caster.setLife(20, null);
            game.getPhaseHandler().devModeSet(PhaseType.MAIN1, active);
            assertSame(game.getPhaseHandler().getPlayerTurn(), active);
            answerName = spec.get("answer").getAsString();
            pitch = spec.get("pitch").getAsBoolean();
            for (var item : spec.getAsJsonArray("objects")) {
                var row = item.getAsJsonArray();
                addCardToZone(row.get(0).getAsString(), row.get(1).getAsString().equals("active") ? active : caster,
                        ZoneType.valueOf(row.get(2).getAsString()));
            }
            settle();
            trace.add("checkpoints", points);
            trace.add("payments", payments);
            trace.add("probe", probe);
        }

        void run() {
            checkpoint("setup");
            if (pitch) {
                tap(active, "Plains", MagicColor.WHITE);
                play("familiar", printed(active, FAMILIAR), sa -> {});
                resolve();
                checkpoint("familiar-resolved");
            }
            tap(active, "Mountain", MagicColor.RED);
            Card boltInHand = only(active, BOLT, ZoneType.Hand);
            SpellAbility boltAbility = printed(active, BOLT);
            if (pitch) tap(active, "Mountain", MagicColor.RED);
            SpellAbility bolt = play("bolt", boltAbility, sa -> {
                assertTrue(sa.canTarget(caster));
                sa.getTargets().add(caster);
            });
            checkpoint("before-answer");
            SpellAbility answer = answer(bolt);
            checkpoint("after-answer");
            if (pitch) {
                assertTopTrigger();
                resolve();
                assertSame(game.getStack().peekAbility(), answer);
                checkpoint("after-pitch-trigger");
            }
            resolve();
            checkpoint("after-counter");
            if (!pitch) {
                assertTopTrigger();
                resolve();
            }
            checkpoint("final");

            assertTrue(game.getStack().isEmpty());
            Card exiled = only(active, BOLT, ZoneType.Exile);
            assertEquals(exiled.getId(), boltInHand.getId());
            assertNotEquals(exiled.getGameTimestamp(), bolt.getHostCard().getGameTimestamp());
            assertEquals(exiled.getCounters(CounterType.getType("VOID")), FORCE.equals(answerName) ? 0 : 1);
            assertEquals(only(active, FAMILIAR, ZoneType.Battlefield).getCounters(CounterType.getType("P1P1")), 1);
            if (!pitch) {
                assertEquals(only(caster, FAMILIAR, ZoneType.Battlefield).getCounters(CounterType.getType("P1P1")), 0);
            }
        }

        SpellAbility answer(SpellAbility bolt) {
            SpellAbility printed = printed(caster, answerName);
            probe.addProperty("printed_total", total(printed));
            var targets = new ArrayList<Integer>();
            for (var item : game.getStack()) {
                if (printed.canTargetSpellAbility(item.getSpellAbility())) targets.add(item.getId());
            }
            assertEquals(targets, List.of(stackIds.get(bolt.getId())));
            probe.add("targets", JSON.toJsonTree(targets));
            SpellAbility selected = printed;
            Card ponder = null;
            if (FORCE.equals(answerName)) {
                var alternatives = GameActionUtil.getAlternativeCosts(printed, caster, true);
                assertEquals(alternatives.size(), 1);
                SpellAbility alternative = alternatives.get(0);
                alternative.setActivatingPlayer(caster);
                probe.addProperty("pitch_total", total(alternative));
                var cost = alternative.getPayCosts().getCostParts().stream()
                        .filter(CostExile.class::isInstance).map(CostExile.class::cast).findFirst().orElseThrow();
                var cards = ComputerUtil.chooseExileFrom(caster, cost, printed.getHostCard(), 1, alternative, false);
                assertEquals(cost.getFrom(), List.of(ZoneType.Hand));
                assertEquals(cards.size(), 1);
                ponder = only(caster, PONDER, ZoneType.Hand);
                assertSame(cards.getFirst(), ponder);
                probe.add("pitch_candidates", JSON.toJsonTree(cards.stream().map(this::zoneId).toList()));
                if (pitch) selected = alternative;
            }
            int lands = pitch ? 1 : FORCE.equals(answerName) ? 3 : 2;
            for (int i = 0; i < lands; i++) tap(caster, "Island", MagicColor.BLUE);
            assertTrue(selected.canPlay());
            assertTrue(ComputerUtilCost.canPayCost(selected, caster, false));
            SpellAbility committed = play("answer", selected, sa -> {
                assertTrue(sa.canTargetSpellAbility(bolt));
                sa.getTargets().add(bolt);
            });
            if (pitch) {
                Card exiled = only(caster, PONDER, ZoneType.Exile);
                assertNotNull(ponder);
                assertEquals(exiled.getId(), ponder.getId());
                assertNotEquals(exiled.getGameTimestamp(), ponder.getGameTimestamp());
            }
            return committed;
        }

        String total(SpellAbility ability) {
            var adjusted = CostAdjustment.adjust(ability.getPayCosts(), ability, false).getCostMana();
            return adjusted == null ? "{0}" : adjusted.getMana().toString();
        }

        Card only(Player player, String name, ZoneType zone) {
            var cards = player.getCardsIn(zone).stream().filter(c -> name.equals(c.getName())).toList();
            assertEquals(cards.size(), 1, name + " in " + zone);
            return cards.get(0);
        }

        SpellAbility printed(Player player, String name) {
            SpellAbility ability = only(player, name, ZoneType.Hand).getFirstSpellAbility();
            ability.setActivatingPlayer(player);
            return ability;
        }

        void tap(Player player, String landName, byte color) {
            var land = player.getCardsIn(ZoneType.Battlefield).stream()
                    .filter(c -> landName.equals(c.getName()) && !c.isTapped()).findFirst().orElseThrow();
            var ability = land.getManaAbilities().stream()
                    .filter(sa -> sa.getManaPart().canProduce(MagicColor.toShortString(color), sa))
                    .findFirst().orElseThrow();
            ability.setActivatingPlayer(player);
            assertTrue(ComputerUtil.playNoStack(player, ability, game, false));
        }

        SpellAbility play(String label, SpellAbility ability, Consumer<SpellAbility> targets) {
            var player = ability.getActivatingPlayer();
            int life = player.getLife();
            assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability, targets), ability.toString());
            settle();
            for (var item : game.getStack()) {
                SpellAbility committed = item.getSpellAbility();
                if (!committed.isSpell() || committed.getHostCard().getId() != ability.getHostCard().getId()) continue;
                var payment = new JsonObject();
                var spent = new JsonArray();
                for (byte color : MagicColor.WUBRGC) {
                    spent.add(committed.getPayingMana().stream().filter(mana -> mana.getColor() == color).count());
                }
                payment.add("mana_spent", spent);
                payment.addProperty("life_paid", life - player.getLife());
                for (Card cost : committed.getPaidList(CostExile.HashLKIListKey)) {
                    payment.addProperty("pitch_card", zoneId(cost));
                }
                payments.add(label, payment);
                return committed;
            }
            throw new AssertionError(label + " failed to enter the stack");
        }

        void assertTopTrigger() {
            var ability = game.getStack().peekAbility();
            assertTrue(ability.isTrigger());
            assertEquals(ability.getHostCard().getName(), FAMILIAR);
            assertSame(ability.getActivatingPlayer(), active);
        }

        void resolve() {
            game.getStack().resolveStack();
            settle();
        }

        void settle() {
            game.getAction().checkStateEffects(false, new HashSet<>());
            game.getStack().addAllTriggeredAbilitiesToStack();
        }

        String role(Player player) {
            if (player == active) return "active";
            assertSame(player, caster);
            return "caster";
        }

        String zoneId(Card card) {
            return card.getId() + "@" + card.getGameTimestamp();
        }

        JsonObject cardData(Card card) {
            var row = new JsonObject();
            row.addProperty("id", zoneId(card));
            row.addProperty("physical_id", card.getId());
            row.addProperty("card", card.getName());
            row.addProperty("owner", role(card.getOwner()));
            return row;
        }

        void checkpoint(String label) {
            var stack = new ArrayList<JsonObject>();
            for (var item : game.getStack()) stackIds.put(item.getSpellAbility().getId(), item.getId());
            for (var item : game.getStack()) {
                var ability = item.getSpellAbility();
                var row = cardData(ability.getHostCard());
                row.addProperty("card_id", zoneId(ability.getHostCard()));
                row.addProperty("id", item.getId());
                row.addProperty("ability_id", ability.getId());
                row.addProperty("controller", role(ability.getActivatingPlayer()));
                row.addProperty("kind", ability.isTrigger() ? "triggered" : "spell");
                var targets = new JsonArray();
                for (var target : ability.getTargets()) {
                    var choice = new JsonObject();
                    if (target instanceof SpellAbility sa) choice.addProperty("stack", stackIds.get(sa.getId()));
                    else if (target instanceof Player player) choice.addProperty("player", role(player));
                    else throw new AssertionError(target);
                    targets.add(choice);
                }
                row.add("targets", targets);
                stack.add(row);
            }
            Collections.reverse(stack);
            var zones = new JsonArray();
            var mana = new JsonArray();
            for (Player player : List.of(active, caster)) {
                for (ZoneType zone : ZONES) {
                    for (Card card : player.getCardsIn(zone)) {
                        var row = cardData(card);
                        row.addProperty("zone", zone.name());
                        row.addProperty("void", card.getCounters(CounterType.getType("VOID")));
                        row.addProperty("plus_one", card.getCounters(CounterType.getType("P1P1")));
                        if (zone == ZoneType.Battlefield) {
                            row.addProperty("controller", role(card.getController()));
                            row.addProperty("tapped", card.isTapped());
                            if (card.isCreature()) row.add("stats", JSON.toJsonTree(List.of(card.getNetPower(), card.getNetToughness())));
                        }
                        zones.add(row);
                    }
                }
                var pool = new JsonArray();
                for (byte color : MagicColor.WUBRGC) pool.add(player.getManaPool().getAmountOfColor(color));
                mana.add(pool);
            }
            var point = new JsonObject();
            point.add("stack", JSON.toJsonTree(stack));
            point.add("zones", zones);
            point.add("mana", mana);
            point.add("life", JSON.toJsonTree(List.of(active.getLife(), caster.getLife())));
            points.add(label, point);
        }
    }
}
