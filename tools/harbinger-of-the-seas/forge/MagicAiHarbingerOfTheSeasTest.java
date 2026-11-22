package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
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
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import forge.util.collect.FCollectionView;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiHarbingerOfTheSeasTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.harbinger.";
    private static final String HARBINGER = "Harbinger of the Seas";
    private static final String MOON = "Blood Moon";
    private static final String VENTS = "Steam Vents";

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

    private static JsonObject lands(Card forest, Card dual, Card waste) {
        var row = new JsonObject();
        row.add("forest", landState(forest));
        row.add("dual", landState(dual));
        row.add("wasteland", landState(waste));
        row.addProperty("wasteland_destroy",
                waste.getSpellAbilities().stream().anyMatch(sa -> sa.getApi() == ApiType.Destroy));
        return row;
    }

    private static List<String> manaChoices(Card land) {
        if (land.isTapped()) return List.of();
        return land.getManaAbilities().stream().map(ability -> switch (ability.getManaPart().getOrigProduced()) {
            case "U" -> "Blue";
            case "R" -> "Red";
            case "G" -> "Green";
            case "C" -> "Colorless";
            default -> throw new AssertionError("unexpected mana ability " + ability);
        }).distinct().sorted().toList();
    }

    private static void tap(Player player, Card land, String symbol) {
        var ability = land.getManaAbilities().stream()
                .filter(candidate -> candidate.getManaPart().getOrigProduced().equals(symbol))
                .findFirst().orElseThrow().copy(player);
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

    private static void checkCreature(Card card) {
        assertTrue(card.isCreature());
        assertTrue(card.getColor().hasBlue());
        assertTrue(card.getType().hasSubtype("Merfolk") && card.getType().hasSubtype("Wizard"));
        assertEquals(card.getNetPower(), 2);
        assertEquals(card.getNetToughness(), 2);
        assertEquals(card.getCMC(), 3);
    }

    private static JsonObject enter(Player owner, boolean acceptLife) {
        var game = owner.getGame();
        var row = new JsonObject();
        row.addProperty("life_offer", (Integer) null);
        owner.dangerouslySetController(new PlayerControllerAi(game, owner, owner.getLobbyPlayer()) {
            @Override
            public boolean payCostToPreventEffect(Cost cost, SpellAbility ability, boolean alreadyPaid,
                                                  FCollectionView<Player> allPayers) {
                assertFalse(alreadyPaid);
                assertEquals(allPayers.size(), 1);
                assertEquals(ability.getHostCard().getName(), VENTS);
                assertTrue(row.get("life_offer").isJsonNull());
                var life = (CostPayLife) cost.getCostParts().get(0);
                row.addProperty("life_offer", life.getAbilityAmount(ability));
                return acceptLife && new CostPayment(cost, ability)
                        .payComputerCosts(new AiCostDecision(owner, ability, true));
            }
        });
        var hand = card(owner, ZoneType.Hand, VENTS);
        long handStamp = hand.getGameTimestamp();
        game.getPhaseHandler().setPriority(owner);
        assertTrue(owner.canPlayLand(hand, false, null));
        assertNotNull(owner.playLand(hand, null));
        settle(game);
        var land = card(owner, ZoneType.Battlefield, VENTS);
        assertEquals(land.getId(), hand.getId());
        assertNotEquals(land.getGameTimestamp(), handStamp);
        assertSame(land.getController(), owner);
        assertEquals(land.getCMC(), 0);
        assertTrue(game.getStack().isEmpty());
        row.addProperty("life", owner.getLife());
        row.addProperty("tapped", land.isTapped());
        row.add("land", landState(land));
        row.add("mana_choices", JSON.toJsonTree(manaChoices(land)));
        return row;
    }

    @Test(dataProvider = "windows")
    public void harbinger(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a);
        game.getPhaseHandler().setPriority(a);
        var islands = addCards("Island", 2, a);
        var forests = addCards("Forest", 3, a);
        var mountains = addCards("Mountain", 2, a);
        var plains = addCard("Plains", a);
        var dual = addCard("Tropical Island", a);
        var waste = addCard("Wasteland", b);
        var ordered = new ArrayList<String>();
        window.getAsJsonArray("sources").forEach(source -> {
            ordered.add(source.getAsString());
            addCardToZone(source.getAsString(), a, ZoneType.Hand);
        });
        addCardToZone("Lightning Bolt", a, ZoneType.Hand);
        addCardToZone("Disenchant", a, ZoneType.Hand);
        for (var player : List.of(a, b)) {
            player.setLife(20, null);
            addCardToZone(VENTS, player, ZoneType.Hand);
        }
        settle(game);

        var result = new JsonObject();
        result.add("before", lands(forests.get(0), dual, waste));
        var casts = new JsonArray();
        for (String name : ordered) {
            var hand = card(a, ZoneType.Hand, name);
            if (name.equals(HARBINGER)) {
                checkCreature(hand);
                islands.forEach(island -> tap(a, island, "U"));
                tap(a, forests.get(0), "G");
            } else {
                assertEquals(name, MOON);
                tap(a, mountains.get(0), "R");
                tap(a, forests.get(1), "G");
                tap(a, forests.get(2), "G");
            }
            var spell = cast(a, hand, null);
            var stacked = spell.getHostCard();
            long stackStamp = stacked.getGameTimestamp();
            assertTrue(stacked.isInZone(ZoneType.Stack));
            assertFalse(a.getCardsIn(ZoneType.Hand).contains(hand));
            if (name.equals(HARBINGER)) checkCreature(stacked);
            var row = new JsonObject();
            row.addProperty("spell", stacked.getName());
            row.addProperty("mana_value", stacked.getCMC());
            row.addProperty("mana_paid", spell.getPayingMana().size());
            row.add("on_stack", lands(forests.get(0), dual, waste));
            resolve(game);
            var resolved = card(a, ZoneType.Battlefield, name);
            assertNotEquals(resolved.getGameTimestamp(), stackStamp);
            if (name.equals(HARBINGER)) checkCreature(resolved);
            row.add("resolved", lands(forests.get(0), dual, waste));
            casts.add(row);
        }
        result.add("casts", casts);
        result.add("first_entry", enter(a, false));
        var entrant = card(a, ZoneType.Battlefield, VENTS);
        long entrantStamp = entrant.getGameTimestamp();
        boolean tapped = entrant.isTapped();

        var removals = new JsonArray();
        Collections.reverse(ordered);
        for (String name : ordered) {
            var target = card(a, ZoneType.Battlefield, name);
            long targetStamp = target.getGameTimestamp();
            String spellName;
            if (name.equals(HARBINGER)) {
                spellName = "Lightning Bolt";
                tap(a, mountains.get(1), "R");
            } else {
                spellName = "Disenchant";
                tap(a, plains, "W");
                tap(a, dual, "R");
                assertEquals(a.getManaPool().getAmountOfColor(MagicColor.RED), 1);
            }
            cast(a, card(a, ZoneType.Hand, spellName), target);
            var row = new JsonObject();
            row.addProperty("source", name);
            row.addProperty("removed_by", spellName);
            row.add("on_stack", lands(forests.get(0), dual, waste));
            int life = a.getLife();
            resolve(game);
            var graveyard = card(a, ZoneType.Graveyard, name);
            assertEquals(graveyard.getId(), target.getId());
            assertNotEquals(graveyard.getGameTimestamp(), targetStamp);
            entrant = card(a, ZoneType.Battlefield, VENTS);
            assertEquals(entrant.getGameTimestamp(), entrantStamp);
            assertEquals(a.getLife(), life);
            assertTrue(game.getStack().isEmpty());
            row.add("resolved", lands(forests.get(0), dual, waste));
            row.add("entrant", landState(entrant));
            row.add("entrant_mana_choices", JSON.toJsonTree(manaChoices(entrant)));
            row.addProperty("entrant_tap_preserved", tapped == entrant.isTapped());
            row.addProperty("source_in_graveyard", true);
            removals.add(row);
        }
        result.add("removals", removals);

        // This harness sets up the next main phase directly with the other seat active.
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, b, 2);
        result.add("restored_entry", enter(b, true));
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
