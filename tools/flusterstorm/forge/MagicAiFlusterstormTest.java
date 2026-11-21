package forge.ai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.cost.Cost;
import forge.game.cost.CostPayment;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import forge.util.collect.FCollectionView;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.function.Consumer;

import static org.testng.Assert.*;

public class MagicAiFlusterstormTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String STORM = "Flusterstorm";
    private static final String BOLT = "Lightning Bolt";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty("magicai.flusterstorm.input"))))
                .getAsJsonArray().forEach(row -> {
                    for (int seat : new int[]{0, 1}) rows.add(new Object[]{row.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility cast(Player actor, Card card, Consumer<SpellAbility> announce) {
        var game = actor.getGame();
        game.getPhaseHandler().setPriority(actor);
        var ability = card.getFirstSpellAbility();
        ability.setActivatingPlayer(actor);
        assertTrue(ability.canPlay(), card.getName());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, announce), card.getName());
        settle(game);
        for (var entry : game.getStack()) {
            var item = entry.getSpellAbility();
            if (item.isSpell() && item.getHostCard().getId() == card.getId()) return item;
        }
        throw new AssertionError("Cast spell absent from stack: " + card.getName());
    }

    private static SpellAbility target(SpellAbility spell) {
        return spell.getTargets().getTargetSpells().iterator().next();
    }

    private static void target(SpellAbility source, SpellAbility target) {
        assertTrue(source.canTargetSpellAbility(target), target.getDescription());
        source.getTargets().add(target);
    }

    private static List<String> graveyard(Player player) {
        return player.getCardsIn(ZoneType.Graveyard).stream().map(Card::getName).sorted().toList();
    }

    private static long tappedLands(Player player) {
        return player.getCardsIn(ZoneType.Battlefield).stream().filter(Card::isTapped).count();
    }

    private static final class Trace {
        final Player caster;
        final JsonObject input;
        final JsonArray taxes = new JsonArray();
        SpellAbility bolt;
        SpellAbility daze;
        int copyChoices;

        Trace(Player caster, JsonObject input) {
            this.caster = caster;
            this.input = input;
        }
    }

    private static final class Scripted extends PlayerControllerAi {
        private final Player actor;
        private final Trace trace;

        Scripted(Player actor, Trace trace) {
            super(actor.getGame(), actor, actor.getLobbyPlayer());
            this.actor = actor;
            this.trace = trace;
        }

        @Override void chooseNewTargetsForCopy(SpellAbility copy) {
            assertTrue(copy.isCopied());
            assertSame(copy.getActivatingPlayer(), trace.caster);
            assertEquals(copy.getHostCard().getName(), STORM);
            assertEquals(target(copy).getId(), trace.bolt.getId());
            var answer = trace.input.getAsJsonArray("copy_targets").get(trace.copyChoices++);
            if (!answer.isJsonNull()) {
                assertEquals(answer.getAsString(), "Daze");
                copy.getTargets().clear();
                target(copy, trace.daze);
            }
        }

        @Override public boolean payCostToPreventEffect(Cost cost, SpellAbility spell, boolean alreadyPaid,
                                                       FCollectionView<Player> allPayers) {
            assertEquals(spell.getHostCard().getName(), STORM);
            assertSame(spell.getActivatingPlayer(), trace.caster);
            assertFalse(alreadyPaid);
            assertEquals(allPayers.size(), 1);
            assertTrue(allPayers.contains(actor));
            var taxed = target(spell);
            assertSame(taxed.getActivatingPlayer(), actor);
            int generic = cost.getCostMana().getMana().getGenericCost();
            assertEquals(generic, 1);
            assertTrue(ComputerUtilCost.canPayCost(cost, spell, actor, true));
            boolean pay = trace.input.getAsJsonArray("taxes").get(trace.taxes.size()).getAsBoolean();
            if (pay) {
                long before = tappedLands(actor);
                assertTrue(new CostPayment(cost, spell).payComputerCosts(new AiCostDecision(actor, spell, true)));
                assertEquals(tappedLands(actor) - before, 1L);
            }
            var row = new JsonObject();
            row.addProperty("payer", actor == trace.caster ? "caster" : "opponent");
            row.addProperty("target", taxed.getHostCard().getName());
            row.addProperty("generic", generic);
            row.addProperty("copy", spell.isCopied());
            row.addProperty("paid", pay);
            trace.taxes.add(row);
            return pay;
        }
    }

    @Test(dataProvider = "windows")
    public void flusterstorm(JsonObject input, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, opponent);
        var trace = new Trace(caster, input);
        for (var player : List.of(caster, opponent)) {
            player.setLife(20, null);
            player.dangerouslySetController(new Scripted(player, trace));
            addCardToZone("Ponder", player, ZoneType.Library);
            for (int i = 0; i < 4; i++) addCard("Island", player);
        }
        addCard("Mountain", opponent);
        var bolt = addCardToZone(BOLT, opponent, ZoneType.Hand);
        var storm = addCardToZone(STORM, caster, ZoneType.Hand);
        var daze = input.has("daze") ? addCardToZone("Daze", caster, ZoneType.Hand) : null;
        String responseName = input.has("response") ? input.get("response").getAsString() : null;
        var response = responseName == null ? null : addCardToZone(responseName, opponent, ZoneType.Hand);
        settle(game);
        trace.bolt = cast(opponent, bolt, played -> {
            assertTrue(played.canTarget(caster));
            played.getTargets().add(caster);
        });
        if (daze != null) trace.daze = cast(caster, daze, played -> target(played, trace.bolt));
        var original = cast(caster, storm, played -> target(played, trace.bolt));
        var trigger = game.getStack().peekAbility();
        assertTrue(trigger.isTrigger());
        assertFalse(trigger.usesTargeting());
        assertSame(trigger.getActivatingPlayer(), caster);
        assertEquals(trigger.getHostCard().getId(), storm.getId());
        int triggerCount = 0;
        for (var entry : game.getStack()) if (entry.getSpellAbility().isTrigger()) triggerCount++;
        var announced = new JsonObject();
        announced.addProperty("target", target(original).getHostCard().getName());
        announced.addProperty("mana_value", original.getHostCard().getCMC());
        announced.addProperty("mana_paid", original.getPayingMana().size());
        announced.addProperty("trigger_count", triggerCount);

        if (response != null) {
            var answer = responseName.equals("Stifle") ? trigger : original;
            cast(opponent, response, played -> target(played, answer));
            resolve(game);
            assertNull(game.getStack().getInstanceMatchingSpellAbilityID(answer));
        }
        boolean originalOnStack = game.getStack().getInstanceMatchingSpellAbilityID(original) != null;
        if (game.getStack().peekAbility().isTrigger()) resolve(game);
        var copies = new ArrayList<String>();
        for (var entry : game.getStack()) {
            var item = entry.getSpellAbility();
            if (!item.isCopied()) continue;
            assertSame(item.getActivatingPlayer(), caster);
            assertEquals(item.getHostCard().getName(), STORM);
            assertNotEquals(item.getId(), original.getId());
            copies.add(target(item).getHostCard().getName());
        }
        Collections.reverse(copies);
        assertEquals(copies.size(), trace.copyChoices);
        while (!game.getStack().isEmpty()) resolve(game);
        assertEquals(caster.getCardsIn(ZoneType.Graveyard).stream().filter(c -> c.getId() == storm.getId()).count(), 1L);

        var settled = new JsonObject();
        settled.add("life", JSON.toJsonTree(List.of(caster.getLife(), opponent.getLife())));
        settled.add("graveyard", JSON.toJsonTree(List.of(graveyard(caster), graveyard(opponent))));
        settled.addProperty("stack_size", game.getStack().size());
        var result = new JsonObject();
        result.add("cast", announced);
        result.addProperty("original_on_stack", originalOnStack);
        result.add("copies", JSON.toJsonTree(copies));
        result.add("taxes", trace.taxes);
        result.add("final", settled);
        Files.writeString(Path.of(System.getProperty("magicai.flusterstorm.output"),
                input.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), result.toString());
    }
}
