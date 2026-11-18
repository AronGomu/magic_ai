package forge.ai.simulation;

import forge.ai.AITest;
import forge.deck.Deck;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.GameRules;
import forge.game.GameStage;
import forge.game.GameType;
import forge.game.Match;
import forge.game.card.Card;
import forge.game.card.CardCollectionView;
import forge.game.combat.Combat;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.player.RegisteredPlayer;
import forge.game.zone.ZoneType;
import forge.gamesimulationtests.util.LobbyPlayerForTests;
import forge.gamesimulationtests.util.PlayerControllerForTests;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.util.List;
import java.util.Map;

import static org.testng.Assert.assertEquals;
import static org.testng.Assert.assertTrue;

public class MagicAiF01AllocationBoundaryTest extends AITest {
    private static final class Seat extends LobbyPlayerForTests {
        private final int leftDamage;
        private final int rightDamage;
        private int choices;

        private Seat(String name, int leftDamage, int rightDamage) {
            super(name, null);
            this.leftDamage = leftDamage;
            this.rightDamage = rightDamage;
        }

        @Override
        public Player createIngamePlayer(Game game, int id) {
            Player player = new Player(getName(), game, id);
            player.setFirstController(new PlayerControllerForTests(game, player, this) {
                @Override
                public Map<Card, Integer> assignCombatDamage(Card source, CardCollectionView recipients,
                        CardCollectionView remaining, int damage, GameEntity defender, boolean freeOrder) {
                    if (source.getName().startsWith("Quietglass Guard")) {
                        assertEquals(recipients.size(), 1);
                        return Map.of(recipients.get(0), damage);
                    }
                    assertEquals(source.getName(), "Quietglass Striker");
                    assertEquals(damage, 3);
                    assertTrue(freeOrder);
                    assertEquals(recipients.size(), 2);
                    choices++;
                    Card left = recipients.get(0);
                    Card right = recipients.get(1);
                    if (left.getName().equals("Quietglass Guard Right")) {
                        left = recipients.get(1);
                        right = recipients.get(0);
                    }
                    assertEquals(left.getName(), "Quietglass Guard Left");
                    assertEquals(right.getName(), "Quietglass Guard Right");
                    return Map.of(left, leftDamage, right, rightDamage);
                }
            });
            return player;
        }
    }

    @DataProvider
    public Object[][] proposals() {
        return new Object[][] {{2, 1}, {1, 2}, {1, 1}};
    }

    @Test(dataProvider = "proposals")
    public void phaseEntryConsumesControllerAllocation(int leftDamage, int rightDamage) {
        Seat attacker = new Seat("One", leftDamage, rightDamage);
        Seat defender = new Seat("Two", 0, 0);
        List<RegisteredPlayer> players = List.of(
                new RegisteredPlayer(new Deck()).setPlayer(attacker),
                new RegisteredPlayer(new Deck()).setPlayer(defender));
        GameRules rules = new GameRules(GameType.Constructed);
        rules.setOrderCombatants(false);
        Game game = new Game(players, rules, new Match(rules, players, "F01 allocation probe"));
        game.setAge(GameStage.Play);
        Player one = game.getPlayers().get(0);
        Player two = game.getPlayers().get(1);
        Card striker = creature(game, one, "Quietglass Striker", 3);
        Card left = creature(game, two, "Quietglass Guard Left", 1);
        Card right = creature(game, two, "Quietglass Guard Right", 1);

        game.getPhaseHandler().devModeSet(PhaseType.COMBAT_DECLARE_BLOCKERS, one, true, 3);
        Combat combat = new Combat(one);
        game.getPhaseHandler().setCombat(combat);
        combat.addAttacker(striker, two);
        combat.addBlocker(striker, left);
        combat.addBlocker(striker, right);
        combat.setBlocked(striker, true);
        combat.orderBlockersForDamageAssignment();
        combat.orderAttackersForDamageAssignment();

        assertTrue(game.getPhaseHandler().devAdvanceToPhase(PhaseType.COMBAT_DAMAGE));
        assertEquals(game.getPhaseHandler().getPhase(), PhaseType.COMBAT_DAMAGE);
        assertEquals(attacker.choices, 1);
        assertEquals(defender.choices, 0);
        assertEquals(striker.getDamage(), 2);
        // The third case documents a missing rejection at the engine boundary.
        assertEquals(left.getDamage(), leftDamage);
        assertEquals(right.getDamage(), rightDamage);
        System.out.printf("F01 Forge: power=3 proposal=[%d,%d] applied=[%d,%d]%n",
                leftDamage, rightDamage, left.getDamage(), right.getDamage());
    }

    private static Card creature(Game game, Player owner, String name, int power) {
        Card card = new Card(game.nextCardId(), game);
        card.setName(name);
        card.addType("Creature");
        card.setBasePower(power);
        card.setBaseToughness(5);
        card.setOwner(owner);
        card.setGameTimestamp(game.getNextTimestamp());
        owner.getZone(ZoneType.Battlefield).add(card);
        return card;
    }
}
