package forge.ai;

import com.google.gson.Gson;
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
import java.util.List;
import java.util.function.Consumer;

import static org.testng.Assert.*;

public class MagicAiSpellPierceTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String PIERCE = "Spell Pierce";
    private static final String BOLT = "Lightning Bolt";
    private static final String VEIL = "Veil of Summer";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var input = Path.of(System.getProperty("magicai.spell-pierce.input"));
        JsonParser.parseString(Files.readString(input)).getAsJsonArray().forEach(row -> {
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
        var cast = game.getStack().peekAbility();
        assertTrue(cast.isSpell());
        assertEquals(cast.getHostCard().getId(), card.getId());
        assertSame(cast.getActivatingPlayer(), actor);
        return cast;
    }

    private static SpellAbility target(SpellAbility spell) {
        return spell.getTargets().getTargetSpells().iterator().next();
    }

    private static List<String> graveyard(Player player) {
        return player.getCardsIn(ZoneType.Graveyard).stream().map(Card::getName).sorted().toList();
    }

    private static long tappedIslands(Player player) {
        return player.getCardsIn(ZoneType.Battlefield).stream()
                .filter(card -> card.getName().equals("Island") && card.isTapped()).count();
    }

    @Test(dataProvider = "windows")
    public void spellPierce(JsonObject input, int seat) throws Exception {
        var game = initAndCreateGame();
        Player caster = game.getRegisteredPlayers().get(seat);
        Player payer = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, payer);
        caster.setLife(20, null);
        payer.setLife(20, null);
        addCard("Island", caster);
        addCard("Island", payer);
        addCard("Island", payer);
        addCardToZone("Ponder", payer, ZoneType.Hand);
        addCardToZone("Ponder", payer, ZoneType.Library);
        addCardToZone("Ponder", caster, ZoneType.Library);
        String targetName = input.get("target").getAsString();
        var answer = addCardToZone(PIERCE, caster, ZoneType.Hand);
        var targetCard = addCardToZone(targetName, payer, ZoneType.Hand);
        if (BOLT.equals(targetName)) addCard("Mountain", payer);
        Card veil = null;
        if (input.has("veil") && input.get("veil").getAsBoolean()) {
            veil = addCardToZone(VEIL, payer, ZoneType.Hand);
            addCard("Forest", payer);
        }
        boolean protectedWindow = veil != null;
        boolean pay = input.get("pay").getAsBoolean();
        var tax = new JsonObject();
        payer.dangerouslySetController(new PlayerControllerAi(game, payer, payer.getLobbyPlayer()) {
            @Override public boolean payCostToPreventEffect(Cost cost, SpellAbility spell, boolean alreadyPaid,
                                                           FCollectionView<Player> allPayers) {
                assertTrue(tax.isEmpty());
                assertEquals(spell.getHostCard().getName(), PIERCE);
                assertSame(spell.getActivatingPlayer(), caster);
                assertFalse(alreadyPaid);
                assertEquals(allPayers.size(), 1);
                assertTrue(allPayers.contains(payer));
                var taxed = target(spell);
                assertSame(taxed.getActivatingPlayer(), payer);
                assertEquals(taxed.getHostCard().getName(), targetName);
                boolean protectedTarget = !taxed.isCounterableBy(spell);
                assertEquals(protectedTarget, protectedWindow);
                int amount = cost.getCostMana().getMana().getGenericCost();
                assertEquals(amount, 2);
                assertEquals(tappedIslands(payer), 0L);
                assertEquals(payer.getManaPool().totalMana(), 0);
                assertTrue(ComputerUtilCost.canPayCost(cost, spell, payer, true));
                if (pay) {
                    assertTrue(new CostPayment(cost, spell)
                            .payComputerCosts(new AiCostDecision(payer, spell, true)));
                }
                tax.addProperty("payer", "target controller");
                tax.addProperty("target", taxed.getHostCard().getName());
                tax.addProperty("generic", amount);
                tax.addProperty("protected", protectedTarget);
                tax.addProperty("paid", pay);
                return pay;
            }
        });
        settle(game);

        var target = cast(payer, targetCard, ability -> {
            if (BOLT.equals(targetName)) {
                assertTrue(ability.canTarget(caster));
                ability.getTargets().add(caster);
            }
        });
        var pierce = cast(caster, answer, ability -> {
            assertTrue(ability.canTargetSpellAbility(target));
            ability.getTargets().add(target);
        });
        var announced = new JsonObject();
        announced.addProperty("target", target(pierce).getHostCard().getName());
        announced.addProperty("mana_value", pierce.getHostCard().getCMC());
        announced.addProperty("mana_paid", pierce.getPayingMana().size());
        if (veil != null) {
            cast(payer, veil, ability -> {});
            resolve(game);
            assertSame(game.getStack().peekAbility(), pierce);
        }
        resolve(game);
        assertFalse(tax.isEmpty());
        boolean survives = game.getStack().getInstanceMatchingSpellAbilityID(target) != null;
        assertEquals(survives, pay || protectedWindow);
        assertEquals(tappedIslands(payer), pay ? 2L : 0L);
        assertEquals(payer.getManaPool().totalMana(), 0);
        var afterTax = new JsonObject();
        afterTax.addProperty("target_survived", survives);
        afterTax.addProperty("tax_sources_tapped", tappedIslands(payer));
        if (survives) resolve(game);
        assertTrue(game.getStack().isEmpty());
        var end = new JsonObject();
        end.add("life", JSON.toJsonTree(List.of(caster.getLife(), payer.getLife())));
        end.add("graveyard", JSON.toJsonTree(List.of(graveyard(caster), graveyard(payer))));
        end.addProperty("stack_size", game.getStack().size());
        var trace = new JsonObject();
        trace.add("cast", announced);
        trace.add("tax", tax);
        trace.add("after_tax", afterTax);
        trace.add("final", end);
        Files.writeString(Path.of(System.getProperty("magicai.spell-pierce.output"),
                input.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(trace));
    }
}
