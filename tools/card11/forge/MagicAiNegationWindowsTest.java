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
import java.util.List;
import java.util.function.Consumer;

import static org.testng.Assert.*;

/** Forge's native spell, cost, and stack-resolution paths with authored choices. */
public class MagicAiNegationWindowsTest extends AITest {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().serializeNulls().create();
    private static final String BOLT = "Lightning Bolt";
    private static final String NEGATION = "Force of Negation";
    private static final String PITCH = "Ponder";

    @DataProvider(name = "windows")
    public Object[][] windows() throws Exception {
        var specs = JsonParser.parseString(Files.readString(Path.of(System.getProperty("magicai.card11.input"))));
        var result = new ArrayList<Object[]>();
        for (var row : specs.getAsJsonArray()) {
            var spec = row.getAsJsonObject();
            result.add(new Object[]{spec.get("name").getAsString(), spec.get("payment").getAsString(),
                    spec.get("veil").getAsBoolean()});
        }
        return result.toArray(Object[][]::new);
    }

    @Test(dataProvider = "windows")
    public void run(String name, String mode, boolean veil) throws Exception {
        assertTrue(List.of("mana", "pitch").contains(mode));
        Game game = initAndCreateGame();
        Player active = game.getPlayers().get(0), caster = game.getPlayers().get(1);
        active.setLife(20, null);
        caster.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, active);
        assertSame(game.getPhaseHandler().getPlayerTurn(), active);

        Card bolt = addCardToZone(BOLT, active, ZoneType.Hand);
        Card force = addCardToZone(NEGATION, caster, ZoneType.Hand);
        Card ponder = addCardToZone(PITCH, caster, ZoneType.Hand);
        long handTimestamp = ponder.getGameTimestamp();
        addCardToZone("Mountain", caster, ZoneType.Hand);
        addCardToZone("Brainstorm", active, ZoneType.Hand);
        addCardToZone("Island", active, ZoneType.Library);
        Card veilCard = addCardToZone("Veil of Summer", active, ZoneType.Hand);
        addCardToZone("Mountain", active, ZoneType.Battlefield);
        addCardToZone("Forest", active, ZoneType.Battlefield);
        addCardToZone("Island", caster, ZoneType.Battlefield);
        addCardToZone("Island", caster, ZoneType.Battlefield);
        addCardToZone("Mountain", caster, ZoneType.Battlefield);

        SpellAbility target = cast(active, bolt.getFirstSpellAbility(), sa -> {
            assertTrue(sa.canTarget(caster));
            sa.getTargets().add(caster);
        });
        if (veil) {
            cast(active, veilCard.getFirstSpellAbility(), sa -> {});
            game.getStack().resolveStack();
            assertTrue(names(active, ZoneType.Graveyard).contains("Veil of Summer"));
            assertSame(game.getStack().peekAbility(), target);
        }
        assertEquals(active.getCardsIn(ZoneType.Library).size(), 1);

        var trace = new JsonObject();
        JsonObject before = checkpoint(game, active, caster);
        trace.add("before_cast", before);
        SpellAbility printed = force.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        assertTrue(printed.canPlay());
        assertTrue(ComputerUtilCost.canPayCost(printed, caster, false));
        var alternatives = GameActionUtil.getAlternativeCosts(printed, caster, true);
        assertEquals(alternatives.size(), 1);
        SpellAbility pitch = alternatives.get(0);
        pitch.setActivatingPlayer(caster);
        assertTrue(pitch.canPlay());
        assertTrue(ComputerUtilCost.canPayCost(pitch, caster, false));
        var exile = pitch.getPayCosts().getCostParts().stream()
                .filter(CostExile.class::isInstance).map(CostExile.class::cast).findFirst().orElseThrow();
        assertEquals(exile.getFrom(), List.of(ZoneType.Hand));
        assertEquals(exile.getMaxAmountX(pitch, caster, false).intValue(), 1);
        var candidates = ComputerUtil.chooseExileFrom(caster, exile, force, 1, pitch, false);
        assertEquals(candidates.size(), 1);
        assertSame(candidates.getFirst(), ponder);

        var choices = new JsonObject();
        choices.addProperty("printed_cost", printed.getPayCosts().getCostMana().getMana().toString());
        choices.add("modes", JSON.toJsonTree(List.of("mana", "pitch")));
        choices.add("pitch_candidates", JSON.toJsonTree(candidates.stream().map(Card::getName).toList()));
        var targets = new ArrayList<String>();
        for (var item : game.getStack()) {
            SpellAbility spell = item.getSpellAbility();
            if (printed.canTargetSpellAbility(spell)) targets.add(spell.getHostCard().getName());
        }
        assertEquals(targets, List.of(BOLT));
        choices.add("targets", JSON.toJsonTree(targets));
        assertTrue(pitch.canTargetSpellAbility(target));
        choices.addProperty("protected", !target.isCounterableBy(printed));
        assertEquals(choices.get("protected").getAsBoolean(), veil);
        assertEquals(checkpoint(game, active, caster), before);
        trace.add("choices", choices);

