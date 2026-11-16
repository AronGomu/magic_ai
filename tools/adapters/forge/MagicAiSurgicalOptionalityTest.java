package forge.ai.simulation;

import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import java.util.Map;
import java.util.List;
import forge.game.player.DelayedReveal;
import forge.game.player.PlayerActionConfirmMode;
import org.testng.annotations.Test;
import static org.testng.Assert.*;

/** Diagnostic for the printed "any number" choice, including zero target copies.
 * Uses the pinned native definition unchanged. A failure is reference evidence,
 * not permission to force-exile the target in the Rust implementation.
 */
public class MagicAiSurgicalOptionalityTest extends AITest {
    @Test public void choosingZeroMayLeaveTheTargetInItsGraveyard() {
        runSelection(0, false);
    }
    @Test public void choosingZeroLeavesAllMatchingCopies() {
        runSelection(0, true);
    }
    @Test public void choosingHiddenCopiesCanLeaveBothGraveyardCopies() {
        runSelection(1, true);
    }
    @Test public void choosingAllExilesEveryMatchingCopy() {
        runSelection(2, true);
    }
    private void runSelection(int selection, boolean expanded) {
        int[] hiddenChoices = {0};
        Game game = initAndCreateGame();
        Player one = game.getPlayers().get(0), two = game.getPlayers().get(1);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, one);
        one.dangerouslySetController(new PlayerControllerAi(game, one, one.getLobbyPlayer()) {
            @Override public Card chooseSingleCardForZoneChange(ZoneType destination,
                    List<ZoneType> origin, SpellAbility ability, CardCollection cards,
                    DelayedReveal reveal, String title, boolean optional, Player decider) {
                assertEquals(ability.getHostCard().getName(), "Surgical Extraction");
                assertTrue(optional, "Surgical permits choosing no cards");
                assertEquals(decider, one, "The caster makes the search choices");
                hiddenChoices[0]++;
                return selection == 0 || cards.isEmpty() ? null : cards.getFirst();
            }
            @Override public boolean confirmAction(SpellAbility ability, PlayerActionConfirmMode mode,
                    String message, List<String> options, Card card, Map<String, Object> params) {
                if (mode == PlayerActionConfirmMode.ChangeZoneGeneral) return true;
                return super.confirmAction(ability, mode, message, options, card, params);
            }
        });
        Card swamp = addCardToZone("Swamp", one, ZoneType.Battlefield);
        Card surgical = addCardToZone("Surgical Extraction", one, ZoneType.Hand);
        Card target = addCardToZone("Lightning Bolt", two, ZoneType.Graveyard);
        if (expanded) {
            addCardToZone("Lightning Bolt", two, ZoneType.Graveyard);
            addCardToZone("Lightning Bolt", two, ZoneType.Hand);
            addCardToZone("Lightning Bolt", two, ZoneType.Library);
            addCardToZone("Forest", two, ZoneType.Hand);
            addCardToZone("Forest", two, ZoneType.Library);
        }
        SpellAbility mana = swamp.getManaAbilities().get(0);
        mana.setActivatingPlayer(one);
        assertTrue(ComputerUtil.playNoStack(one, mana, game, false));
        SpellAbility spell = surgical.getFirstSpellAbility();
        spell.setActivatingPlayer(one);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(one, spell, playing -> {
            playing.resetTargets();
            playing.setTargetCard(target);
            assertTrue(game.getStack().hasLegalTargeting(playing));
        }));
        GameSimulator.resolveStack(game, two);
        if (expanded) assertTrue(hiddenChoices[0] >= 2, "Both private-zone choice callbacks ran");
        assertEquals(two.getCardsIn(ZoneType.Exile).size(), selection == 2 ? 4 : selection == 1 ? 2 : 0,
                "Only selected copies may be exiled, including graveyard copies");
        assertEquals(two.getCardsIn(ZoneType.Graveyard).size(), selection == 2 ? 0 : expanded ? 2 : 1);
        if (expanded) {
            assertEquals(two.getCardsIn(ZoneType.Hand).size(), selection == 0 ? 2 : 1);
            assertEquals(two.getCardsIn(ZoneType.Library).size(), selection == 0 ? 2 : 1);
        }
        assertEquals(one.getLife(), 20);
    }
}
