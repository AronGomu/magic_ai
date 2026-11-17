package forge.ai.simulation;

import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.ability.AbilityFactory;
import forge.game.ability.AbilityUtils;
import forge.game.card.Card;
import forge.game.player.Player;
import forge.game.phase.PhaseType;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.Test;
import static org.testng.Assert.*;

/** Authored native component probe. Preparation only: no execution/translation credit. */
public class MagicAiM02CounteringTest extends AITest {
    private void grant(Card host, Player player) {
        // Authored source, native Counter replacement; same rule component as
        // the pinned Veil script, without casting Veil or executing its other clauses.
        host.setSVar("M02AntiMagic", "Event$ Counter | ValidSA$ Spell.YouCtrl | Layer$ CantHappen");
        SpellAbility effect = AbilityFactory.getAbility("DB$ Effect | ReplacementEffects$ M02AntiMagic", host);
        effect.setActivatingPlayer(player);
        AbilityUtils.resolve(effect);
    }
    private void scenario(boolean protect, boolean beforeCast) {
        Game game = initAndCreateGame();
        Player one = game.getPlayers().get(0), two = game.getPlayers().get(1);
        one.setLife(20, null); two.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, one);
        Card source = addCardToZone("Giant Growth", one, ZoneType.Hand);
        Card bolt = addCardToZone("Lightning Bolt", one, ZoneType.Hand);
        Card counter = addCardToZone("Counterspell", two, ZoneType.Hand);
        Card mountain = addCardToZone("Mountain", one, ZoneType.Battlefield);
        mountain.setSickness(false);
        SpellAbility mana = mountain.getManaAbilities().get(0); mana.setActivatingPlayer(one);
        assertTrue(ComputerUtil.playNoStack(one, mana, game, false));
        for (int i = 0; i < 2; i++) {
            Card island = addCardToZone("Island", two, ZoneType.Battlefield);
            island.setSickness(false);
            mana = island.getManaAbilities().get(0); mana.setActivatingPlayer(two);
            assertTrue(ComputerUtil.playNoStack(two, mana, game, false));
        }
        if (protect && beforeCast) grant(source, one);
        SpellAbility damage = bolt.getFirstSpellAbility(); damage.setActivatingPlayer(one);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(one, damage, game, playing -> {
            playing.clearTargets(); playing.getTargets().add(two);
            assertTrue(game.getStack().hasLegalTargeting(playing));
        }));
        SpellAbility actual = game.getStack().peekAbility();
        if (protect && !beforeCast) grant(source, one);
        SpellAbility response = counter.getFirstSpellAbility(); response.setActivatingPlayer(two);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(two, response, game, playing -> {
            playing.clearTargets(); assertTrue(playing.canTargetSpellAbility(actual));
            playing.getTargets().add(actual);
            assertTrue(game.getStack().hasLegalTargeting(playing));
        }));
        game.getStack().resolveStack();
        if (protect) game.getStack().resolveStack();
        assertTrue(game.getStack().isEmpty());
        assertEquals(one.getLife(), 20); assertEquals(two.getLife(), protect ? 17 : 20);
        assertEquals(one.getCardsIn(ZoneType.Graveyard).size(), 1);
        assertEquals(two.getCardsIn(ZoneType.Graveyard).size(), 1);
    }
    @Test public void existingSpell() { scenario(true, false); }
    @Test public void futureSpell() { scenario(true, true); }
    @Test public void ordinaryCounter() { scenario(false, false); }
}