        boolean pitched = mode.equals("pitch");
        SpellAbility answer = cast(caster, pitched ? pitch : printed, sa -> {
            assertTrue(sa.canTargetSpellAbility(target));
            sa.getTargets().add(target);
        });
        assertEquals(game.getStack().size(), 2);
        var payment = new JsonObject();
        payment.addProperty("mode", mode);
        var spent = new JsonArray();
        for (byte color : MagicColor.WUBRGC) {
            spent.add(answer.getPayingMana().stream().filter(mana -> mana.getColor() == color).count());
        }
        payment.add("mana_spent", spent);
        payment.addProperty("life_paid", answer.getAmountLifePaid());
        payment.addProperty("target", answer.getTargets().getTargetSpells().iterator().next().getHostCard().getName());
        var exiled = caster.getCardsIn(ZoneType.Exile);
        assertEquals(exiled.size(), pitched ? 1 : 0);
        if (pitched) {
            Card paid = exiled.getFirst();
            assertEquals(paid.getId(), ponder.getId());
            assertSame(paid.getOwner(), caster);
            assertNotEquals(paid.getGameTimestamp(), handTimestamp);
            payment.addProperty("pitched_card", paid.getName());
        } else {
            assertTrue(caster.getCardsIn(ZoneType.Hand).contains(ponder));
            payment.addProperty("pitched_card", (String) null);
        }
        trace.add("payment", payment);
        trace.add("after_cast", checkpoint(game, active, caster));

        game.getStack().resolveStack();
        trace.add("after_negation", checkpoint(game, active, caster));
        assertTrue(names(caster, ZoneType.Graveyard).contains(NEGATION));
        if (veil) {
            assertSame(game.getStack().peekAbility(), target);
            assertTrue(active.getCardsIn(ZoneType.Exile).isEmpty());
            game.getStack().resolveStack();
        } else {
            assertEquals(names(active, ZoneType.Exile), List.of(BOLT));
        }
        assertTrue(game.getStack().isEmpty());
        assertEquals(caster.getLife(), veil ? 17 : 20);
        trace.add("final", checkpoint(game, active, caster));
        Files.writeString(Path.of(System.getProperty("magicai.card11.output"), name + ".json"), JSON.toJson(trace));
    }

    private static SpellAbility cast(Player player, SpellAbility ability, Consumer<SpellAbility> targets) {
        ability.setActivatingPlayer(player);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability, targets));
        return player.getGame().getStack().peekAbility();
    }

    private static JsonObject checkpoint(Game game, Player active, Player caster) {
        var stack = new ArrayList<String>();
        for (var item : game.getStack()) stack.add(item.getSpellAbility().getHostCard().getName());
        Collections.reverse(stack);
        var life = new JsonArray();
        var mana = new JsonArray();
        var hand = new JsonArray();
        var graveyard = new JsonArray();
        var exile = new JsonArray();
        var battlefield = new JsonArray();
        var libraries = new JsonArray();
        for (var player : List.of(active, caster)) {
            life.add(player.getLife());
            var pool = new JsonArray();
            for (byte color : MagicColor.WUBRGC) pool.add(player.getManaPool().getAmountOfColor(color));
            mana.add(pool);
            hand.add(JSON.toJsonTree(names(player, ZoneType.Hand)));
            graveyard.add(JSON.toJsonTree(names(player, ZoneType.Graveyard)));
            exile.add(JSON.toJsonTree(names(player, ZoneType.Exile)));
            battlefield.add(JSON.toJsonTree(player.getCardsIn(ZoneType.Battlefield).stream()
                    .map(c -> c.getName() + "|" + c.isTapped()).sorted().toList()));
            libraries.add(player.getCardsIn(ZoneType.Library).size());
        }
        var row = new JsonObject();
        row.add("stack", JSON.toJsonTree(stack));
        row.add("life", life);
        row.add("mana", mana);
        row.add("hand", hand);
        row.add("graveyard", graveyard);
        row.add("exile", exile);
        row.add("battlefield", battlefield);
        row.add("library_sizes", libraries);
        return row;
    }

    private static List<String> names(Player player, ZoneType zone) {
        return player.getCardsIn(zone).stream().map(Card::getName).sorted().toList();
    }
}
