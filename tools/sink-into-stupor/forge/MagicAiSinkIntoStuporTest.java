package forge.ai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.GameObject;
import forge.game.card.Card;
import forge.game.cost.Cost;
import forge.game.cost.CostPayLife;
import forge.game.cost.CostPayment;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.LandAbility;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import forge.util.collect.FCollectionView;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.stream.Stream;

import static org.testng.Assert.*;

public class MagicAiSinkIntoStuporTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String FRONT = "Sink into Stupor";
    private static final String BACK = "Soporific Springs";
    private static final String BEARS = "Grizzly Bears";
    private static final String BOLT = "Lightning Bolt";

    @DataProvider
    public Object[][] windows() throws Exception {
        var input = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.stupor.input")))).getAsJsonArray();
        return input.asList().stream().flatMap(row ->
                Stream.of(new Object[]{row.getAsJsonObject(), 0},
                          new Object[]{row.getAsJsonObject(), 1})).toArray(Object[][]::new);
    }

    @Test(dataProvider = "windows")
    public void stupor(JsonObject input, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        String name = input.get("name").getAsString();
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, name.equals("return-owned") ? b : a);
        prepare(a, input.getAsJsonArray("actor"), input.has("life") ? input.get("life").getAsInt() : 20);
        prepare(b, input.getAsJsonArray("opponent"), 20);
        settle(game);
        var result = name.startsWith("land-") ? land(game, a, b, name) : spell(game, a, b, name);
        Files.writeString(Path.of(System.getProperty("magicai.stupor.output"),
                name + (seat == 0 ? "-One.json" : "-Two.json")), result.toString());
    }

    private void prepare(Player player, JsonArray objects, int life) {
        player.setLife(life, null);
        for (var entry : objects) {
            var object = entry.getAsJsonObject();
            int count = object.has("count") ? object.get("count").getAsInt() : 1;
            for (int i = 0; i < count; i++) {
                addCardToZone(object.get("card").getAsString(), player,
                        ZoneType.valueOf(object.get("zone").getAsString()));
            }
        }
    }

    private static Card find(Player player, String name, ZoneType zone) {
        return player.getCardsIn(zone).stream().filter(card -> card.getName().equals(name))
                .findFirst().orElseThrow(() -> new AssertionError("Missing " + name + " in " + zone));
    }

    private static SpellAbility cast(Game game, Player player, String name, GameObject target) {
        var spell = find(player, name, ZoneType.Hand).getFirstSpellAbility();
        game.getPhaseHandler().setPriority(player);
        spell.setActivatingPlayer(player);
        assertTrue(spell.canPlay(), name);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, spell, playing -> {
            assertTrue(playing.canTarget(target), name + " targeting " + target);
            playing.getTargets().add(target);
            assertTrue(game.getStack().hasLegalTargeting(playing));
        }));
        return game.getStack().peekAbility();
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static JsonObject snapshot(Game game, Player a, Player b, String target) {
        var row = new JsonObject();
        var life = new JsonArray();
        life.add(a.getLife());
        life.add(b.getLife());
        row.add("life", life);
        row.addProperty("stack_size", game.getStack().size());
        for (var player : new Player[]{a, b}) {
            String prefix = player == a ? "actor_" : "opponent_";
            row.add(prefix + "hand", JSON.toJsonTree(player.getCardsIn(ZoneType.Hand).stream()
                    .map(Card::getName).sorted().toList()));
            row.add(prefix + "graveyard", JSON.toJsonTree(player.getCardsIn(ZoneType.Graveyard).stream()
                    .map(Card::getName).sorted().toList()));
        }
        row.addProperty("target_on_battlefield", game.getCardsIn(ZoneType.Battlefield).stream()
                .anyMatch(card -> card.getName().equals(target)));
        return row;
    }

    private static JsonObject spell(Game game, Player a, Player b, String name) {
        GameObject target;
        SpellAbility original = null;
        if (name.equals("return-spell")) {
            var bear = find(a, BEARS, ZoneType.Battlefield);
            target = cast(game, b, FRONT, bear);
        } else if (name.equals("return-copy")) {
            b.dangerouslySetController(new PlayerControllerAi(game, b, b.getLobbyPlayer()) {
                @Override void chooseNewTargetsForCopy(SpellAbility copy) {
                    assertEquals(copy.getHostCard().getName(), BOLT);
                    assertEquals(copy.getTargets().get(0), a);
                }
            });
            original = cast(game, b, BOLT, a);
            cast(game, b, "Twincast", original);
            resolve(game);
            var copy = game.getStack().peekAbility();
            assertTrue(copy.isCopied());
            assertNotEquals(copy.getHostCard().getId(), original.getHostCard().getId());
            target = copy;
        } else if (name.equals("return-owned")) {
            var bear = find(a, BEARS, ZoneType.Battlefield);
            cast(game, b, "Invoke the Winds", bear);
            resolve(game);
            assertSame(bear.getOwner(), a);
            assertSame(bear.getController(), b);
            target = bear;
        } else {
            assertEquals(name, "target-departs");
            target = find(b, BEARS, ZoneType.Battlefield);
        }
        var spell = cast(game, a, FRONT, target);
        var card = spell.getHostCard();
        assertTrue(card.isInstant() && card.isBlue());
        assertEquals(card.getName(), FRONT);
        assertSame(spell.getActivatingPlayer(), a);
        assertEquals(spell.getPayingMana().size(), 3);
        var selected = spell.getTargets().get(0);
        var targetCard = selected instanceof SpellAbility sa ? sa.getHostCard() : (Card) selected;
        boolean copied = selected instanceof SpellAbility sa && sa.isCopied();
        assertSame(targetCard.getController(), b);
        assertEquals(copied, name.equals("return-copy"));

        var announced = new JsonObject();
        announced.addProperty("target", targetCard.getName());
        announced.addProperty("target_copy", copied);
        announced.addProperty("stack_size", game.getStack().size());
        announced.addProperty("mana_value", card.getCMC());
        announced.addProperty("tapped_islands", a.getCardsIn(ZoneType.Battlefield).stream()
                .filter(c -> c.getName().equals("Island") && c.isTapped()).count());
        if (name.equals("target-departs")) {
            cast(game, b, BOLT, target);
            resolve(game);
            assertEquals(game.getStack().peekAbility().getHostCard(), card);
        }
        int physical = targetCard.getId();
        long timestamp = targetCard.getGameTimestamp();
        resolve(game);
        var resolved = snapshot(game, a, b, targetCard.getName());
        if (name.equals("return-spell") || name.equals("return-owned")) {
            Player owner = name.equals("return-owned") ? a : b;
            var returned = find(owner, targetCard.getName(), ZoneType.Hand);
            assertSame(returned.getOwner(), owner);
            assertEquals(returned.getId(), physical);
            assertNotEquals(returned.getGameTimestamp(), timestamp);
        }
        if (original != null) {
            assertEquals(game.getStack().size(), 1);
            assertEquals(game.getStack().peekAbility().getHostCard().getId(), original.getHostCard().getId());
            assertTrue(b.getCardsIn(ZoneType.Hand).isEmpty());
            resolve(game);
        }
        assertTrue(game.getStack().isEmpty());
        var result = new JsonObject();
        result.add("announced", announced);
        result.add("resolved", resolved);
        result.add("settled", snapshot(game, a, b, targetCard.getName()));
        return result;
    }

    private static JsonObject land(Game game, Player a, Player b, String name) {
        var result = new JsonObject();
        result.add("choice", JsonNull.INSTANCE);
        a.dangerouslySetController(new PlayerControllerAi(game, a, a.getLobbyPlayer()) {
            @Override
            public boolean payCostToPreventEffect(Cost cost, SpellAbility ability, boolean alreadyPaid,
                                                  FCollectionView<Player> allPayers) {
                assertFalse(alreadyPaid);
                assertEquals(ability.getHostCard().getName(), BACK);
                assertEquals(allPayers.size(), 1);
                var payLife = (CostPayLife) cost.getCostParts().get(0);
                int amount = payLife.getAbilityAmount(ability);
                assertEquals(amount, 3);
                if (!payLife.canPay(ability, a, true)) {
                    assertEquals(name, "land-unaffordable");
                    return false;
                }
                var choice = new JsonObject();
                choice.addProperty("amount", amount);
                choice.addProperty("life_before", a.getLife());
                choice.addProperty("stack_size", game.getStack().size());
                result.add("choice", choice);
                return name.equals("land-pay")
                        && new CostPayment(cost, ability).payComputerCosts(new AiCostDecision(a, ability, true));
            }
        });
        var hand = find(a, FRONT, ZoneType.Hand);
        assertTrue(hand.isInstant());
        assertEquals(hand.getCMC(), 3);
        var land = new LandAbility(hand, hand.getAlternateState());
        land.setActivatingPlayer(b);
        game.getPhaseHandler().setPriority(b);
        assertFalse(land.canPlay());
        land.setActivatingPlayer(a);
        game.getPhaseHandler().setPriority(a);
        assertTrue(land.canPlay());
        long before = hand.getGameTimestamp();
        land.resolve();
        settle(game);

        var entered = find(a, BACK, ZoneType.Battlefield);
        assertEquals(entered.getId(), hand.getId());
        assertNotEquals(entered.getGameTimestamp(), before);
        assertTrue(entered.isLand() && entered.isColorless());
        assertEquals(entered.getCMC(), 0);
        assertEquals(a.getLandsPlayedThisTurn(), 1);
        assertTrue(game.getStack().isEmpty());
        var other = find(a, "Island", ZoneType.Hand);
        assertFalse(a.canPlayLand(other, false, null));
        var state = new JsonObject();
        state.addProperty("name", entered.getName());
        state.addProperty("life", a.getLife());
        state.addProperty("mana_value", entered.getCMC());
        state.addProperty("tapped", entered.isTapped());
        state.addProperty("land_plays", a.getLandsPlayedThisTurn());
        state.addProperty("stack_size", game.getStack().size());
        if (entered.isTapped()) {
            state.add("mana", JsonNull.INSTANCE);
        } else {
            var ability = entered.getManaAbilities().stream().findFirst().orElseThrow().copy(a);
            assertTrue(ability.canPlay());
            assertTrue(ComputerUtil.playNoStack(a, ability, game, false));
            boolean red = a.getManaPool().getAmountOfColor(MagicColor.RED) == 1;
            if (!red) assertEquals(a.getManaPool().getAmountOfColor(MagicColor.BLUE), 1);
            state.addProperty("mana", red ? "Red" : "Blue");
        }
        result.add("entered", state);
        return result;
    }
}
