package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.ComputerUtilCost;
import forge.ai.PlayerControllerAi;
import forge.card.ColorSet;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.GameActionUtil;
import forge.game.card.Card;
import forge.game.card.CardLists;
import forge.game.card.CardPredicates;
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

/** Pinned card scripts with authored in-process cast, color and priority choices. */
public class MagicAiNegationPitchColorTest extends AITest {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().create();
    private static final String FORCE = "Force of Negation";
    private static final String BOLT = "Lightning Bolt";
    private static final String PAINTER = "Painter's Servant";
    private static final String DISENCHANT = "Disenchant";
    private static final List<ZoneType> ZONES = List.of(
            ZoneType.Hand, ZoneType.Battlefield, ZoneType.Graveyard, ZoneType.Exile);
    private static final List<String> COLORS = List.of("White", "Blue", "Black", "Red", "Green");

    @DataProvider(name = "windows")
    public Object[][] windows() throws Exception {
        var specs = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.card11.pitchcolor.input"))));
        var rows = new ArrayList<Object[]>();
        specs.getAsJsonArray().forEach(row -> rows.add(new Object[]{row.getAsJsonObject()}));
        return rows.toArray(Object[][]::new);
    }

    @Test(dataProvider = "windows")
    public void run(JsonObject spec) throws Exception {
        var window = new Window(initAndCreateGame(), spec);
        window.run(spec);
        Files.writeString(Path.of(System.getProperty("magicai.card11.pitchcolor.output"),
                spec.get("name").getAsString() + ".json"), JSON.toJson(window.trace));
    }

    private class Window {
        final Game game;
        final Player active;
        final Player caster;
        final JsonObject trace = new JsonObject();
        final JsonObject points = new JsonObject();
        final JsonObject probes = new JsonObject();
        final JsonObject payments = new JsonObject();
        final Map<Integer, Integer> stackIds = new HashMap<>();

        Window(Game game, JsonObject spec) {
            this.game = game;
            active = game.getPlayers().get(0);
            caster = game.getPlayers().get(1);
            active.setLife(20, null);
            caster.setLife(20, null);
            game.getPhaseHandler().devModeSet(PhaseType.MAIN1, active);
            assertSame(game.getPhaseHandler().getPlayerTurn(), active);
            for (var object : spec.getAsJsonArray("objects")) {
                var row = object.getAsJsonArray();
                addCardToZone(row.get(0).getAsString(), row.get(1).getAsString().equals("active") ? active : caster,
                        ZoneType.valueOf(row.get(2).getAsString()));
            }
            settle();
            trace.add("points", points);
            trace.add("probes", probes);
            trace.add("payments", payments);
        }

