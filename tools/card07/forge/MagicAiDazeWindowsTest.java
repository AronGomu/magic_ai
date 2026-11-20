package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.AiCostDecision;
import forge.ai.ComputerUtil;
import forge.ai.ComputerUtilCost;
import forge.ai.PlayerControllerAi;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.GameActionUtil;
import forge.game.card.Card;
import forge.game.cost.Cost;
import forge.game.cost.CostPayment;
import forge.game.cost.CostReturn;
import forge.game.keyword.Keyword;
import forge.game.keyword.KeywordInterface;
import forge.game.mana.Mana;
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

/** Authored decisions at the native cast, cost, and stack-resolution seams. */
public class MagicAiDazeWindowsTest extends AITest {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().create();
    private static final String BOLT = "Lightning Bolt";
    private static final String DAZE = "Daze";
    private static final String VEIL = "Veil of Summer";
    private static final String COUNTER = "Counterspell";
    private static final String CONSIGN = "Consign to Memory";
    private static final String ORB = "Torpor Orb";

    @DataProvider(name = "windows")
    public Object[][] windows() throws Exception {
        var specs = JsonParser.parseString(Files.readString(Path.of(System.getProperty("magicai.card07.input"))));
        var result = new ArrayList<Object[]>();
        for (var row : specs.getAsJsonArray()) {
            var spec = row.getAsJsonObject();
            result.add(new Object[]{spec.get("name").getAsString(), spec});
        }
        return result.toArray(Object[][]::new);
    }

