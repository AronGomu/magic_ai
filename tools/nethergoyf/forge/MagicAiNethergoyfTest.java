package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.AiCostDecision;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.GameActionUtil;
import forge.game.ability.AbilityUtils;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardCopyService;
import forge.game.card.CardLists;
import forge.game.cost.CostExile;
import forge.game.cost.CostPayment;
import forge.game.cost.PaymentDecision;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

import static org.testng.Assert.*;

/** Exercise native Escape with an explicit cost choice in a headless game. */
public final class MagicAiNethergoyfTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String GOYF = "Nethergoyf";
    private static final String IO = "magicai.nethergoyf.";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(row -> {
                    for (int seat = 0; seat < 2; seat++) rows.add(new Object[]{row.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static JsonObject state(Game game, Player a, Player b, Card goyf) {
        var row = new JsonObject();
        for (var zone : List.of(ZoneType.Graveyard, ZoneType.Exile)) {
            var cards = List.of(a, b).stream().map(player -> game.getCardsIn(zone).stream()
                    .filter(card -> card.getOwner() == player).map(Card::getName).sorted().toList()).toList();
            row.add(zone == ZoneType.Graveyard ? "graveyard" : "exile", JSON.toJsonTree(cards));
        }
        row.addProperty("zone", goyf.getZone().getZoneType().name());
        row.add("stats", JSON.toJsonTree(List.of(goyf.getNetPower(), goyf.getNetToughness())));
        row.addProperty("mana_value", goyf.getCMC());
        row.addProperty("stack", game.getStack().size());
        row.addProperty("swamps_tapped", a.getCardsIn(ZoneType.Battlefield).stream()
                .filter(c -> c.getName().equals("Swamp") && c.isTapped()).count());
        return row;
    }

    private static void escape(Game game, Player a, SpellAbility ability, JsonObject row) {
        Card from = ability.getHostCard();
        ability.setHostCard(game.getAction().moveToStack(from, ability));
        game.getStack().freezeStack(ability);
        var payment = new CostPayment(ability.getPayCosts(), ability);
        assertTrue(payment.payComputerCosts(new AiCostDecision(a, ability, false) {
            @Override
            public PaymentDecision visit(CostExile cost) {
                assertEquals(cost.getType(), "Card.Other+withTypesGE4");
                assertTrue(cost.canPay(ability, a, false));
                var valid = CardLists.getValidCards(a.getCardsIn(ZoneType.Graveyard),
                        "Card.Other", a, ability.getHostCard(), ability);
                var chosen = new CardCollection();
                row.getAsJsonArray("exile").forEach(name -> chosen.add(valid.stream()
                        .filter(card -> card.getName().equals(name.getAsString()) && !chosen.contains(card))
                        .findFirst().orElseThrow()));
                assertTrue(AbilityUtils.countCardTypesFromList(chosen, false) >= 4);
                assertEquals(chosen.size(), row.getAsJsonArray("exile").size());
                return PaymentDecision.card(chosen);
            }
        }));
        game.getStack().addAndUnfreeze(ability);
    }

    @Test(dataProvider = "windows")
    public void nethergoyf(JsonObject row, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a);
        var origin = ZoneType.valueOf(row.get("origin").getAsString());
        var goyf = addCardToZone(GOYF, a, origin);
        addCards("Swamp", row.get("swamps").getAsInt(), a);
        addCardToZone("Brainstorm", a, ZoneType.Exile);
        addCardToZone("Grizzly Bears", b, ZoneType.Graveyard);
        addCardToZone("Lightning Bolt", b, ZoneType.Graveyard);
        row.getAsJsonArray("graveyard").forEach(card -> addCardToZone(card.getAsString(), a, ZoneType.Graveyard));
        if (row.has("opponent_permanent")) addCard(row.get("opponent_permanent").getAsString(), b);
        Card counter = null;
        if (row.has("counter")) {
            addCards("Island", 2, b);
            counter = addCardToZone("Counterspell", b, ZoneType.Hand);
        }
        settle(game);
        game.getPhaseHandler().setPriority(a);
        var printed = goyf.getFirstSpellAbility();
        printed.setActivatingPlayer(a);
        var announced = origin == ZoneType.Hand ? printed :
                GameActionUtil.getAlternativeCosts(printed, a, true).stream()
                        .filter(SpellAbility::isEscape).findFirst().orElseThrow();
        // The native origin gate reads CastFrom, which the real move to the
        // stack sets. Test it on a copy before committing any costs.
        Card projected = CardCopyService.getLKICopy(goyf);
        projected.setCastFrom(goyf.getZone());
        boolean playable = announced.canPlay() && announced.checkRestrictions(projected, a);
        assertEquals(playable, row.has("exile"));
        if (origin == ZoneType.Graveyard) assertFalse(printed.canPlay());
        var trace = new JsonObject();
        trace.addProperty("playable", playable);
        trace.add("before", state(game, a, b, goyf));

        if (playable) {
            if (announced.isEscape()) {
                escape(game, a, announced, row);
            } else {
                assertTrue(ComputerUtil.handlePlayingSpellAbility(a, announced, playing -> {}));
            }
            settle(game);
            var stacked = game.getStack().peekAbility();
            assertEquals(stacked.isEscape(), origin == ZoneType.Graveyard);
            assertFalse(stacked.usesTargeting());
            assertEquals(stacked.getPayingMana().size(), row.get("swamps").getAsInt());
            assertTrue(stacked.getHostCard().isInZone(ZoneType.Stack));
            trace.add("cast", state(game, a, b, stacked.getHostCard()));

            if (counter != null) {
                var response = counter.getFirstSpellAbility();
                response.setActivatingPlayer(b);
                game.getPhaseHandler().setPriority(b);
                assertTrue(ComputerUtil.handlePlayingSpellAbility(b, response, playing ->
                        playing.getTargets().add(stacked)));
            }
            game.getStack().resolveStack();
            settle(game);
            var finished = game.getCardState(goyf);
            assertTrue(game.getStack().isEmpty());
            assertTrue(finished.isInZone(counter == null ? ZoneType.Battlefield : ZoneType.Graveyard));
            trace.add("after", state(game, a, b, finished));
        }
        var name = row.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty(IO + "output"), name), JSON.toJson(trace));
    }
}
