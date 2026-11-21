package forge.ai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.game.Game;
import forge.game.GameActionUtil;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.OptionalCost;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.function.Consumer;

import static org.testng.Assert.*;

public class MagicAiIntoTheFloodMawTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String MAW = "Into the Flood Maw";
    private static final String CRYPT = "Tormod's Crypt";
    private static final String WARDEN = "Essence Warden";
    private static final String COUNTER = "Counterspell";
    private static final String BOLT = "Lightning Bolt";
    private static final String PREFIX = "magicai.into-the-flood-maw.";

    @DataProvider
    public Object[][] windows() throws Exception {
        var data = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(PREFIX + "input"))))
                .getAsJsonArray().forEach(input -> {
                    for (int seat : new int[]{0, 1}) data.add(new Object[]{input.getAsJsonObject(), seat});
                });
        return data.toArray(Object[][]::new);
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility cast(Player player, Card card, boolean gift, Consumer<SpellAbility> choose) {
        var game = player.getGame();
        game.getPhaseHandler().setPriority(player);
        var ability = card.getFirstSpellAbility();
        ability.setActivatingPlayer(player);
        if (gift) {
            var costs = GameActionUtil.getOptionalCostValues(ability).stream()
                    .filter(cost -> cost.getType() == OptionalCost.PromiseGift).toList();
            assertEquals(costs.size(), 1);
            ability = GameActionUtil.addOptionalCosts(ability, costs);
        }
        assertTrue(ability.canPlay(), card.getName());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability, choose), card.getName());
        settle(game);
        var cast = game.getStack().peekAbility();
        assertTrue(cast.isSpell());
        assertEquals(cast.getHostCard().getId(), card.getId());
        assertSame(cast.getActivatingPlayer(), player);
        return cast;
    }

    private static List<Card> fish(Player player) {
        return player.getCardsIn(ZoneType.Battlefield).stream()
                .filter(card -> card.isToken() && card.getType().hasCreatureType("Fish")).toList();
    }

    private static List<String> graveyard(Player player) {
        return player.getCardsIn(ZoneType.Graveyard).stream().map(Card::getName).sorted().toList();
    }

    private static JsonObject token(Card card, Player opponent) {
        assertSame(card.getController(), opponent);
        assertSame(card.getOwner(), opponent);
        assertTrue(card.isTapped() && card.isToken() && card.isCreature());
        assertTrue(card.isBlue() && !card.isWhite() && !card.isBlack() && !card.isRed() && !card.isGreen());
        assertEquals(card.getNetPower(), 1);
        assertEquals(card.getNetToughness(), 1);
        assertTrue(card.getType().hasCreatureType("Fish"));
        var out = new JsonObject();
        out.addProperty("name", card.getName());
        out.addProperty("owner", "opponent");
        out.addProperty("controller", "opponent");
        out.addProperty("tapped", card.isTapped());
        out.addProperty("token", card.isToken());
        out.add("colors", JSON.toJsonTree(List.of("Blue")));
        out.add("types", JSON.toJsonTree(List.of("Creature")));
        out.add("subtypes", JSON.toJsonTree(List.of("Fish")));
        out.add("stats", JSON.toJsonTree(List.of(card.getNetPower(), card.getNetToughness())));
        return out;
    }

    @Test(dataProvider = "windows")
    public void floodMaw(JsonObject input, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        caster.setLife(20, null);
        opponent.setLife(20, null);
        var island = addCard("Island", caster);
        var opposingLand = addCard("Island", opponent);
        var friendlyCreature = addCard("Craw Wurm", caster);
        var friendlyArtifact = addCard("Grafdigger's Cage", caster);
        addCardToZone("Ponder", opponent, ZoneType.Hand);
        String targetName = input.get("target").getAsString();
        var target = addCard(targetName, opponent);
        var opposingArtifact = CRYPT.equals(targetName) ? target : addCard(CRYPT, opponent);
        var maw = addCardToZone(MAW, caster, ZoneType.Hand);
        boolean gift = input.get("gift").getAsBoolean();
        String answer = input.has("response") ? input.get("response").getAsString() : "";
        if (COUNTER.equals(answer)) addCard("Island", opponent);
        if (BOLT.equals(answer)) addCard("Mountain", opponent);
        settle(game);

        var spell = cast(caster, maw, gift, ability -> {
            var secondary = ability.getSubAbility();
            assertEquals(ability.getMinTargets(), gift ? 0 : 1);
            assertEquals(secondary.getMinTargets(), gift ? 1 : 0);
            var branch = gift ? secondary : ability;
            assertFalse(branch.canTarget(opposingLand));
            assertFalse(branch.canTarget(friendlyCreature));
            assertFalse(branch.canTarget(friendlyArtifact));
            assertEquals(branch.canTarget(opposingArtifact), gift);
            assertTrue(branch.canTarget(target));
            branch.getTargets().add(target);
        });
        var actualTarget = (gift ? spell.getSubAbility() : spell).getTargets().getTargetCards().getFirst();
        assertEquals(actualTarget.getId(), target.getId());
        assertEquals(spell.isGiftPromised(), gift);
        assertSame(spell.getHostCard().getPromisedGift(), gift ? opponent : null);
        assertTrue(fish(caster).isEmpty() && fish(opponent).isEmpty());
        assertTrue(island.isTapped());
        assertEquals(spell.getPayingMana().size(), 1);
        var announced = new JsonObject();
        announced.addProperty("target", actualTarget.getName());
        announced.addProperty("gift_recipient", gift ? "opponent" : null);
        announced.addProperty("fish_count", fish(opponent).size());
        announced.addProperty("caster_island_tapped", island.isTapped());
        announced.addProperty("mana_paid", spell.getPayingMana().size());

        if (!answer.isEmpty()) {
            var response = addCardToZone(answer, opponent, ZoneType.Hand);
            cast(opponent, response, false, ability -> {
                if (BOLT.equals(answer)) {
                    assertTrue(ability.canTarget(target));
                    ability.getTargets().add(target);
                } else {
                    assertTrue(ability.canTargetSpellAbility(spell));
                    ability.getTargets().add(spell);
                }
            });
            resolve(game);
            assertTrue(fish(opponent).isEmpty());
            assertEquals(game.getStack().size(), COUNTER.equals(answer) ? 0 : 1);
        }
        if (!COUNTER.equals(answer)) resolve(game);
        if (WARDEN.equals(targetName)) {
            assertEquals(game.getStack().size(), 1);
            assertEquals(game.getStack().peekAbility().getHostCard().getName(), WARDEN);
            assertEquals(opponent.getLife(), 20);
            assertEquals(fish(opponent).size(), 1);
            resolve(game);
        }
        assertTrue(game.getStack().isEmpty());
        assertTrue(fish(caster).isEmpty());
        assertEquals(fish(opponent).size(), gift && answer.isEmpty() ? 1 : 0);
        boolean onBattlefield = opponent.getCardsIn(ZoneType.Battlefield).stream()
                .anyMatch(card -> card.getId() == target.getId());
        boolean inHand = opponent.getCardsIn(ZoneType.Hand).stream()
                .anyMatch(card -> card.getId() == target.getId());
        assertEquals(onBattlefield, COUNTER.equals(answer));
        assertEquals(inHand, answer.isEmpty());
        var end = new JsonObject();
        end.addProperty("target_on_battlefield", onBattlefield);
        end.addProperty("target_in_owner_hand", inHand);
        end.add("fish", JSON.toJsonTree(fish(opponent).stream().map(card -> token(card, opponent)).toList()));
        end.add("life", JSON.toJsonTree(List.of(caster.getLife(), opponent.getLife())));
        end.add("graveyard", JSON.toJsonTree(Arrays.asList(graveyard(caster), graveyard(opponent))));
        end.addProperty("stack_size", game.getStack().size());

        var trace = new JsonObject();
        trace.add("cast", announced);
        trace.add("final", end);
        Files.writeString(Path.of(System.getProperty(PREFIX + "output"),
                input.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(trace));
    }
}