        void run(JsonObject spec) {
            point("setup");
            var painter = find(active, PAINTER, ZoneType.Hand);
            if (painter != null) {
                tap(active, "Mountain", MagicColor.RED, 2);
                play("painter", printed(active, PAINTER), sa -> {});
                active.runWithController(this::resolve, new PlayerControllerAi(game, active, active.getLobbyPlayer()) {
                    @Override public ColorSet chooseColors(String message, SpellAbility sa, int min, int max, ColorSet colors) {
                        assertEquals(sa.getHostCard().getName(), PAINTER);
                        assertEquals(min, 1);
                        assertEquals(max, 1);
                        assertTrue(colors.hasAnyColor(MagicColor.BLUE));
                        trace.addProperty("painter_choice", "Blue");
                        return ColorSet.fromMask(MagicColor.BLUE);
                    }
                });
                assertTrue(only(active, PAINTER, ZoneType.Battlefield).getColor().hasAnyColor(MagicColor.BLUE));
                point("painter-resolved");
            }
            if (spec.has("remove_painter") && spec.get("remove_painter").getAsBoolean()) {
                Card target = only(active, PAINTER, ZoneType.Battlefield);
                tap(active, "Plains", MagicColor.WHITE, 2);
                SpellAbility removal = play("removal", printed(active, DISENCHANT), sa -> {
                    assertTrue(sa.canTarget(target));
                    sa.getTargets().add(target);
                });
                point("removal-on-stack");
                probe("removal-on-stack", removal, List.of("Mist Intruder", "Unholy Heat"));
                resolve();
                assertNotEquals(only(active, PAINTER, ZoneType.Graveyard).getGameTimestamp(), target.getGameTimestamp());
                point("painter-left");
            }

            tap(active, "Mountain", MagicColor.RED, 1);
            SpellAbility bolt = play("bolt", printed(active, BOLT), sa -> {
                assertTrue(sa.canTarget(caster));
                sa.getTargets().add(caster);
            });
            point("before-answer");
            String pitch = spec.get("pitch").isJsonNull() ? null : spec.get("pitch").getAsString();
            SpellAbility alternative = probe("before-answer", bolt, pitch == null ? List.of() : List.of(pitch));
            SpellAbility selected = pitch == null ? printed(caster, FORCE) : alternative;
            if (pitch == null) tap(caster, "Island", MagicColor.BLUE, 3);
            assertTrue(selected.canPlay());
            assertTrue(ComputerUtilCost.canPayCost(selected, caster, false));
            play("answer", selected, sa -> {
                assertTrue(sa.canTargetSpellAbility(bolt));
                sa.getTargets().add(bolt);
            });
            if (pitch != null) assertNotNull(only(caster, pitch, ZoneType.Exile));
            point("after-answer");
            resolve();
            assertTrue(game.getStack().isEmpty());
            assertNotNull(only(active, BOLT, ZoneType.Exile));
            assertNotNull(only(caster, FORCE, ZoneType.Graveyard));
            point("final");
        }

        SpellAbility probe(String label, SpellAbility target, List<String> expected) {
            SpellAbility normal = printed(caster, FORCE);
            var alternatives = GameActionUtil.getAlternativeCosts(normal, caster, true);
            assertEquals(alternatives.size(), 1);
            SpellAbility alternative = alternatives.get(0);
            var exile = alternative.getPayCosts().getCostPartByType(CostExile.class);
            assertEquals(exile.getFrom(), List.of(ZoneType.Hand));
            assertEquals(exile.zoneRestriction, 1);
            var cards = CardLists.getValidCards(caster.getCardsIn(exile.getFrom()),
                    exile.getType().split(";"), caster, alternative.getHostCard(), alternative);
            cards = CardLists.filter(cards, CardPredicates.canExiledBy(alternative, false));
            assertEquals(cards.stream().map(Card::getName).sorted().toList(), expected);
            boolean payable = exile.canPay(alternative, caster, false);
            assertEquals(payable, !expected.isEmpty());
            var targets = new ArrayList<Integer>();
            for (var item : game.getStack()) {
                if (normal.canTargetSpellAbility(item.getSpellAbility())) targets.add(item.getId());
            }
            assertEquals(targets, List.of(stackIds.get(target.getId())));
            var row = new JsonObject();
            row.add("targets", JSON.toJsonTree(targets));
            row.add("candidates", JSON.toJsonTree(cards.stream().map(this::zoneId).toList()));
            row.addProperty("printed_total", total(normal));
            row.addProperty("defined_pitch_total", total(alternative));
            row.addProperty("pitch_payable", payable);
            probes.add(label, row);
            return alternative;
        }

        String total(SpellAbility ability) {
            var adjusted = CostAdjustment.adjust(ability.getPayCosts(), ability, false).getCostMana();
            return adjusted == null ? "{0}" : adjusted.getMana().toString();
        }

        Card find(Player player, String name, ZoneType zone) {
            var cards = player.getCardsIn(zone).stream().filter(c -> name.equals(c.getName())).toList();
            assertTrue(cards.size() <= 1, name + " in " + zone);
            return cards.isEmpty() ? null : cards.get(0);
        }

        Card only(Player player, String name, ZoneType zone) {
            Card card = find(player, name, zone);
            assertNotNull(card, name + " in " + zone);
            return card;
        }

