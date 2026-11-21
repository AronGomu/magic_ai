package forge.ai.simulation;

import com.google.gson.Gson;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.MagicColor;
import forge.game.GameActionUtil;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.cost.Cost;
import forge.game.cost.CostReturn;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import forge.util.collect.FCollectionView;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.atomic.AtomicReference;
import java.util.stream.StreamSupport;

import static org.testng.Assert.*;

public class MagicAiSnowCoveredIslandTest extends AITest {
    private static final String SNOW = "Snow-Covered Island";
    private static final String SNOW_MOUNTAIN = "Snow-Covered Mountain";
    private static final String DAZE = "Daze";
    private static final String BOLT = "Lightning Bolt";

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
        var second = addCardToZone("Island", actor, ZoneType.Hand);
        var opposingLand = addCardToZone(SNOW, opponent, ZoneType.Hand);

        assertTrue(actor.canPlayLand(handLand, false, null));
        var land = actor.playLand(handLand, null);
        assertNotNull(land);
        assertTrue(game.getStack().isEmpty());
        var afterPlay = Map.of("land", landProjection(land, SNOW), "stack_size", game.getStack().size());
        boolean secondRejected = !actor.canPlayLand(second, false, null);
        boolean opponentRejected = !opponent.canPlayLand(opposingLand, false, null);
        assertTrue(secondRejected);
        assertTrue(opponentRejected);

        tap(actor, land, "U");
        var colors = StreamSupport.stream(actor.getManaPool().spliterator(), false)
                .map(m -> m.getColor()).toList();
        assertEquals(colors, List.of(MagicColor.BLUE));
        assertTrue(land.isTapped());
        assertTrue(game.getStack().isEmpty());
        var afterTap = Map.of("tapped", land.isTapped(), "pool", colors.size(),
                "blue", colors.stream().filter(color -> color == MagicColor.BLUE).count(),
                "stack_size", game.getStack().size());

