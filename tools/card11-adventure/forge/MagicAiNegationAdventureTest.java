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
import java.util.HashSet;
import java.util.List;
import java.util.function.Consumer;

import static org.testng.Assert.*;

public class MagicAiNegationAdventureTest extends AITest {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().create();
    private static final String KNIGHT = "Foulmire Knight";
    private static final String INSIGHT = "Profane Insight";
    private static final String FORCE = "Force of Negation";

    @DataProvider(name = "windows")
    public Object[][] windows() throws Exception {
        JsonObject spec = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.card11.adventure.input")))).getAsJsonObject();
        var rows = new ArrayList<Object[]>();
        spec.getAsJsonArray("windows").forEach(window -> rows.add(new Object[]{
                window.getAsJsonObject(), spec.getAsJsonArray("objects")}));
        return rows.toArray(Object[][]::new);
    }

    @Test(dataProvider = "windows")
    public void run(JsonObject spec, JsonArray objects) throws Exception {
        Window window = new Window(initAndCreateGame(), objects);
        JsonObject trace = window.run(spec.get("countered").getAsBoolean());
        Files.writeString(Path.of(System.getProperty("magicai.card11.adventure.output"),
                spec.get("name").getAsString() + ".json"), JSON.toJson(trace));
    }

    private class Window {
        final Game game;
        final Player active;
        final Player responder;
        final JsonObject points = new JsonObject();
        final JsonObject payments = new JsonObject();
        final JsonObject trace = new JsonObject();

        Window(Game game, JsonArray objects) {
            this.game = game;
            active = game.getPlayers().get(0);
            responder = game.getPlayers().get(1);
            active.setLife(20, null);
            responder.setLife(20, null);
            game.getPhaseHandler().devModeSet(PhaseType.MAIN1, active);
            for (var entry : objects) {
                var row = entry.getAsJsonArray();
                Player player = row.get(1).getAsString().equals("active") ? active : responder;
                addCardToZone(row.get(0).getAsString(), player, ZoneType.valueOf(row.get(2).getAsString()));
            }
            settle();
            trace.add("points", points);
            trace.add("payments", payments);
        }

        JsonObject run(boolean countered) {
            Card hand = find(active, KNIGHT, ZoneType.Hand);
            point("setup", hand, ZoneType.Hand);
            tapSwamps(3);
            assertEquals(castChoices(hand), List.of(true, true));
            SpellAbility insight = play("adventure", form(hand, true), sa -> {});
            Card onStack = insight.getHostCard();
            assertEquals(onStack.getName(), INSIGHT);
            assertEquals(onStack.getId(), hand.getId());
            point("adventure-on-stack", onStack, ZoneType.Stack);
            SpellAbility normalForce = find(responder, FORCE, ZoneType.Hand).getFirstSpellAbility();
            normalForce.setActivatingPlayer(responder);
            assertTrue(normalForce.canTargetSpellAbility(insight));
            trace.addProperty("force_targets_adventure", true);
            if (countered) {
                var alternatives = GameActionUtil.getAlternativeCosts(normalForce, responder, true);
                assertEquals(alternatives.size(), 1);
                SpellAbility alternate = alternatives.get(0);
                assertTrue(ComputerUtilCost.canPayCost(alternate, responder, false));
                SpellAbility force = play("force", alternate, sa -> {
                    assertTrue(sa.canTargetSpellAbility(insight));
                    sa.getTargets().add(insight);
                });
                var paid = new ArrayList<String>();
                force.getPaidList(CostExile.HashLKIListKey).forEach(card -> paid.add(card.getName()));
                assertEquals(paid, List.of("Ponder"));
                assertEquals(force.getTargets().iterator().next(), insight);
                point("force-on-stack", onStack, ZoneType.Stack);
            }
            resolve();
            assertTrue(game.getStack().isEmpty());
            Card exile = find(active, KNIGHT, ZoneType.Exile);
            assertEquals(exile.getId(), hand.getId());
            assertNotEquals(exile.getGameTimestamp(), hand.getGameTimestamp());
            point("adventure-departed", exile, ZoneType.Exile);
            assertEquals(exile.isOnAdventure(), !countered);
            assertEquals(untappedSwamps().size(), 3);
            List<Boolean> choices = castChoices(exile);
            assertEquals(choices, List.of(!countered, false));
            trace.add("exile_cast_choices", JSON.toJsonTree(choices));
            if (countered) {
                point("final", exile, ZoneType.Exile);
                return trace;
            }

            tapSwamps(1);
            SpellAbility knight = play("knight", form(exile, false), sa -> {});
            assertFalse(normalForce.canTargetSpellAbility(knight));
            trace.addProperty("force_targets_knight", false);
            point("knight-on-stack", knight.getHostCard(), ZoneType.Stack);
            resolve();
            Card permanent = find(active, KNIGHT, ZoneType.Battlefield);
            assertEquals(permanent.getId(), hand.getId());
            assertNotEquals(permanent.getGameTimestamp(), exile.getGameTimestamp());
            point("final", permanent, ZoneType.Battlefield);
            return trace;
        }

