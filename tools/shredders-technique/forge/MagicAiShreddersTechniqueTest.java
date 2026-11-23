package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.AiCostDecision;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.combat.Combat;
import forge.game.combat.CombatUtil;
import forge.game.cost.CostPayment;
import forge.game.cost.CostReturn;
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
import java.util.HashSet;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiShreddersTechniqueTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.shredders.";
    private static final String CARD = "Shredder's Technique";
    private static final String ATTACKER = "Ornithopter";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(entry -> {
                    for (int seat : new int[]{0, 1}) rows.add(new Object[]{entry.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    private static boolean enabled(JsonObject row, String key) {
        return row.has(key) && row.get(key).getAsBoolean();
    }

    private static List<String> names(Iterable<Card> cards) {
        var names = new ArrayList<String>();
        cards.forEach(card -> names.add(card.getName()));
        names.sort(String::compareTo);
        return names;
    }

    private static JsonObject board(Game game, Player a, Player b) {
        var state = new JsonObject();
        var players = List.of(a, b);
        state.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).toList()));
        state.add("hands", JSON.toJsonTree(players.stream().map(p -> names(p.getCardsIn(ZoneType.Hand))).toList()));
        state.add("graveyards", JSON.toJsonTree(players.stream().map(p -> names(p.getCardsIn(ZoneType.Graveyard))).toList()));
        state.add("exile", JSON.toJsonTree(players.stream().map(p -> names(game.getCardsIn(ZoneType.Exile).stream()
                .filter(c -> c.getOwner().equals(p)).toList())).toList()));
        state.addProperty("swamps_tapped", a.getCardsIn(ZoneType.Battlefield).stream()
                .filter(c -> c.getName().equals("Swamp") && c.isTapped()).count());
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void play(Player player, SpellAbility ability, Object target) {
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability, chosen -> {
            if (target instanceof Card card) {
                assertTrue(chosen.canTarget(card));
                chosen.getTargets().add(card);
            } else {
                SpellAbility spell = (SpellAbility) target;
                assertTrue(chosen.canTargetSpellAbility(spell));
                chosen.getTargets().add(spell);
            }
        }));
    }

    // The stock AI avoids returning its own target. Script the legal human
    // decision through the native cost and stack APIs for this one window.
    private static void returnOwnTarget(Game game, Player a, SpellAbility ability, Card attacker) {
        assertTrue(ability.canPlay());
        assertTrue(ability.canTarget(attacker));
        var source = ability.getHostCard();
        ability.setHostCard(game.getAction().moveToStack(source, ability));
        ability.resetPaidHash();
        ability.setPaidLife(0);
        ability.resetTargets();
        ability.getTargets().add(attacker);
        game.getStack().freezeStack(ability);
        var payment = new CostPayment(ability.getPayCosts(), ability);
        assertTrue(payment.payComputerCosts(new AiCostDecision(a, ability, false) {
            @Override public PaymentDecision visit(CostReturn cost) {
                assertTrue(cost.canPay(ability, a, false));
                return PaymentDecision.card(attacker);
            }
        }));
        game.getStack().addAndUnfreeze(ability);
    }

    @Test(dataProvider = "windows")
    public void technique(JsonObject input, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        a.setLife(20, null);
        b.setLife(20, null);
        var phase = game.getPhaseHandler();
        phase.devModeSet(PhaseType.MAIN1, a, 1);
        phase.setPriority(a);
        var hand = addCardToZone(CARD, a, ZoneType.Hand);
        var attacker = addCard(ATTACKER, a);
        var target = enabled(input, "own_target") ? attacker : addCard(input.get("target").getAsString(), b);
        long targetStamp = target.getGameTimestamp();
        long attackerStamp = attacker.getGameTimestamp();
        addCardToZone("Brainstorm", b, ZoneType.Hand);
        var printed = hand.getFirstSpellAbility();
        var sneak = hand.getSpellAbilities().stream().filter(SpellAbility::isSneak).findFirst().orElseThrow();
        printed.setActivatingPlayer(a);
        sneak.setActivatingPlayer(a);
        boolean sneaking = enabled(input, "sneak");
        int paid = sneaking ? (enabled(input, "tax") ? 2 : 1) : 3;
        for (int i = 0; i < paid; i++) addCard("Swamp", a);
        SpellAbility prior = null;
        if (enabled(input, "tax")) {
            addCard("Damping Sphere", b);
            prior = addCardToZone("Lotus Petal", a, ZoneType.Hand).getFirstSpellAbility();
            prior.setActivatingPlayer(a);
        }
        if (enabled(input, "rest_in_peace")) addCard("Rest in Peace", b);
        Card response = null;
        if (input.has("response")) {
            String name = input.get("response").getAsString();
            response = addCardToZone(name, b, ZoneType.Hand);
            for (int i = 0; i < 2; i++) addCard(name.equals("Counterspell") ? "Island" : "Plains", b);
        }
        settle(game);
        if (prior != null) {
            assertTrue(prior.canPlay());
            assertTrue(ComputerUtil.handlePlayingSpellAbility(a, prior, null));
            game.getStack().resolveStack();
            settle(game);
        }
        assertFalse(sneak.canPlay(), "Sneak outside declare blockers");
        if (sneaking) {
            phase.devModeSet(PhaseType.COMBAT_DECLARE_ATTACKERS, a, 1);
            var combat = new Combat(a);
            phase.setCombat(combat);
            attacker.setSickness(false);
            assertTrue(CombatUtil.canAttack(attacker, b));
            combat.addAttacker(attacker, b);
            attacker.tap(true, null, null);
            CombatUtil.checkDeclaredAttacker(game, attacker, combat, true);
            assertFalse(sneak.canPlay(), "Sneak before blockers");
            phase.devModeSet(PhaseType.COMBAT_DECLARE_BLOCKERS, a, false, 1);
            combat.orderBlockersForDamageAssignment();
            combat.orderAttackersForDamageAssignment();
            combat.fireTriggersForUnblockedAttackers(game);
            settle(game);
            phase.setPriority(a);
            assertFalse(printed.canPlay(), "Printed sorcery during combat");
        }

        SpellAbility choice = sneaking ? sneak : printed;
        var trace = new JsonObject();
        var before = new JsonObject();
        before.add("targets", JSON.toJsonTree(game.getCardsIn(ZoneType.Battlefield).stream()
                .filter(choice::canTarget).map(Card::getName).sorted().toList()));
        before.addProperty("sneak", sneaking);
        before.add("board", board(game, a, b));
        trace.add("before", before);
        if (enabled(input, "own_target")) returnOwnTarget(game, a, choice, attacker);
        else play(a, choice, target);
        var announced = game.getStack().peekAbility();
        assertSame(announced.getActivatingPlayer(), a);
        assertNotSame(announced.getHostCard(), hand);
        assertTrue(announced.getHostCard().isInZone(ZoneType.Stack));
        long stackStamp = announced.getHostCard().getGameTimestamp();
        assertTrue(announced.getHostCard().isSorcery() && announced.getHostCard().getColor().hasBlack());
        assertEquals(announced.getTargets().getTargetCards().getFirst().getGameTimestamp(), targetStamp);
        assertEquals(announced.getPayingMana().size(), paid);
        if (sneaking) {
            var fresh = game.getCardState(attacker);
            assertTrue(fresh.isInZone(ZoneType.Hand));
            assertNotEquals(fresh.getGameTimestamp(), attackerStamp);
        }
        var cast = new JsonObject();
        cast.addProperty("target", announced.getTargets().getTargetCards().getFirst().getName());
        cast.addProperty("mana_value", announced.getHostCard().getCMC());
        cast.addProperty("sneak", announced.isSneak());
        cast.add("board", board(game, a, b));
        trace.add("cast", cast);
        if (response != null) {
            phase.setPriority(b);
            var answer = response.getFirstSpellAbility();
            answer.setActivatingPlayer(b);
            play(b, answer, response.getName().equals("Counterspell") ? announced : target);
            assertEquals(game.getStack().size(), 2);
            game.getStack().resolveStack();
            settle(game);
        }
        if (!game.getStack().isEmpty()) {
            game.getStack().resolveStack();
            settle(game);
        }

        var finalTarget = game.getCardState(target);
        assertTrue(finalTarget.isInZone(ZoneType.valueOf(input.get("end_zone").getAsString())));
        assertEquals(finalTarget.getGameTimestamp() == targetStamp, finalTarget.isInZone(ZoneType.Battlefield));
        assertNotEquals(game.getCardState(announced.getHostCard()).getGameTimestamp(), stackStamp);
        trace.add("after", board(game, a, b));
        String name = input.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty(IO + "output"), name), trace.toString());
    }
}