        SpellAbility printed(Player player, String name) {
            SpellAbility ability = only(player, name, ZoneType.Hand).getFirstSpellAbility();
            ability.setActivatingPlayer(player);
            return ability;
        }

        void tap(Player player, String landName, byte color, int count) {
            for (int i = 0; i < count; i++) {
                var land = player.getCardsIn(ZoneType.Battlefield).stream()
                        .filter(c -> landName.equals(c.getName()) && !c.isTapped()).findFirst().orElseThrow();
                var ability = land.getManaAbilities().stream()
                        .filter(sa -> sa.getManaPart().canProduce(MagicColor.toShortString(color), sa))
                        .findFirst().orElseThrow();
                ability.setActivatingPlayer(player);
                assertTrue(ComputerUtil.playNoStack(player, ability, game, false));
            }
        }

        SpellAbility play(String label, SpellAbility ability, Consumer<SpellAbility> targets) {
            Player actor = ability.getActivatingPlayer();
            int life = actor.getLife();
            assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, targets), ability.toString());
            settle();
            SpellAbility committed = game.getStack().peekAbility();
            assertEquals(committed.getHostCard().getId(), ability.getHostCard().getId());
            var payment = new JsonObject();
            var spent = new JsonArray();
            for (byte color : MagicColor.WUBRGC) {
                spent.add(committed.getPayingMana().stream().filter(mana -> mana.getColor() == color).count());
            }
            payment.add("mana_spent", spent);
            payment.addProperty("life_paid", life - actor.getLife());
            for (Card card : committed.getPaidList(CostExile.HashLKIListKey)) {
                assertFalse(payment.has("pitch_card"));
                payment.addProperty("pitch_card", zoneId(card));
            }
            payments.add(label, payment);
            return committed;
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

        JsonObject cardData(Card card, ZoneType zone) {
            var row = new JsonObject();
            row.addProperty("id", zoneId(card));
            row.addProperty("physical_id", card.getId());
            row.addProperty("card", card.getName());
            row.addProperty("owner", role(card.getOwner()));
            row.addProperty("zone", zone.name());
            var colors = new JsonArray();
            for (int i = 0; i < COLORS.size(); i++) {
                if (card.getColor().hasAnyColor(MagicColor.WUBRGC[i])) colors.add(COLORS.get(i));
            }
            row.add("colors", colors);
            return row;
        }

        void point(String label) {
            var stack = new ArrayList<JsonObject>();
            for (var item : game.getStack()) stackIds.put(item.getSpellAbility().getId(), item.getId());
            for (var item : game.getStack()) {
                SpellAbility ability = item.getSpellAbility();
                assertTrue(ability.isSpell());
                var row = cardData(ability.getHostCard(), ZoneType.Stack);
                row.addProperty("card_id", zoneId(ability.getHostCard()));
                row.addProperty("id", item.getId());
                row.addProperty("controller", role(ability.getActivatingPlayer()));
                var targets = new JsonArray();
                for (var target : ability.getTargets()) {
                    var choice = new JsonObject();
                    if (target instanceof SpellAbility sa) choice.addProperty("stack", stackIds.get(sa.getId()));
                    else if (target instanceof Player player) choice.addProperty("player", role(player));
                    else if (target instanceof Card card) choice.addProperty("object", zoneId(card));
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
                        var row = cardData(card, zone);
                        if (zone == ZoneType.Battlefield) {
                            row.addProperty("controller", role(card.getController()));
                            row.addProperty("tapped", card.isTapped());
                        }
                        zones.add(row);
                    }
                }
                var pool = new JsonArray();
                for (byte color : MagicColor.WUBRGC) pool.add(player.getManaPool().getAmountOfColor(color));
                mana.add(pool);
            }
            var row = new JsonObject();
            row.add("stack", JSON.toJsonTree(stack));
            row.add("zones", zones);
            row.add("mana", mana);
            row.add("life", JSON.toJsonTree(List.of(active.getLife(), caster.getLife())));
            points.add(label, row);
        }
    }
}
