package forge.ai.simulation;

import com.google.common.eventbus.Subscribe;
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
import forge.game.event.GameEventCardDamaged;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.player.RegisteredPlayer;
import forge.game.zone.ZoneType;
import forge.gamesimulationtests.util.LobbyPlayerForTests;
import forge.gamesimulationtests.util.PlayerControllerForTests;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.util.HashMap;
import java.util.List;
import java.util.Map;

import static org.testng.Assert.assertEquals;
import static org.testng.Assert.assertSame;
import static org.testng.Assert.assertTrue;

public class MagicAiF01ValidatedAllocationTest extends AITest {
    private static final class DamageEvents {
        private int count;

        @Subscribe
        public void onDamage(GameEventCardDamaged event) {
            count++;
        }
    }

    private record Checkpoint(PhaseType phase, Player priority, List<Integer> life, List<Integer> marks,
                              List<Integer> assigned, int waitingTriggers, int stackSize,
                              boolean simultaneousStackEntries, int damageEvents) {
        private static Checkpoint capture(Game game, DamageEvents events, List<Card> cards) {
            return new Checkpoint(game.getPhaseHandler().getPhase(), game.getPhaseHandler().getPriorityPlayer(),
                    game.getPlayers().stream().map(Player::getLife).toList(),
                    cards.stream().map(Card::getDamage).toList(),
                    cards.stream().map(Card::getTotalAssignedDamage).toList(),
                    game.getTriggerHandler().getWaitingTriggerCount(), game.getStack().size(),
                    game.getStack().hasSimultaneousStackEntries(), events.count);
        }
    }

    private enum Proposal {
        LEGAL, UNDERFILL, FOREIGN_RECIPIENT, NEGATIVE, DEFENDER
    }

    private static final class Seat extends LobbyPlayerForTests {
        private final boolean attacking;
        private final Proposal proposal;
        private final int leftDamage;
        private final int rightDamage;
        private final DamageEvents events = new DamageEvents();
        private List<Card> cards;
        private Checkpoint beforeProposal;
        private int choices;
        private int rejections;
        private int forced;

        private Seat(String name, boolean attacking, Proposal proposal, int leftDamage, int rightDamage) {
            super(name, null);
            this.attacking = attacking;
            this.proposal = proposal;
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
                    if (!attacking) {
                        assertEquals(recipients.size(), 1);
                        assertEquals(damage, 1);
                        forced++;
                        return Map.of(recipients.getFirst(), damage);
                    }

                    Card left = cards.get(1);
                    Card right = cards.get(2);
                    assertSame(source, cards.get(0));
                    assertEquals(recipients.size(), 2);
                    assertTrue(recipients.contains(left) && recipients.contains(right));
                    assertEquals(damage, 3);
                    assertTrue(freeOrder);
                    assertEquals(remaining.size(), 1);
                    assertSame(remaining.getFirst(), source);
                    assertSame(defender, game.getPlayers().get(1));

                    Checkpoint current = Checkpoint.capture(game, events, cards);
                    if (choices++ == 0) {
                        beforeProposal = current;
                        assertEquals(current.marks(), List.of(0, 0, 0));
                        assertEquals(current.assigned(), List.of(0, 0, 0));
                        assertEquals(current.damageEvents(), 0);
                        switch (proposal) {
                            case UNDERFILL: return Map.of(left, 1, right, 1);
                            case FOREIGN_RECIPIENT: return Map.of(left, 1, source, 2);
                            case NEGATIVE: return Map.of(left, -1, right, 4);
                            case DEFENDER:
                                Map<Card, Integer> split = new HashMap<>();
                                split.put(left, 1);
                                split.put(null, 2);
                                return split;
                            default: break;
                        }
                    } else {
                        assertEquals(rejections, 1);
                        assertEquals(current, beforeProposal, "native state changed before the legal retry");
                    }
                    return Map.of(left, leftDamage, right, rightDamage);
                }

                @Override
                public void onInvalidCombatDamageAssignment(Card source) {
                    assertSame(source, cards.get(0));
                    assertEquals(choices, 1);
                    assertEquals(++rejections, 1);
                    assertEquals(Checkpoint.capture(game, events, cards), beforeProposal,
                            "invalid proposal changed native state");
                }
            });
            return player;
        }
    }

    @DataProvider
    public Object[][] proposals() {
        return new Object[][] {
                {Proposal.LEGAL, 2, 1},
                {Proposal.LEGAL, 1, 2},
                {Proposal.UNDERFILL, 2, 1},
                {Proposal.FOREIGN_RECIPIENT, 2, 1},
                {Proposal.NEGATIVE, 2, 1},
                {Proposal.DEFENDER, 2, 1}
        };
    }

    @Test(dataProvider = "proposals")
    public void validatesBeforeQueueingAndDealsOnlyAcceptedDamage(Proposal proposal, int leftDamage, int rightDamage) {
        Seat attacker = new Seat("One", true, proposal, leftDamage, rightDamage);
        Seat defender = new Seat("Two", false, Proposal.LEGAL, 0, 0);
        List<RegisteredPlayer> players = List.of(
                new RegisteredPlayer(new Deck()).setPlayer(attacker),
                new RegisteredPlayer(new Deck()).setPlayer(defender));
        GameRules rules = new GameRules(GameType.Constructed);
        rules.setOrderCombatants(false);
        Game game = new Game(players, rules, new Match(rules, players, "F01 validated allocation probe"));
        game.setAge(GameStage.Play);
        game.subscribeToEvents(attacker.events);
        Player one = game.getPlayers().get(0);
        Player two = game.getPlayers().get(1);
        Card striker = creature(game, one, "Quietglass Striker", 3);
        Card left = creature(game, two, "Quietglass Guard Left", 1);
        Card right = creature(game, two, "Quietglass Guard Right", 1);
        attacker.cards = List.of(striker, left, right);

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
        Checkpoint after = Checkpoint.capture(game, attacker.events, attacker.cards);
        assertEquals(after.phase(), PhaseType.COMBAT_DAMAGE);
        int expectedRejections = proposal == Proposal.LEGAL ? 0 : 1;
        assertEquals(attacker.choices, 1 + expectedRejections);
        assertEquals(attacker.rejections, expectedRejections);
        assertEquals(defender.forced, 2);
        assertEquals(after.marks(), List.of(2, leftDamage, rightDamage));
        assertEquals(after.life(), attacker.beforeProposal.life());
        assertEquals(after.damageEvents(), 4);
        System.out.printf("F01 Forge: %s choices=%d rejections=%d final marks=%s damage events=%d%n",
                proposal, attacker.choices, attacker.rejections, after.marks(), after.damageEvents());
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