        Card find(Player player, String name, ZoneType zone) {
            var cards = player.getCardsIn(zone).stream().filter(card -> name.equals(card.getName())).toList();
            assertEquals(cards.size(), 1, name + " in " + zone);
            return cards.get(0);
        }

        List<SpellAbility> playable(Card card) {
            return card.getAllPossibleAbilities(active, true).stream()
                    .filter(SpellAbility::isSpell)
                    .filter(sa -> ComputerUtilCost.canPayCost(sa, active, false))
                    .toList();
        }

        List<Boolean> castChoices(Card card) {
            List<SpellAbility> abilities = playable(card);
            return List.of(abilities.stream().anyMatch(sa -> !sa.isAdventure()),
                    abilities.stream().anyMatch(SpellAbility::isAdventure));
        }

        SpellAbility form(Card card, boolean adventure) {
            return playable(card).stream().filter(sa -> sa.isAdventure() == adventure).findFirst().orElseThrow();
        }

        List<Card> untappedSwamps() {
            return active.getCardsIn(ZoneType.Battlefield).stream()
                    .filter(c -> c.getName().equals("Swamp") && !c.isTapped()).toList();
        }

        void tapSwamps(int count) {
            for (Card land : untappedSwamps().subList(0, count)) {
                SpellAbility mana = land.getManaAbilities().getFirst();
                mana.setActivatingPlayer(active);
                assertTrue(ComputerUtil.playNoStack(active, mana, game, false));
            }
        }

        SpellAbility play(String label, SpellAbility ability, Consumer<SpellAbility> targets) {
            assertTrue(ComputerUtil.handlePlayingSpellAbility(ability.getActivatingPlayer(), ability, targets),
                    ability.toString());
            settle();
            SpellAbility spell = game.getStack().peekAbility();
            assertEquals(spell.getHostCard().getId(), ability.getHostCard().getId());
            var spent = new JsonArray();
            for (byte color : MagicColor.WUBRGC) {
                spent.add(spell.getPayingMana().stream().filter(mana -> mana.getColor() == color).count());
            }
            payments.add(label, spent);
            return spell;
        }

        void resolve() {
            game.getStack().resolveStack();
            settle();
        }

        void settle() {
            game.getAction().checkStateEffects(false, new HashSet<>());
            game.getStack().addAllTriggeredAbilitiesToStack();
        }

        List<List<String>> cards(ZoneType zone) {
            return List.of(active, responder).stream()
                    .map(player -> player.getCardsIn(zone).stream().map(Card::getName).sorted().toList())
                    .toList();
        }

        void point(String label, Card card, ZoneType zone) {
            var row = new JsonObject();
            var knight = new JsonObject();
            knight.addProperty("name", card.getName());
            knight.addProperty("id", card.getId() + "@" + card.getGameTimestamp());
            knight.addProperty("physical_id", card.getId());
            knight.addProperty("zone", zone.name());
            knight.addProperty("mana_value", card.getCMC());
            knight.addProperty("black", card.getColor().hasAnyColor(MagicColor.BLACK));
            knight.addProperty("creature", card.getType().isCreature());
            knight.addProperty("instant", card.getType().isInstant());
            knight.add("subtypes", JSON.toJsonTree(card.getType().getSubtypes().stream().sorted().toList()));
            row.add("knight", knight);
            var stack = new ArrayList<String>();
            for (var item : game.getStack()) {
                Card host = item.getSpellAbility().getHostCard();
                stack.add(host.getName());
                if (zone == ZoneType.Stack && host.getId() == card.getId()) {
                    knight.addProperty("stack_instance", item.getId());
                }
            }
            Collections.reverse(stack);
            row.add("stack", JSON.toJsonTree(stack));
            row.add("life", JSON.toJsonTree(List.of(active.getLife(), responder.getLife())));
            row.add("library_sizes", JSON.toJsonTree(List.of(active.getCardsIn(ZoneType.Library).size(),
                    responder.getCardsIn(ZoneType.Library).size())));
            row.addProperty("swamps_tapped", active.getCardsIn(ZoneType.Battlefield).stream()
                    .filter(c -> c.getName().equals("Swamp") && c.isTapped()).count());
            row.add("hands", JSON.toJsonTree(cards(ZoneType.Hand)));
            row.add("exile", JSON.toJsonTree(cards(ZoneType.Exile)));
            row.add("graveyards", JSON.toJsonTree(cards(ZoneType.Graveyard)));
            points.add(label, row);
        }
    }
}
