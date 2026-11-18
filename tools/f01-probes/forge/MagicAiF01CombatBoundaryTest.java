package forge.ai.simulation;

import forge.ai.AITest;
import forge.deck.Deck;
import forge.game.Game;
import forge.game.GameRules;
import forge.game.GameStage;
import forge.game.GameType;
import forge.game.Match;
import forge.game.card.Card;
import forge.game.combat.Combat;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.player.RegisteredPlayer;
import forge.game.zone.ZoneType;
import forge.gamesimulationtests.util.LobbyPlayerForTests;
import org.testng.annotations.Test;

import java.util.List;

import static org.testng.Assert.assertEquals;
import static org.testng.Assert.assertTrue;

public class MagicAiF01CombatBoundaryTest extends AITest {
    @Test
    public void unblockedDamageRunsWithoutAssignmentCallbacks() {
        // The test controllers reject combat assignment for cards in this probe.
        List<RegisteredPlayer> players = List.of(
                new RegisteredPlayer(new Deck()).setPlayer(new LobbyPlayerForTests("One", null)),
                new RegisteredPlayer(new Deck()).setPlayer(new LobbyPlayerForTests("Two", null)));
        GameRules rules = new GameRules(GameType.Constructed);
        Game game = new Game(players, rules, new Match(rules, players, "F01"));
        game.setAge(GameStage.Play);
        Player one = game.getPlayers().get(0);
        Player two = game.getPlayers().get(1);
        one.setLife(17, null);
        two.setLife(19, null);

        Card runner = new Card(game.nextCardId(), game);
        runner.setName("Ridgeglass Runner");
        runner.addType("Creature");
        runner.setBasePower(3);
        runner.setBaseToughness(1);
        runner.setOwner(one);
        runner.setGameTimestamp(game.getNextTimestamp());
        one.getZone(ZoneType.Battlefield).add(runner);

        game.getPhaseHandler().devModeSet(PhaseType.COMBAT_DECLARE_BLOCKERS, one, true, 3);
        Combat combat = new Combat(one);
        game.getPhaseHandler().setCombat(combat);
        combat.addAttacker(runner, two);
        combat.setBlocked(runner, false);
        assertEquals(two.getLife(), 19);

        // Runs the real phase-begin logic used by the game loop.
        assertTrue(game.getPhaseHandler().devAdvanceToPhase(PhaseType.COMBAT_DAMAGE));
        assertEquals(game.getPhaseHandler().getPhase(), PhaseType.COMBAT_DAMAGE);
        assertEquals(two.getLife(), 16);
        System.out.println("F01 Forge: unblocked 3 damage applied on phase entry with no assignment callbacks");
    }
}
