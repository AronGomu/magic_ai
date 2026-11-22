package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.AiCostDecision;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.CardType.Supertype;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.cost.Cost;
import forge.game.cost.CostPayLife;
import forge.game.cost.CostPayment;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.LandAbility;
import forge.game.spellability.SpellAbility;
import forge.game.trigger.WrappedAbility;
import forge.game.zone.ZoneType;
import forge.util.collect.FCollectionView;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiBloodMoonTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.blood-moon.";
    private static final String MOON = "Blood Moon";
    private static final String PONDER = "Ponder";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(window -> {
                    for (int seat : new int[]{0, 1}) rows.add(new Object[]{window.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static Card card(Player owner, ZoneType zone, String name) {
        return owner.getCardsIn(zone).stream().filter(c -> c.getName().equals(name)).findFirst().orElseThrow();
    }

    private static JsonObject landState(Card land) {
        assertTrue(land.isLand() && land.isColorless());
        var state = new JsonObject();
        state.add("subtypes", JSON.toJsonTree(land.getType().getSubtypes().stream().sorted().toList()));
        state.addProperty("basic", land.getType().hasSupertype(Supertype.Basic));
        return state;
    }

    private static JsonObject watched(Card forest, Card dual, Card waste) {
        var row = new JsonObject();
        row.add("forest", landState(forest));
        row.add("dual", landState(dual));
        row.add("wasteland", landState(waste));
        row.addProperty("wasteland_destroy", waste.getSpellAbilities().stream().anyMatch(sa -> sa.getApi() == ApiType.Destroy));
        return row;
    }

    private static String manaName(SpellAbility ability) {
        return switch (ability.getManaPart().getOrigProduced()) {
            case "U" -> "Blue";
            case "R" -> "Red";
            case "G" -> "Green";
            case "C" -> "Colorless";
            default -> throw new AssertionError("unexpected mana ability " + ability);
        };
    }

    private static void tap(Player player, Card land) {
        var ability = land.getManaAbilities().getFirst().copy(player);
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.playNoStack(player, ability, player.getGame(), false));
        assertTrue(land.isTapped());
    }

    private static SpellAbility cast(Player player, Card hand, Card target) {
        var game = player.getGame();
        game.getPhaseHandler().setPriority(player);
        var spell = hand.getSpellAbilities().stream().filter(SpellAbility::isSpell).findFirst().orElseThrow();
        spell.setActivatingPlayer(player);
        assertTrue(spell.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, spell, announced -> {
            if (target != null) announced.getTargets().add(target);
        }));
        settle(game);
        assertEquals(game.getStack().size(), 1);
        var stacked = game.getStack().peekAbility();
        assertTrue(stacked.isSpell());
        assertSame(stacked.getActivatingPlayer(), player);
        assertEquals(stacked.getHostCard().getId(), hand.getId());
        assertEquals(stacked.getTargets().size(), target == null ? 0 : 1);
        return stacked;
    }

    private JsonObject enter(Player owner, Card hand, String landName, boolean acceptLife) {
        var game = owner.getGame();
        var row = new JsonObject();
        row.addProperty("life_payment", (Integer) null);
        owner.dangerouslySetController(new PlayerControllerAi(game, owner, owner.getLobbyPlayer()) {
            @Override
            public boolean payCostToPreventEffect(Cost cost, SpellAbility ability, boolean alreadyPaid,
                                                  FCollectionView<Player> allPayers) {
                assertFalse(alreadyPaid);
                assertEquals(allPayers.size(), 1);
                assertEquals(ability.getHostCard().getName(), landName);
                assertTrue(row.get("life_payment").isJsonNull());
                var life = (CostPayLife) cost.getCostParts().get(0);
                row.addProperty("life_payment", life.getAbilityAmount(ability));
                return acceptLife && new CostPayment(cost, ability)
                        .payComputerCosts(new AiCostDecision(owner, ability, true));
            }

            @Override
            public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities) {
                assertEquals(abilities.size(), 1);
                var ability = abilities.get(0);
                assertEquals(ability.getHostCard().getName(), landName);
                assertSame(ability.getActivatingPlayer(), owner);
                assertEquals(ability.getMinTargets(), 1);
                assertEquals(ability.getMaxTargets(), 1);
                var choices = game.getRegisteredPlayers().stream().flatMap(
                        p -> p.getCardsIn(ZoneType.Graveyard).stream()).filter(ability::canTarget).toList();
                assertEquals(choices.size(), 1);
                assertEquals(choices.get(0).getName(), PONDER);
                assertSame(choices.get(0).getOwner(), owner);
                ability.resetTargets();
                ability.getTargets().add(choices.get(0));
                assertTrue(game.getStack().hasLegalTargeting(ability));
                assertTrue(ComputerUtil.playStack(ability, owner, game));
            }

            @Override
            public boolean confirmTrigger(WrappedAbility ability) {
                assertEquals(ability.getHostCard().getName(), landName);
                assertEquals(ability.getTargets().getTargetCards().getFirst().getName(), PONDER);
                return true;
            }
        });
        game.getPhaseHandler().setPriority(owner);
        long handStamp = hand.getGameTimestamp();
        if (hand.getName().equals(landName)) {
            assertTrue(owner.canPlayLand(hand, false, null));
            assertNotNull(owner.playLand(hand, null));
        } else {
            var land = new LandAbility(hand, hand.getAlternateState());
            land.setActivatingPlayer(owner);
            assertTrue(land.canPlay());
            land.resolve();
        }
        settle(game);
        var land = card(owner, ZoneType.Battlefield, landName);
        assertEquals(land.getId(), hand.getId());
        assertNotEquals(land.getGameTimestamp(), handStamp);
        assertSame(land.getController(), owner);
        assertSame(land.getOwner(), owner);
        assertEquals(land.getCMC(), 0);
        assertEquals(owner.getLandsPlayedThisTurn(), 1);
        String returned = null;
        if (!game.getStack().isEmpty()) {
            assertEquals(game.getStack().size(), 1);
            var trigger = game.getStack().peekAbility();
            assertTrue(trigger.isTrigger());
            assertEquals(trigger.getHostCard().getId(), land.getId());
            returned = trigger.getTargets().getTargetCards().getFirst().getName();
            resolve(game);
            assertEquals(owner.getCardsIn(ZoneType.Library).getFirst().getName(), returned);
            assertFalse(owner.getCardsIn(ZoneType.Graveyard).stream().anyMatch(c -> c.getName().equals(PONDER)));
        }
        row.add("land", landState(land));
        row.addProperty("life", owner.getLife());
        row.addProperty("tapped", land.isTapped());
        row.add("mana_choices", JSON.toJsonTree(land.isTapped() ? List.of() :
                land.getManaAbilities().stream().map(MagicAiBloodMoonTest::manaName).distinct().sorted().toList()));
        row.addProperty("lands_played", owner.getLandsPlayedThisTurn());
        row.addProperty("returned_to_library", returned);
        return row;
    }

    @Test(dataProvider = "windows")
    public void moon(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a);
        game.getPhaseHandler().setPriority(a);
        var mountain = addCard("Mountain", a);
        var forests = addCards("Forest", 2, a);
        var plains = addCard("Plains", a);
        var dual = addCard("Tropical Island", a);
        var waste = addCard("Wasteland", b);
        var moonHand = addCardToZone(MOON, a, ZoneType.Hand);
        var disenchant = addCardToZone("Disenchant", a, ZoneType.Hand);
        String handName = window.get("hand").getAsString();
        String landName = window.get("land").getAsString();
        var firstHand = addCardToZone(handName, a, ZoneType.Hand);
        var secondHand = addCardToZone(handName, b, ZoneType.Hand);
        for (var player : List.of(a, b)) {
            player.setLife(20, null);
            for (int i = 0; i < window.get("islands").getAsInt(); i++) addCard("Island", player);
            addCardToZone(PONDER, player, ZoneType.Graveyard);
            addCardToZone("Grizzly Bears", player, ZoneType.Graveyard);
            addCardToZone("Forest", player, ZoneType.Library);
        }
        settle(game);
        var result = new JsonObject();
        tap(a, mountain);
        forests.forEach(forest -> tap(a, forest));
        var spell = cast(a, moonHand, null);
        long stackStamp = spell.getHostCard().getGameTimestamp();
        var cast = new JsonObject();
        assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
        assertFalse(a.getCardsIn(ZoneType.Hand).contains(moonHand));
        assertTrue(spell.getHostCard().getColor().hasRed());
        cast.addProperty("mana_value", spell.getHostCard().getCMC());
        cast.addProperty("mana_paid", spell.getPayingMana().size());
        cast.add("lands", watched(forests.get(0), dual, waste));
        result.add("cast", cast);
        resolve(game);

        var moon = card(a, ZoneType.Battlefield, MOON);
        long moonStamp = moon.getGameTimestamp();
        assertNotEquals(moonStamp, stackStamp);
        var affected = watched(forests.get(0), dual, waste);
        result.add("resolved", affected);
        result.add("entry", enter(a, firstHand, landName, false));
        var first = card(a, ZoneType.Battlefield, landName);
        var firstStamp = first.getGameTimestamp();
        boolean firstTapped = first.isTapped();

        tap(a, plains);
        tap(a, dual);
        assertEquals(a.getManaPool().getAmountOfColor(MagicColor.RED), 1);
        cast(a, disenchant, moon);
        assertEquals(watched(forests.get(0), dual, waste), affected);
        resolve(game);
        assertNotEquals(card(a, ZoneType.Graveyard, MOON).getGameTimestamp(), moonStamp);
        first = card(a, ZoneType.Battlefield, landName);
        assertEquals(first.getGameTimestamp(), firstStamp);
        if (!first.isTapped()) {
            assertEquals(first.getManaAbilities().stream().map(MagicAiBloodMoonTest::manaName).sorted().toList(),
                    List.of(JSON.fromJson(window.get("mana"), String[].class)));
        }
        var restored = new JsonObject();
        restored.add("lands", watched(forests.get(0), dual, waste));
        restored.add("first_land", landState(first));
        restored.addProperty("first_tap_preserved", firstTapped == first.isTapped());
        restored.addProperty("stack_size", game.getStack().size());
        restored.addProperty("moon_in_graveyard", true);
        result.add("restored", restored);

        // This harness starts the opponent's next main directly, with fresh priority.
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, b, 2);
        assertEquals(waste.getManaAbilities().stream().map(MagicAiBloodMoonTest::manaName).toList(), List.of("Colorless"));
        result.add("next_entry", enter(b, secondHand, landName, true));
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