        assertTrue(game.getPhaseHandler().devAdvanceToPhase(PhaseType.COMBAT_BEGIN, null));
        assertEquals(game.getPhaseHandler().getPhase(), PhaseType.COMBAT_BEGIN);
        assertTrue(actor.getManaPool().isEmpty());
        write("play", role, Map.of("after_play", afterPlay, "after_tap", afterTap,
                "rejected", Map.of("second_land", secondRejected, "opposing_turn", opponentRejected),
                "empty_at_combat", actor.getManaPool().isEmpty()));
    }

    @Test(dataProvider = "seats")
    public void islandFetch(int seat, String role) throws Exception {
        fetch(seat, role, "Flooded Strand", "flooded-strand", SNOW, List.of("Island", SNOW));
    }

    @Test(dataProvider = "seats")
    public void mountainFetch(int seat, String role) throws Exception {
        fetch(seat, role, "Bloodstained Mire", "bloodstained-mire", SNOW_MOUNTAIN, List.of(SNOW_MOUNTAIN));
    }

    private void fetch(int seat, String role, String fetch, String window, String choice,
                       List<String> expectedCandidates) throws Exception {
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
                    if (card.getName().equals(choice)) selected = card;
                }
                candidates.sort(String::compareTo);
                assertEquals(candidates, expectedCandidates);
                assertNotNull(selected);
                return selected;
            }
        });
        var source = addCardToZone(fetch, actor, ZoneType.Battlefield);
        for (String name : List.of(SNOW, "Island", SNOW_MOUNTAIN, "Forest")) {
            addCardToZone(name, actor, ZoneType.Library);
        }
        addCardToZone(SNOW, opponent, ZoneType.Library);
        var ability = source.getSpellAbilities().stream().filter(a -> a.getApi() == ApiType.ChangeZone)
                .findFirst().orElseThrow();
        ability.setActivatingPlayer(actor);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, playing -> {}));
        boolean inGraveyard = actor.getCardsIn(ZoneType.Graveyard).stream()
                .anyMatch(card -> card.getName().equals(fetch));
        assertTrue(inGraveyard);
        assertEquals(actor.getLife(), 19);
        assertEquals(game.getStack().size(), 1);
        var activation = Map.of("life", actor.getLife(), "source_in_graveyard", inGraveyard,
                "stack_size", game.getStack().size(), "library_size", actor.getCardsIn(ZoneType.Library).size());

        GameSimulator.resolveStack(game, opponent);
        var land = actor.getCardsIn(ZoneType.Battlefield).stream()
                .filter(card -> card.getName().equals(choice)).findFirst().orElseThrow();
        assertTrue(game.getStack().isEmpty());
        assertEquals(actor.getCardsIn(ZoneType.Library).size(), 3);
        assertEquals(opponent.getCardsIn(ZoneType.Library).size(), 1);
        write(window, role, Map.of("activation", activation, "candidates", candidates,
                "resolution", Map.of("land", landProjection(land, choice), "stack_size", game.getStack().size(),
                        "library_size", actor.getCardsIn(ZoneType.Library).size())));
    }

    @Test(dataProvider = "seats")
    public void daze(int seat, String role) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getPlayers().get(seat);
        var payer = game.getPlayers().get(1 - seat);
        caster.setLife(20, null);
        payer.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, payer);

        var bolt = addCardToZone(BOLT, payer, ZoneType.Hand);
        var redSource = addCardToZone("Mountain", payer, ZoneType.Battlefield);
        var otherIsland = addCardToZone("Island", payer, ZoneType.Battlefield);
        var daze = addCardToZone(DAZE, caster, ZoneType.Hand);
        var snowIsland = addCardToZone(SNOW, caster, ZoneType.Battlefield);
        addCardToZone(SNOW_MOUNTAIN, caster, ZoneType.Battlefield);

        var burn = bolt.getFirstSpellAbility();
        burn.setActivatingPlayer(payer);
        tap(payer, redSource, "R");
        assertTrue(ComputerUtil.handlePlayingSpellAbility(payer, burn, ability -> {
            assertTrue(ability.canTarget(caster));
            ability.getTargets().add(caster);
        }));
        var boltOnStack = game.getStack().peekAbility();
        assertEquals(boltOnStack.getHostCard().getName(), BOLT);

        tap(caster, snowIsland, "U");
        long battlefieldTimestamp = snowIsland.getGameTimestamp();
        var alternatives = GameActionUtil.getAlternativeCosts(daze.getFirstSpellAbility(), caster, true);
        assertEquals(alternatives.size(), 1);
        var answer = alternatives.getFirst();
        answer.setActivatingPlayer(caster);
        var returnCost = answer.getPayCosts().getCostParts().stream()
                .filter(CostReturn.class::isInstance).map(CostReturn.class::cast).findFirst().orElseThrow();
        assertTrue(returnCost.canPay(answer, caster, false));
        assertEquals(returnCost.getMaxAmountX(answer, caster, false).intValue(), 1);
        var eligible = ComputerUtil.chooseReturnType(caster, returnCost.getType(), daze, null, 1, answer);
        assertEquals(eligible.size(), 1);
        assertSame(eligible.getFirst(), snowIsland);

        assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, answer, ability -> {
            assertTrue(ability.canTargetSpellAbility(boltOnStack));
            ability.getTargets().add(boltOnStack);
        }));
        assertEquals(game.getStack().size(), 2);
        assertEquals(game.getStack().peekAbility().getHostCard().getName(), DAZE);
        assertEquals(caster.getCardsIn(ZoneType.Hand).size(), 1);
        var returned = caster.getCardsIn(ZoneType.Hand).getFirst();
        assertEquals(returned.getName(), SNOW);
        assertSame(returned.getOwner(), caster);
        assertNotEquals(returned.getGameTimestamp(), battlefieldTimestamp);
        assertFalse(caster.getCardsIn(ZoneType.Battlefield).stream().anyMatch(card -> card.getName().equals(SNOW)));
        long blue = StreamSupport.stream(caster.getManaPool().spliterator(), false)
                .filter(mana -> mana.getColor() == MagicColor.BLUE).count();
        assertEquals(blue, 1L);
        var afterCast = Map.of("returned", returned.getName(), "new_identity", true,
                "blue_in_pool", blue, "stack_size", game.getStack().size());

        var tax = new AtomicReference<Map<String, ?>>();
        payer.dangerouslySetController(new PlayerControllerAi(game, payer, payer.getLobbyPlayer()) {
            @Override
            public boolean payCostToPreventEffect(Cost cost, SpellAbility ability, boolean alreadyPaid,
                                                  FCollectionView<Player> allPayers) {
                assertNull(tax.get());
                assertFalse(alreadyPaid);
                assertEquals(allPayers.size(), 1);
                assertTrue(allPayers.contains(payer));
                assertFalse(otherIsland.isTapped());
                assertEquals(ability.getHostCard().getName(), DAZE);
                var target = ability.getTargets().getTargetSpells().iterator().next();
                assertSame(target, boltOnStack);
                int generic = cost.getCostMana().getMana().getGenericCost();
                assertEquals(generic, 1);
                tax.set(Map.of("target", target.getHostCard().getName(), "generic", generic, "paid", false));
                return false;
            }
        });
        game.getStack().resolveStack();
        assertNotNull(tax.get());
        assertTrue(game.getStack().isEmpty());
        assertEquals(caster.getLife(), 20);
        boolean boltInGraveyard = payer.getCardsIn(ZoneType.Graveyard).stream().anyMatch(card -> card.getName().equals(BOLT));
        boolean dazeInGraveyard = caster.getCardsIn(ZoneType.Graveyard).stream().anyMatch(card -> card.getName().equals(DAZE));
        assertTrue(boltInGraveyard);
        assertTrue(dazeInGraveyard);
        write("daze", role, Map.of("eligible_return", eligible.stream().map(Card::getName).toList(),
                "after_cast", afterCast, "tax", tax.get(), "resolution", Map.of(
                        "bolt_in_graveyard", boltInGraveyard, "daze_in_graveyard", dazeInGraveyard,
                        "caster_life", caster.getLife(), "stack_size", game.getStack().size())));
    }

    private static void tap(Player player, Card source, String color) {
        var ability = source.getManaAbilities().stream().filter(mana -> mana.canProduce(color)).findFirst().orElseThrow();
        ability.setActivatingPlayer(player);
        assertTrue(ComputerUtil.playNoStack(player, ability, player.getGame(), false));
        assertTrue(source.isTapped());
    }

    private static Map<String, ?> landProjection(Card land, String name) {
        assertEquals(land.getName(), name);
        assertTrue(land.isBasicLand());
        assertTrue(land.isSnow());
        assertTrue(land.getType().hasSubtype(name.equals(SNOW) ? "Island" : "Mountain"));
        assertFalse(land.isTapped());
        return Map.of("name", land.getName(), "basic", land.isBasicLand(), "snow", land.isSnow(),
                "island", land.getType().hasSubtype("Island"), "untapped", !land.isTapped());
    }

    private static void write(String window, String seat, Map<String, ?> projection) throws Exception {
        Files.writeString(Path.of(System.getProperty("magicai.output"), window + "-" + seat + ".json"),
                new Gson().toJson(projection));
    }
}