    @Test(dataProvider = "windows")
    public void run(String name, JsonObject spec) throws Exception {
        String dual = spec.get("land").getAsString();
        String response = spec.get("response").isJsonNull() ? "" : spec.get("response").getAsString();
        Boolean pay = spec.get("pay").isJsonNull() ? null : spec.get("pay").getAsBoolean();
        Game game = initAndCreateGame();
        Player payer = game.getPlayers().get(0), caster = game.getPlayers().get(1);
        payer.setLife(20, null);
        caster.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, payer);
        var trace = new JsonObject();
        if (response.equals("consign")) {
            runConsign(game, payer, caster, dual, trace);
        } else {
            runWindow(game, payer, caster, dual, response, pay, name.equals("printed-mana"), trace);
        }
        Files.writeString(Path.of(System.getProperty("magicai.card07.output"), name + ".json"), JSON.toJson(trace));
    }

    private void runWindow(Game game, Player payer, Player caster, String dual, String response, Boolean pay,
                           boolean printed, JsonObject trace) {
        Card bolt = addCardToZone(BOLT, payer, ZoneType.Hand);
        Card redSource = addCard("Mountain", payer);
        Card island = addCard("Island", payer);
        Card daze = addCardToZone(DAZE, caster, ZoneType.Hand);
        addCard("Mountain", caster);
        Card land = addCard(dual, caster);
        Card responseCard = null;
        var responseSources = new ArrayList<Card>();
        if (response.equals("veil")) {
            responseCard = addCardToZone(VEIL, payer, ZoneType.Hand);
            responseSources.add(addCard("Forest", payer));
            addCardToZone("Ponder", payer, ZoneType.Library);
        } else if (!response.isEmpty()) {
            responseCard = addCardToZone(COUNTER, payer, ZoneType.Hand);
            responseSources.add(addCard("Volcanic Island", payer));
            responseSources.add(addCard("Volcanic Island", payer));
        }
        payer.dangerouslySetController(new PlayerControllerAi(game, payer, payer.getLobbyPlayer()) {
            @Override
            public boolean payCostToPreventEffect(Cost cost, SpellAbility sa, boolean alreadyPaid,
                                                  FCollectionView<Player> allPayers) {
                assertNotNull(pay, "Daze must have a live target to ask for payment");
                assertFalse(trace.has("tax"));
                assertSame(sa.getActivatingPlayer(), caster);
                assertEquals(sa.getHostCard().getName(), DAZE);
                assertFalse(alreadyPaid);
                assertEquals(allPayers.size(), 1);
                assertTrue(allPayers.contains(payer));
                var taxed = sa.getTargets().getTargetSpells().iterator().next();
                assertSame(taxed.getActivatingPlayer(), payer);
                assertEquals(taxed.getHostCard().getName(), BOLT);
                int generic = cost.getCostMana().getMana().getGenericCost();
                assertEquals(generic, 1);
                assertTrue(ComputerUtilCost.canPayCost(cost, sa, payer, true));
                assertFalse(island.isTapped());
                assertEquals(payer.getManaPool().totalMana(), 0);
                boolean protectedTarget = !taxed.isCounterableBy(sa);
                assertEquals(protectedTarget, response.equals("veil"));

                boolean paid = pay && new CostPayment(cost, sa).payComputerCosts(new AiCostDecision(payer, sa, true));
                assertEquals(paid, pay.booleanValue());
                var tax = new JsonObject();
                tax.addProperty("actor", "payer");
                tax.addProperty("target", taxed.getHostCard().getName());
                tax.addProperty("generic", generic);
                tax.addProperty("protected", protectedTarget);
                tax.addProperty("paid", paid);
                trace.add("tax", tax);
                return paid;
            }
        });

        tap(payer, redSource, "R");
        SpellAbility boltOnStack = cast(payer, bolt.getFirstSpellAbility(), sa -> {
            assertTrue(sa.canTarget(caster));
            sa.getTargets().add(caster);
        });
        if (!printed) tap(caster, land, "U");
        var before = checkpoint(game, payer, caster);
        trace.add("before_cast", before);
        long battlefieldTimestamp = land.getGameTimestamp();

        var alternatives = GameActionUtil.getAlternativeCosts(daze.getFirstSpellAbility(), caster, true);
        assertEquals(alternatives.size(), 1);
        SpellAbility answer = alternatives.get(0);
        answer.setActivatingPlayer(caster);
        var returnCost = answer.getPayCosts().getCostParts().stream()
                .filter(CostReturn.class::isInstance).map(CostReturn.class::cast).findFirst().orElseThrow();
        assertTrue(returnCost.canPay(answer, caster, false));
        assertEquals(returnCost.getMaxAmountX(answer, caster, false).intValue(), 1);
        var eligible = ComputerUtil.chooseReturnType(caster, returnCost.getType(), daze, null, 1, answer);
        assertEquals(eligible.size(), 1);
        assertSame(eligible.getFirst(), land);
        trace.add("eligible_return", JSON.toJsonTree(eligible.stream().map(Card::getName).toList()));
        assertEquals(checkpoint(game, payer, caster), before);

        SpellAbility dazeOnStack;
        if (printed) {
            dazeOnStack = cast(caster, daze.getFirstSpellAbility(), sa -> {
                target(sa, boltOnStack);
                trace.addProperty("locked_cost", sa.getPayCosts().getCostMana().getMana().toString());
            });
            var paid = dazeOnStack.getPayingMana();
            var spent = new JsonArray();
            for (byte color : MagicColor.WUBRG) {
                spent.add(paid.stream().filter(mana -> mana.getColor() == color).count());
            }
            spent.add(paid.stream().filter(Mana::isColorless).count());
            trace.add("spent", spent);
            trace.addProperty("daze_target", chosenTarget(dazeOnStack));
        } else {
            dazeOnStack = cast(caster, answer, sa -> target(sa, boltOnStack));
            Card returned = caster.getCardsIn(ZoneType.Hand).getFirst();
            assertEquals(returned.getName(), dual);
            assertSame(returned.getOwner(), caster);
            assertNotEquals(returned.getGameTimestamp(), battlefieldTimestamp);
            trace.addProperty("new_hand_identity", true);
        }
        trace.add("after_cast", checkpoint(game, payer, caster));

        if (responseCard != null) {
            if (response.equals("veil")) {
                tap(payer, responseSources.get(0), "G");
                cast(payer, responseCard.getFirstSpellAbility(), sa -> {});
            } else {
                for (Card source : responseSources) tap(payer, source, "U");
                SpellAbility chosen = response.equals("counter-target") ? boltOnStack : dazeOnStack;
                cast(payer, responseCard.getFirstSpellAbility(), sa -> target(sa, chosen));
            }
            trace.add("response", checkpoint(game, payer, caster));
            game.getStack().resolveStack();
            trace.add("after_response", checkpoint(game, payer, caster));
        }

        if (!response.equals("counter-daze")) {
            assertEquals(game.getStack().peekAbility().getHostCard().getName(), DAZE);
            game.getStack().resolveStack();
        }
        trace.add("after_daze", checkpoint(game, payer, caster));
        assertEquals(trace.has("tax"), pay != null);
        if (!game.getStack().isEmpty()) {
            assertEquals(game.getStack().peekAbility().getHostCard().getName(), BOLT);
            game.getStack().resolveStack();
        }
        trace.add("final", checkpoint(game, payer, caster));
    }

    private void runConsign(Game game, Player payer, Player caster, String dual, JsonObject trace) {
        Card orb = addCardToZone(ORB, payer, ZoneType.Hand);
        Card consign = addCardToZone(CONSIGN, payer, ZoneType.Hand);
        for (int i = 0; i < 3; i++) addCard("Island", payer);
        Card daze = addCardToZone(DAZE, caster, ZoneType.Hand);
        addCard(dual, caster);
        trace.addProperty("tax_offered", false);
        payer.dangerouslySetController(new PlayerControllerAi(game, payer, payer.getLobbyPlayer()) {
            @Override
            public int chooseNumberForKeywordCost(SpellAbility sa, Cost cost, KeywordInterface keyword,
                                                  String prompt, int maximum) {
                assertEquals(keyword.getKeyword(), Keyword.REPLICATE);
                assertEquals(sa.getHostCard().getName(), CONSIGN);
                return 0;
            }

            @Override
            public boolean payCostToPreventEffect(Cost cost, SpellAbility sa, boolean alreadyPaid,
                                                  FCollectionView<Player> allPayers) {
                assertEquals(sa.getHostCard().getName(), DAZE);
                trace.addProperty("tax_offered", true);
                return false;
            }
        });

        SpellAbility orbOnStack = cast(payer, orb.getFirstSpellAbility(), sa -> {});
        var alternatives = GameActionUtil.getAlternativeCosts(daze.getFirstSpellAbility(), caster, true);
        assertEquals(alternatives.size(), 1);
        SpellAbility dazeOnStack = cast(caster, alternatives.get(0), sa -> target(sa, orbOnStack));
        trace.addProperty("daze_target", chosenTarget(dazeOnStack));
        trace.add("before_consign", checkpoint(game, payer, caster));
        var colors = new JsonObject();
        for (var instance : game.getStack()) {
            Card card = instance.getSpellAbility().getHostCard();
            var symbols = new StringBuilder();
            for (var color : card.getColor()) symbols.append(color.getShortName());
            colors.addProperty(card.getName(), symbols.toString());
        }
        trace.add("stack_colors", colors);

        SpellAbility consignOnStack = cast(payer, consign.getFirstSpellAbility(), sa -> {
            var candidates = new ArrayList<String>();
            for (var instance : game.getStack()) {
                var option = instance.getSpellAbility();
                if (sa.canTargetSpellAbility(option)) candidates.add(option.getHostCard().getName());
            }
            Collections.sort(candidates);
            trace.add("consign_targets", JSON.toJsonTree(candidates));
            trace.addProperty("daze_legal", sa.canTargetSpellAbility(dazeOnStack));
            target(sa, orbOnStack);
        });
        trace.addProperty("consign_target", chosenTarget(consignOnStack));
        trace.add("after_consign_cast", checkpoint(game, payer, caster));
        game.getStack().resolveStack();
        trace.add("after_consign", checkpoint(game, payer, caster));
        for (int i = 0; i < 2 && !game.getStack().isEmpty(); i++) game.getStack().resolveStack();
        trace.add("final", checkpoint(game, payer, caster));
    }

    private static String chosenTarget(SpellAbility ability) {
        return ability.getTargets().getTargetSpells().iterator().next().getHostCard().getName();
    }

    private static SpellAbility cast(Player player, SpellAbility ability, Consumer<SpellAbility> targets) {
        ability.setActivatingPlayer(player);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability, targets));
        return player.getGame().getStack().peekAbility();
    }

    private static void target(SpellAbility source, SpellAbility target) {
        assertTrue(source.canTargetSpellAbility(target));
        source.getTargets().add(target);
    }

    private static void tap(Player player, Card source, String color) {
        var ability = source.getManaAbilities().stream().filter(sa -> sa.canProduce(color)).findFirst().orElseThrow();
        ability.setActivatingPlayer(player);
        assertTrue(ComputerUtil.playNoStack(player, ability, player.getGame(), false));
        assertTrue(source.isTapped());
    }

    private static JsonObject checkpoint(Game game, Player payer, Player caster) {
        var stack = new ArrayList<String>();
        for (var instance : game.getStack()) stack.add(instance.getSpellAbility().getHostCard().getName());
        Collections.reverse(stack);
        var life = new JsonArray();
        var mana = new JsonArray();
        var hand = new JsonArray();
        var graveyard = new JsonArray();
        var battlefield = new JsonArray();
        for (var player : List.of(payer, caster)) {
            life.add(player.getLife());
            mana.add(player.getManaPool().getAmountOfColor(MagicColor.BLUE));
            hand.add(JSON.toJsonTree(names(player, ZoneType.Hand)));
            graveyard.add(JSON.toJsonTree(names(player, ZoneType.Graveyard)));
            battlefield.add(JSON.toJsonTree(player.getCardsIn(ZoneType.Battlefield).stream()
                    .map(c -> c.getName() + "|" + c.isTapped()).sorted().toList()));
        }
        var row = new JsonObject();
        row.add("stack", JSON.toJsonTree(stack));
        row.add("life", life);
        row.add("blue_mana", mana);
        row.add("hand", hand);
        row.add("graveyard", graveyard);
        row.add("battlefield", battlefield);
        return row;
    }

    private static List<String> names(Player player, ZoneType zone) {
        return player.getCardsIn(zone).stream().map(Card::getName).sorted().toList();
    }
}
