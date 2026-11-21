package forge.ai.simulation;

import com.google.gson.Gson;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.MagicColor;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.stream.StreamSupport;

import static org.testng.Assert.*;

public class MagicAiSnowCoveredMountainTest extends AITest {
    private static final String SNOW = "Snow-Covered Mountain";
    private static final String FETCH = "Bloodstained Mire";

    @DataProvider
    public Object[][] seats() {
        return new Object[][] {{0, "One"}, {1, "Two"}};
    }

    @Test(dataProvider = "seats")
    public void play(int seat, String role) throws Exception {
        var game = initAndCreateGame();
        var actor = game.getPlayers().get(seat);
        var opponent = game.getPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, actor);
        var handLand = addCardToZone(SNOW, actor, ZoneType.Hand);
        var second = addCardToZone("Mountain", actor, ZoneType.Hand);
        var opposingLand = addCardToZone(SNOW, opponent, ZoneType.Hand);

        assertTrue(actor.canPlayLand(handLand, false, null));
        var land = actor.playLand(handLand, null);
        assertNotNull(land);
        assertTrue(game.getStack().isEmpty());
        var afterPlay = Map.of("land", snow(land), "stack_size", game.getStack().size());
        boolean secondRejected = !actor.canPlayLand(second, false, null);
        boolean opponentRejected = !opponent.canPlayLand(opposingLand, false, null);
        assertTrue(secondRejected);
        assertTrue(opponentRejected);

        var mana = land.getManaAbilities().getFirst();
        mana.setActivatingPlayer(actor);
        assertTrue(ComputerUtil.playNoStack(actor, mana, game, false));
        var colors = StreamSupport.stream(actor.getManaPool().spliterator(), false)
                .map(m -> m.getColor()).toList();
        assertEquals(colors, List.of(MagicColor.RED));
        assertTrue(land.isTapped());
        assertTrue(game.getStack().isEmpty());
        var afterTap = Map.of("tapped", land.isTapped(), "pool", colors.size(),
                "red", colors.stream().filter(color -> color == MagicColor.RED).count(),
                "stack_size", game.getStack().size());

        assertTrue(game.getPhaseHandler().devAdvanceToPhase(PhaseType.COMBAT_BEGIN, null));
        assertEquals(game.getPhaseHandler().getPhase(), PhaseType.COMBAT_BEGIN);
        assertTrue(actor.getManaPool().isEmpty());
        write("play", role, Map.of("after_play", afterPlay, "after_tap", afterTap,
                "rejected", Map.of("second_land", secondRejected, "opposing_turn", opponentRejected),
                "empty_at_combat", actor.getManaPool().isEmpty()));
    }

    @Test(dataProvider = "seats")
    public void fetch(int seat, String role) throws Exception {
        var game = initAndCreateGame();
        var actor = game.getPlayers().get(seat);
        var opponent = game.getPlayers().get(1 - seat);
        actor.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, actor);

        var candidates = new ArrayList<String>();
        actor.dangerouslySetController(new PlayerControllerAi(game, actor, actor.getLobbyPlayer()) {
            @Override
            public Card chooseSingleCardForZoneChange(ZoneType destination, List<ZoneType> origin,
                    SpellAbility ability, CardCollection choices, DelayedReveal reveal,
                    String prompt, boolean optional, Player decider) {
                assertEquals(destination, ZoneType.Battlefield);
                assertEquals(origin, List.of(ZoneType.Library));
                assertTrue(candidates.isEmpty());
                Card selected = null;
                for (var card : choices) {
                    assertEquals(card.getOwner(), actor);
                    candidates.add(card.getName());
                    if (card.getName().equals(SNOW)) selected = card;
                }
                candidates.sort(String::compareTo);
                assertEquals(candidates, List.of("Mountain", SNOW));
                assertNotNull(selected);
                return selected;
            }
        });
        var source = addCardToZone(FETCH, actor, ZoneType.Battlefield);
        for (String name : List.of(SNOW, "Mountain", "Island", "Forest")) {
            addCardToZone(name, actor, ZoneType.Library);
        }
        addCardToZone(SNOW, opponent, ZoneType.Library);
        var ability = source.getSpellAbilities().stream().filter(a -> a.getApi() == ApiType.ChangeZone)
                .findFirst().orElseThrow();
        ability.setActivatingPlayer(actor);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, playing -> {}));
        boolean inGraveyard = actor.getCardsIn(ZoneType.Graveyard).stream()
                .anyMatch(card -> card.getName().equals(FETCH));
        assertTrue(inGraveyard);
        assertEquals(actor.getLife(), 19);
        assertEquals(game.getStack().size(), 1);
        var activation = Map.of("life", actor.getLife(), "source_in_graveyard", inGraveyard,
                "stack_size", game.getStack().size(), "library_size", actor.getCardsIn(ZoneType.Library).size());

        GameSimulator.resolveStack(game, opponent);
        var land = actor.getCardsIn(ZoneType.Battlefield).stream()
                .filter(card -> card.getName().equals(SNOW)).findFirst().orElseThrow();
        assertTrue(game.getStack().isEmpty());
        assertEquals(actor.getCardsIn(ZoneType.Library).size(), 3);
        assertEquals(opponent.getCardsIn(ZoneType.Library).size(), 1);
        write("fetch", role, Map.of("activation", activation, "candidates", candidates,
                "resolution", Map.of("land", snow(land), "stack_size", game.getStack().size(),
                        "library_size", actor.getCardsIn(ZoneType.Library).size())));
    }

    private static Map<String, ?> snow(Card land) {
        assertEquals(land.getName(), SNOW);
        assertTrue(land.isBasicLand());
        assertTrue(land.isSnow());
        assertTrue(land.getType().hasSubtype("Mountain"));
        assertFalse(land.isTapped());
        return Map.of("name", land.getName(), "basic", land.isBasicLand(), "snow", land.isSnow(),
                "mountain", land.getType().hasSubtype("Mountain"), "untapped", !land.isTapped());
    }

    private static void write(String window, String seat, Map<String, ?> projection) throws Exception {
        Files.writeString(Path.of(System.getProperty("magicai.output"), window + "-" + seat + ".json"),
                new Gson().toJson(projection));
    }
}
