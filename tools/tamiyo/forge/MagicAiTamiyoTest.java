package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.ColorSet;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.card.Card;
import forge.game.card.CounterEnumType;
import forge.game.combat.Combat;
import forge.game.combat.CombatUtil;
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
import java.util.Map;

import static org.testng.Assert.*;

public class MagicAiTamiyoTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String FRONT = "Tamiyo, Inquisitive Student";
    private static final String BACK = "Tamiyo, Seasoned Scholar";
    private static final String CLUE = "Clue Token";
    private static final String VANGUARD = "Elite Vanguard";
    private static final String CENTAUR = "Centaur Courser";
    private static final String GREEN = "Veil of Summer";
    private static final String BOLT = "Lightning Bolt";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var path = Path.of(System.getProperty("magicai.tamiyo.input"));
        var names = JSON.fromJson(Files.readString(path), String[].class);
        for (var name : names) {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[] { name, seat });
        }
        return rows.toArray(Object[][]::new);
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game, int expected) {
        for (int i = 0; i < expected; i++) {
            assertFalse(game.getStack().isEmpty());
            game.getStack().resolveStack();
            settle(game);
        }
        assertTrue(game.getStack().isEmpty());
    }

    private static void announce(Game game, Player player, SpellAbility ability, GameEntity target) {
        game.getPhaseHandler().setPriority(player);
        assertNotNull(ability);
        ability.setActivatingPlayer(player);
        assertTrue(ability.canPlay(), ability.toString());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability,
                target == null ? null : selected -> {
                    assertTrue(selected.canTarget(target));
                    selected.getTargets().add(target);
                }), ability.toString());
        settle(game);
        assertEquals(game.getStack().peekAbility().getHostCard().getId(), ability.getHostCard().getId());
    }

    private static int loyalty(Card walker) {
        return walker.getCounters(CounterEnumType.LOYALTY);
    }

    private static void declare(Game game, Player player, int turn, Map<Card, GameEntity> destinations) {
        game.getPhaseHandler().devModeSet(PhaseType.COMBAT_DECLARE_ATTACKERS, player, turn);
        var combat = new Combat(player);
        game.getPhaseHandler().setCombat(combat);
        for (var entry : destinations.entrySet()) {
            var attacker = entry.getKey();
            combat.addAttacker(attacker, entry.getValue());
            attacker.tap(true, null, null);
        }
        game.getTriggerHandler().resetActiveTriggers();
        for (var attacker : combat.getAttackers()) {
            CombatUtil.checkDeclaredAttacker(game, attacker, combat, true);
        }
        settle(game);
    }

    private static void nextMain(Game game, Player player, int turn) {
        game.onCleanupPhase();
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, player, turn);
        player.drawCards(1);
        settle(game);
    }

    private void attackAndDraw(Game game, Player actor, Player other, Card front, JsonObject row) {
        row.addProperty("after_two_front", countCardsWithName(game, FRONT));
        declare(game, actor, 1, Map.of(front, other));
        resolve(game, 1);
        row.addProperty("after_attack_clues", countCardsWithName(game, CLUE));
        var clue = findCardWithName(game, CLUE);
        assertTrue(clue.isArtifact() && clue.isToken());
        game.getPhaseHandler().devModeSet(PhaseType.MAIN2, actor, 1);
        var activation = clue.getSpellAbilities().stream()
                .filter(SpellAbility::isActivatedAbility).findFirst().orElseThrow();
        announce(game, actor, activation, null);
        row.addProperty("after_payment_clues", countCardsWithName(game, CLUE));
        resolve(game, 2);
        row.addProperty("after_draw_hand", actor.getCardsIn(ZoneType.Hand).size());
        row.addProperty("after_draw_front", countCardsWithName(game, FRONT));
        row.addProperty("after_draw_loyalty", loyalty(findCardWithName(game, BACK)));
    }

    private void plusTwo(Game game, Player actor, Player other, Card walker, JsonObject row) {
        var vanguard = addCard(VANGUARD, other);
        var centaur = addCard(CENTAUR, other);
        row.addProperty("after_payment_loyalty", loyalty(walker));
        declare(game, other, 4, Map.of(vanguard, walker, centaur, actor));
        resolve(game, 2);
        row.add("after_triggers_power", JSON.toJsonTree(List.of(vanguard.getNetPower(), centaur.getNetPower())));
        var combat = game.getCombat();
        game.getPhaseHandler().devModeSet(PhaseType.COMBAT_DAMAGE, other, false, 4);
        combat.fireTriggersForUnblockedAttackers(game);
        assertTrue(combat.assignCombatDamage(false));
        combat.dealAssignedDamage();
        settle(game);
        row.addProperty("after_combat_life", actor.getLife());
        row.addProperty("after_combat_loyalty", loyalty(walker));
    }

    private void minusThree(Game game, Player actor, Player other, Card walker, JsonObject row, boolean green) {
        nextMain(game, actor, 5);
        var name = green ? GREEN : BOLT;
        var returned = addCardToZone(name, actor, ZoneType.Graveyard);
        var wrongOwner = addCardToZone("Ponder", other, ZoneType.Graveyard);
        var wrongType = addCardToZone("Grizzly Bears", actor, ZoneType.Graveyard);
        var ability = findSAWithPrefix(walker, "-3:");
        assertNotNull(ability);
        ability.setActivatingPlayer(actor);
        assertFalse(ability.canTarget(wrongOwner));
        assertFalse(ability.canTarget(wrongType));
        announce(game, actor, ability, returned);
        row.addProperty("after_payment_loyalty", loyalty(walker));
        resolve(game, 1);
        if (green) {
            assertEquals(actor.getManaPool().getAmountOfColor(MagicColor.RED), 1);
            var bolt = addCardToZone(BOLT, actor, ZoneType.Hand);
            announce(game, actor, bolt.getFirstSpellAbility(), other);
            resolve(game, 1);
        }
        row.addProperty("after_resolution_returned", actor.getCardsIn(ZoneType.Hand, name).size() == 1);
        row.addProperty("after_resolution_opponent_life", other.getLife());
    }

    private void minusSeven(Game game, Player actor, Player other, Card walker, JsonObject row) {
        for (int turn : List.of(5, 7)) {
            nextMain(game, actor, turn);
            announce(game, actor, findSAWithPrefix(walker, "+2:"), null);
            resolve(game, 1);
        }
        nextMain(game, actor, 9);
        var priorHand = actor.getCardsIn(ZoneType.Hand).size();
        row.addProperty("before_library", actor.getCardsIn(ZoneType.Library).size());
        announce(game, actor, findSAWithPrefix(walker, "-7:"), null);
        resolve(game, 1);
        row.addProperty("drawn", actor.getCardsIn(ZoneType.Hand).size() - priorHand);
        row.addProperty("after_library", actor.getCardsIn(ZoneType.Library).size());
        row.addProperty("emblem", !actor.getCardsIn(ZoneType.Command).isEmpty() && actor.isUnlimitedHandSize());
        assertFalse(other.isUnlimitedHandSize());
        game.getPhaseHandler().endTurnByEffect();
        row.addProperty("hand_after_cleanup", actor.getCardsIn(ZoneType.Hand).size());
        row.addProperty("loyalty", loyalty(walker));
    }

    @Test(dataProvider = "windows")
    public void tamiyo(String window, int seat) throws Exception {
        var game = initAndCreateGame();
        var actor = game.getRegisteredPlayers().get(seat);
        var other = game.getRegisteredPlayers().get(1 - seat);
        actor.setLife(20, null);
        other.setLife(20, null);
        actor.dangerouslySetController(new PlayerControllerAi(game, actor, actor.getLobbyPlayer()) {
            @Override public byte chooseColor(String message, SpellAbility ability, ColorSet options) {
                assertTrue(options.hasRed());
                return MagicColor.RED;
            }
        });
        var front = addCard(FRONT, actor);
        var divination = addCardToZone("Divination", actor, ZoneType.Hand);
        addCards("Island", 5, actor);
        for (int i = 0; i < 17; i++) addCardToZone("Forest", actor, ZoneType.Library);
        for (int i = 0; i < 8; i++) addCardToZone("Plains", other, ZoneType.Library);
        settle(game);
        var result = new JsonObject();
        if (window.equals("attack_and_third_draw")) {
            game.getPhaseHandler().devModeSet(PhaseType.MAIN1, actor, 1);
            announce(game, actor, divination.getFirstSpellAbility(), null);
            resolve(game, 1);
            attackAndDraw(game, actor, other, front, result);
        } else {
            nextMain(game, actor, 3);
            announce(game, actor, divination.getFirstSpellAbility(), null);
            resolve(game, 2);
            var walker = findCardWithName(game, BACK);
            assertNotNull(walker);
            assertEquals(loyalty(walker), 2);
            announce(game, actor, findSAWithPrefix(walker, "+2:"), null);
            resolve(game, 1);
            switch (window) {
                case "plus_two" -> plusTwo(game, actor, other, walker, result);
                case "minus_three_green" -> minusThree(game, actor, other, walker, result, true);
                case "minus_three_other" -> minusThree(game, actor, other, walker, result, false);
                case "minus_seven" -> minusSeven(game, actor, other, walker, result);
                default -> throw new AssertionError(window);
            }
        }
        var name = window + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty("magicai.tamiyo.output"), name), JSON.toJson(result));
    }
}
