package forge.ai.simulation;

import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.LobbyPlayerAi;
import forge.deck.Deck;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.GameRules;
import forge.game.GameStage;
import forge.game.GameType;
import forge.game.Match;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.player.PlayerActionConfirmMode;
import forge.game.player.PlayerController;
import forge.game.player.RegisteredPlayer;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.Test;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import static org.testng.Assert.*;

public class MagicAiAgentNamedSearchTest extends AITest {
    private PlayerController traceController(Player subject, LobbyPlayerAi receiver) {
        return new PlayerControllerAi(subject.getGame(), subject, receiver) {
            @Override public Card chooseSingleCardForZoneChange(ZoneType destination,
                    List<ZoneType> origin, SpellAbility ability, CardCollection cards,
                    DelayedReveal reveal, String title, boolean optional, Player decider) {
                System.out.println("AGENT_PROBE choice " + origin + " " + receiver.getName()
                        + " decider=" + decider.getName() + " count=" + cards.size());
                if (origin.contains(ZoneType.Hand) || cards.isEmpty()) {
                    return null;
                }
                return cards.getFirst();
            }

            @Override public boolean confirmAction(SpellAbility ability, PlayerActionConfirmMode mode,
                    String message, List<String> options, Card card, Map<String, Object> params) {
                if (mode == PlayerActionConfirmMode.ChangeZoneGeneral) return true;
                return super.confirmAction(ability, mode, message, options, card, params);
            }
        };
    }

    @Test public void ownLibraryAlongsideHandAndGraveyard() {
        LobbyPlayerAi searcherLobby = new LobbyPlayerAi("searcher", null);
        LobbyPlayerAi agentLobby = new LobbyPlayerAi("agent", null) {
            @Override public PlayerController createMindSlaveController(Player master, Player slave) {
                assertSame(master.getLobbyPlayer(), this);
                return traceController(slave, this);
            }
        };
        var players = List.of(new RegisteredPlayer(new Deck()).setPlayer(searcherLobby),
                new RegisteredPlayer(new Deck()).setPlayer(agentLobby));
        var rules = new GameRules(GameType.Constructed);
        Game game = new Game(players, rules, new Match(rules, players, "Agent named search"));
        game.setAge(GameStage.Play);
        Player searcher = game.getPlayers().get(0), agent = game.getPlayers().get(1);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, searcher);
        game.getPhaseHandler().onStackResolved();
        searcher.dangerouslySetController(traceController(searcher, searcherLobby));
        agent.dangerouslySetController(traceController(agent, agentLobby));
        addCardToZone("Opposition Agent", agent, ZoneType.Battlefield);
        Card swamp = addCardToZone("Swamp", searcher, ZoneType.Battlefield);
        Card surgical = addCardToZone("Surgical Extraction", searcher, ZoneType.Hand);
        Card target = addCardToZone("Lightning Bolt", searcher, ZoneType.Graveyard);
        addCardToZone("Lightning Bolt", searcher, ZoneType.Hand);
        Card libraryBolt = addCardToZone("Lightning Bolt", searcher, ZoneType.Library);
        addCardToZone("Forest", searcher, ZoneType.Library);
        addCardToZone("Island", searcher, ZoneType.Library);
        game.getAction().checkStateEffects(false, new HashSet<>());
        SpellAbility mana = swamp.getManaAbilities().get(0);
        mana.setActivatingPlayer(searcher);
        assertTrue(ComputerUtil.playNoStack(searcher, mana, game, false));
        SpellAbility spell = surgical.getFirstSpellAbility();
        spell.setActivatingPlayer(searcher);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(searcher, spell, playing -> {
            playing.resetTargets();
            playing.setTargetCard(target);
            assertTrue(game.getStack().hasLegalTargeting(playing));
        }));
        GameSimulator.resolveStack(game, agent);
        game.getAction().checkStateEffects(false, new HashSet<>());
        for (Card card : searcher.getCardsIn(ZoneType.Exile)) {
            String origin = card.getId() == libraryBolt.getId() ? "library" : "graveyard";
            System.out.println("AGENT_PROBE exile " + origin + " " + card.getName()
                    + " agentMayPlay=" + !card.mayPlay(agent).isEmpty()
                    + " searcherMayPlay=" + !card.mayPlay(searcher).isEmpty());
        }
        assertEquals(searcher.getCardsIn(ZoneType.Exile).stream()
                .filter(card -> card.getName().equals("Lightning Bolt")).count(), 2L);
        assertEquals(searcher.getCardsIn(ZoneType.Hand).stream()
                .filter(card -> card.getName().equals("Lightning Bolt")).count(), 1L);
        assertEquals(searcher.getCardsIn(ZoneType.Library).size(), 2);
    }
}
