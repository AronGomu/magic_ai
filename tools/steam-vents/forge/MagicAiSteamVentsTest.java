package forge.ai;

import com.google.gson.Gson;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.cost.Cost;
import forge.game.cost.CostPayLife;
import forge.game.cost.CostPayment;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.spellability.LandAbility;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import forge.util.MyRandom;
import forge.util.collect.FCollectionView;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Random;
import java.util.stream.Stream;

import static org.testng.Assert.*;

public class MagicAiSteamVentsTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String VENTS = "Steam Vents";

    @DataProvider
    public Object[][] windows() throws Exception {
        var input = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.vents.input")))).getAsJsonObject();
        var rows = new ArrayList<Object[]>();
        for (var row : input.getAsJsonArray("windows")) {
            for (int seat : new int[]{0, 1}) rows.add(new Object[]{input, row.getAsJsonObject(), seat});
        }
        return rows.toArray(Object[][]::new);
    }

    private static List<String> names(Player player, ZoneType zone) {
        return player.getCardsIn(zone).stream().map(Card::getName).toList();
    }

    private static String manaName(SpellAbility ability) {
        return switch (ability.getManaPart().getOrigProduced()) {
            case "U" -> "Blue";
            case "R" -> "Red";
            default -> throw new AssertionError("unexpected Steam Vents mana " + ability);
        };
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    @Test(dataProvider = "windows")
    public void vents(JsonObject input, JsonObject w, int seat) throws Exception {
        var game = initAndCreateGame();
        Player a = game.getRegisteredPlayers().get(seat);
        Player b = game.getRegisteredPlayers().get(1 - seat);
        a.setLife(w.get("life").getAsInt(), null);
        b.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a);
        game.getPhaseHandler().setPriority(a);
        var secondLand = addCardToZone("Island", a, ZoneType.Hand);
        addCardToZone(VENTS, b, ZoneType.Library);
        if (w.has("blood_moon")) addCard("Blood Moon", b);
        boolean fetching = w.has("fetch");
        var result = new JsonObject();
        for (String key : List.of("activation", "search", "choice", "library", "mana_made")) {
            result.add(key, JsonNull.INSTANCE);
        }
        a.dangerouslySetController(new PlayerControllerAi(game, a, a.getLobbyPlayer()) {
            @Override
            public boolean payCostToPreventEffect(Cost cost, SpellAbility ability, boolean alreadyPaid,
                                                  FCollectionView<Player> allPayers) {
                return decideEntry(cost, ability, alreadyPaid, allPayers, a, w, result);
            }

            @Override
            public Card chooseSingleCardForZoneChange(ZoneType destination, List<ZoneType> origin,
                    SpellAbility ability, CardCollection choices, DelayedReveal reveal,
                    String prompt, boolean optional, Player decider) {
                assertSame(decider, a);
                assertEquals(origin, List.of(ZoneType.Library));
                assertEquals(destination, ZoneType.Battlefield);
                assertTrue(result.get("search").isJsonNull());
                assertTrue(choices.stream().allMatch(c -> c.getOwner() == a));
                var selected = choices.stream().filter(c -> c.getName().equals(VENTS))
                        .findFirst().orElseThrow();
                var search = new JsonObject();
                search.add("candidates", JSON.toJsonTree(choices.stream().map(Card::getName).sorted().toList()));
                search.addProperty("selected", selected.getName());
                result.add("search", search);
                return selected;
            }
        });

        Card ventCard;
        long previousTimestamp;
        if (fetching) {
            String fetch = w.get("fetch").getAsString();
            var source = addCard(fetch, a);
            var library = input.getAsJsonArray("library").asList().stream().map(e -> e.getAsString()).toList();
            var initial = library.stream().map(name -> addCardToZone(name, a, ZoneType.Library)).toList();
            assertEquals(names(a, ZoneType.Library), library);
            ventCard = initial.stream().filter(c -> VENTS.equals(c.getName())).findFirst().orElseThrow();
            previousTimestamp = ventCard.getGameTimestamp();
            var ability = source.getSpellAbilities().stream()
                    .filter(sa -> sa.getApi() == ApiType.ChangeZone).findFirst().orElseThrow();
            ability.setActivatingPlayer(a);
            assertTrue(ability.canPlay());
            assertTrue(ComputerUtil.handlePlayingSpellAbility(a, ability, playing -> {}));
            assertTrue(names(a, ZoneType.Battlefield).isEmpty());
            assertEquals(game.getStack().size(), 1);
            assertEquals(names(a, ZoneType.Graveyard), List.of(fetch));
            var activation = new JsonObject();
            activation.addProperty("life", a.getLife());
            activation.add("graveyard", JSON.toJsonTree(names(a, ZoneType.Graveyard)));
            activation.addProperty("library_size", a.getCardsIn(ZoneType.Library).size());
            activation.addProperty("stack_size", game.getStack().size());
            result.add("activation", activation);

            Random previous = MyRandom.getRandom();
            MyRandom.setRandom(new Random() {
                @Override public int nextInt() { return 0; }
            });
            try {
                game.getStack().resolveStack();
                assertEquals(MyRandom.callCount(), library.size() - 2L);
            } finally {
                MyRandom.setRandom(previous);
            }
            assertFalse(result.get("search").isJsonNull());
            result.add("library", JSON.toJsonTree(names(a, ZoneType.Library)));
        } else {
            ventCard = addCardToZone(VENTS, a, ZoneType.Hand);
            assertTrue(ventCard.getType().hasSubtype("Island"));
            assertTrue(ventCard.getType().hasSubtype("Mountain"));
            previousTimestamp = ventCard.getGameTimestamp();
            settle(game);
            var land = new LandAbility(ventCard, ventCard.getCurrentState());
            land.setActivatingPlayer(b);
            game.getPhaseHandler().setPriority(b);
            assertFalse(land.canPlay());
            land.setActivatingPlayer(a);
            game.getPhaseHandler().setPriority(a);
            assertTrue(land.canPlay());
            land.resolve();
        }
        settle(game);
        game.getPhaseHandler().setPriority(a);
        var entered = game.getCardState(ventCard);
        assertTrue(entered.isInZone(ZoneType.Battlefield));
        assertSame(entered.getOwner(), a);
        assertSame(entered.getController(), a);
        assertEquals(entered.getId(), ventCard.getId());
        assertNotEquals(entered.getGameTimestamp(), previousTimestamp);
        assertTrue(entered.isLand() && entered.isColorless());
        assertFalse(entered.getType().isBasicLand());
        assertTrue(game.getStack().isEmpty());
        assertEquals(a.canPlayLand(secondLand, false, null), fetching);
        var usable = entered.getManaAbilities().stream().map(sa -> sa.copy(a))
                .filter(SpellAbility::canPlay).toList();
        var state = new JsonObject();
        state.addProperty("life", a.getLife());
        state.addProperty("opponent_life", b.getLife());
        state.addProperty("name", entered.getName());
        state.addProperty("tapped", entered.isTapped());
        state.addProperty("mana_value", entered.getCMC());
        state.add("subtypes", JSON.toJsonTree(Stream.of("Island", "Mountain")
                .filter(entered.getType()::hasSubtype).toList()));
        state.add("mana_choices", JSON.toJsonTree(usable.stream().map(MagicAiSteamVentsTest::manaName)
                .distinct().sorted().toList()));
        state.addProperty("land_plays", a.getLandsPlayedThisTurn());
        state.addProperty("stack_size", game.getStack().size());
        state.addProperty("library_size", a.getCardsIn(ZoneType.Library).size());
        result.add("entered", state);
        if (w.has("mana") && !entered.isTapped()) {
            String color = w.get("mana").getAsString();
            var mana = usable.stream().filter(sa -> manaName(sa).equals(color)).findFirst().orElseThrow();
            assertTrue(ComputerUtil.playNoStack(a, mana, game, false));
            assertTrue(entered.isTapped() && game.getStack().isEmpty());
            int blue = a.getManaPool().getAmountOfColor(MagicColor.BLUE);
            int red = a.getManaPool().getAmountOfColor(MagicColor.RED);
            assertEquals(blue + red, 1);
            result.addProperty("mana_made", blue == 1 ? "Blue" : "Red");
        }
        Files.writeString(Path.of(System.getProperty("magicai.vents.output"),
                w.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), result.toString());
    }

    private static boolean decideEntry(Cost cost, SpellAbility ability, boolean alreadyPaid,
                                       FCollectionView<Player> payers, Player actor, JsonObject w,
                                       JsonObject result) {
        assertEquals(ability.getHostCard().getName(), VENTS);
        assertFalse(alreadyPaid);
        assertEquals(payers.size(), 1);
        var payLife = (CostPayLife) cost.getCostParts().get(0);
        int amount = payLife.getAbilityAmount(ability);
        assertEquals(amount, 2);
        if (!payLife.canPay(ability, actor, true)) return false;
        assertTrue(result.get("choice").isJsonNull());
        var choice = new JsonObject();
        choice.addProperty("amount", amount);
        choice.addProperty("life_before", actor.getLife());
        result.add("choice", choice);
        if (!w.has("pay") || !w.get("pay").getAsBoolean()) return false;
        assertTrue(new CostPayment(cost, ability).payComputerCosts(new AiCostDecision(actor, ability, true)));
        return true;
    }
}
