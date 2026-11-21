package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.ability.AbilityKey;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;

import static org.testng.Assert.*;

public class MagicAiGrafdiggersCageTest extends AITest {
    private static final String CAGE = "Grafdigger's Cage";
    private static final Gson JSON = new Gson();

    @DataProvider
    public Object[][] seats() {
        return new Object[][] {{0}, {1}};
    }

    private static SpellAbility candidate(Card card, Player actor) {
        return card.getAllPossibleAbilities(actor, true).stream()
                .filter(SpellAbility::isSpell).findFirst().orElseThrow();
    }

    private static boolean announce(Game game, Player actor, Player target, Card card) {
        SpellAbility spell = candidate(card, actor);
        assertTrue(spell.canTarget(target));
        spell.resetTargets();
        spell.getTargets().add(target);
        // Forge's candidate list is an early check. The transaction checks
        // origin-based prohibitions on the tentative stack card before payment.
        return ComputerUtil.playStack(spell, actor, game);
    }

    private static void castAndResolve(Game game, Player actor, Card card, Card target) {
        game.getPhaseHandler().setPriority(actor);
        SpellAbility ability = card.getFirstSpellAbility();
        ability.setActivatingPlayer(actor);
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, playing -> {
            if (target != null) {
                assertTrue(playing.canTarget(target));
                playing.resetTargets();
                playing.getTargets().add(target);
            }
        }));
        SpellAbility stacked = game.getStack().peekAbility();
        assertEquals(stacked.getHostCard().getId(), card.getId());
        if (card.getName().equals(CAGE)) assertEquals(stacked.getPayingMana().size(), 1);
        game.getStack().resolveStack();
        game.getAction().checkStateEffects(false);
    }

    @Test(dataProvider = "seats")
    public void castAndEntry(int seat) throws Exception {
        var game = initAndCreateGame();
        var actor = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        actor.setLife(20, null);
        opponent.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, actor);

        addCards("Swamp", 2, actor);
        addCards("Mountain", 2, actor);
        var lion = addCard("Silvercoat Lion", actor);
        addCard("Future Sight", actor);
        var bolt = addCardToZone("Lightning Bolt", actor, ZoneType.Library);
        var arbor = addCardToZone("Dryad Arbor", actor, ZoneType.Library);
        var forest = addCardToZone("Forest", actor, ZoneType.Library);
        var therapy = addCardToZone("Cabal Therapy", actor, ZoneType.Graveyard);
        var wurm = addCardToZone("Craw Wurm", opponent, ZoneType.Graveyard);
        var crypt = addCardToZone("Tormod's Crypt", actor, ZoneType.Graveyard);
        var cage = addCardToZone(CAGE, actor, ZoneType.Hand);
        var reanimate = addCardToZone("Reanimate", actor, ZoneType.Hand);
        game.getAction().checkStateEffects(false);
        assertEquals(actor.getCardsIn(ZoneType.Library).getFirst().getId(), bolt.getId());

        var result = new JsonObject();
        var before = new JsonObject();
        before.addProperty("graveyard_cast", candidate(therapy, actor).isFlashback());
        before.addProperty("library_cast", candidate(bolt, actor).canPlay());
        result.add("before_cage", before);
        assertTrue(before.get("graveyard_cast").getAsBoolean());
        assertTrue(before.get("library_cast").getAsBoolean());

        castAndResolve(game, actor, cage, null);
        assertTrue(game.getCardState(cage).isInPlay());
        var after = new JsonObject();
        long tapped = actor.getCardsIn(ZoneType.Battlefield).stream().filter(Card::isTapped).count();
        after.addProperty("graveyard_cast", announce(game, actor, opponent, therapy));
        after.addProperty("library_cast", announce(game, actor, opponent, bolt));
        result.add("with_cage", after);
        assertFalse(after.get("graveyard_cast").getAsBoolean());
        assertFalse(after.get("library_cast").getAsBoolean());
        assertTrue(game.getCardState(lion).isInPlay());
        assertTrue(game.getCardState(therapy).isInZone(ZoneType.Graveyard));
        assertEquals(actor.getCardsIn(ZoneType.Library).getFirst().getId(), bolt.getId());
        assertEquals(actor.getCardsIn(ZoneType.Battlefield).stream().filter(Card::isTapped).count(), tapped);
        assertTrue(game.getStack().isEmpty());

        castAndResolve(game, actor, reanimate, wurm);
        var currentWurm = game.getCardState(wurm);
        assertTrue(currentWurm.isInZone(ZoneType.Graveyard));
        assertEquals(currentWurm.getGameTimestamp(), wurm.getGameTimestamp());
        assertEquals(actor.getLife(), 14); // Reanimate's next instruction still uses the creature card's mana value.
        result.addProperty("graveyard_creature", currentWurm.getZone().getZoneType().name());
        result.addProperty("reanimator_life", actor.getLife());

        // Issue the entry events through the native zone-change handler. The Rust
        // comparison likewise isolates the transition independently of a search.
        game.getAction().moveToPlay(arbor, actor, null, AbilityKey.newMap());
        game.getAction().moveToPlay(forest, actor, null, AbilityKey.newMap());
        game.getAction().moveToPlay(crypt, actor, null, AbilityKey.newMap());
        var currentArbor = game.getCardState(arbor);
        assertTrue(currentArbor.isInZone(ZoneType.Library));
        assertEquals(currentArbor.getGameTimestamp(), arbor.getGameTimestamp());
        assertTrue(game.getCardState(forest).isInPlay());
        assertTrue(game.getCardState(crypt).isInPlay());
        result.addProperty("library_creature", currentArbor.getZone().getZoneType().name());
        result.addProperty("library_noncreature", game.getCardState(forest).getZone().getZoneType().name());
        result.addProperty("graveyard_noncreature", game.getCardState(crypt).getZone().getZoneType().name());
        Files.writeString(Path.of(System.getProperty("magicai.cage.output"),
                seat == 0 ? "origins-One.json" : "origins-Two.json"), JSON.toJson(result));
    }
}
