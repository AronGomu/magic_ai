package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.ComputerUtilCost;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.GameActionUtil;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardCollectionView;
import forge.game.card.CardLists;
import forge.game.card.CardPredicates;
import forge.game.card.CounterEnumType;
import forge.game.cost.CostSacrifice;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Map;

import static org.testng.Assert.*;

/** Casts the unchanged printed card and captures the engine's non-target choice. */
public class MagicAiFlareOfMaliceTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.flare.";
    private static final String FLARE = "Flare of Malice";
    private static final String HOGAAK = "Hogaak, Arisen Necropolis";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(window -> {
                    for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {window.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    private static String name(Card card) {
        return card.isToken() && !card.getName().endsWith(" Token")
                ? card.getName() + " Token" : card.getName();
    }

    private static JsonObject board(Game game, Player caster, Player opponent) {
        var result = new JsonObject();
        for (var zone : List.of(ZoneType.Battlefield, ZoneType.Graveyard, ZoneType.Exile)) {
            result.add(zone.name().toLowerCase(Locale.ROOT), JSON.toJsonTree(
                    List.of(caster, opponent).stream().map(player -> game.getCardsIn(zone).stream()
                            .filter(card -> card.getOwner() == player)
                            .map(MagicAiFlareOfMaliceTest::name).sorted().toList()).toList()));
        }
        result.addProperty("stack_size", game.getStack().size());
        return result;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private void addPermanents(JsonObject window, String key, Player player) {
        window.getAsJsonArray(key).forEach(entry -> {
            var card = entry.getAsString().equals("Fish Token") ? addToken("u_1_1_fish", player)
                    : addCard(entry.getAsString(), player);
            if (card.getType().isPlaneswalker()) {
                card.setCounters(CounterEnumType.LOYALTY, Integer.parseInt(card.getBaseLoyalty()));
            }
        });
    }

    @Test(dataProvider = "windows")
    public void flareOfMalice(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        var active = window.has("off_turn") && window.get("off_turn").getAsBoolean() ? opponent : caster;
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, active);
        var result = new JsonObject();
        result.add("cast", JsonNull.INSTANCE);
        result.add("decision", JsonNull.INSTANCE);
        var sacrificed = new ArrayList<Card>();
        opponent.dangerouslySetController(new PlayerControllerAi(game, opponent, opponent.getLobbyPlayer()) {
            @Override public CardCollectionView chooseCardsForEffect(CardCollectionView candidates,
                    SpellAbility source, String title, int min, int max, boolean optional, Map<String, Object> params) {
                if (!source.getHostCard().getName().equals(FLARE)) {
                    return super.chooseCardsForEffect(candidates, source, title, min, max, optional, params);
                }
                assertSame(source.getActivatingPlayer(), caster);
                assertFalse(source.usesTargeting());
                assertEquals(min, 1);
                assertEquals(max, 1);
                assertFalse(optional);
                assertTrue(candidates.stream().allMatch(card -> card.getController() == opponent));
                var names = candidates.stream().map(MagicAiFlareOfMaliceTest::name).sorted().toList();
                assertEquals(JSON.toJsonTree(names), window.get("candidates"));
                if (names.isEmpty()) {
                    assertFalse(window.has("sacrifice"));
                    System.out.println("Empty native choice callback: " + window.get("name") + ", seat " + seat);
                    return CardCollection.EMPTY;
                }
                assertTrue(result.get("decision").isJsonNull());
                var choice = candidates.stream().filter(card -> name(card).equals(window.get("sacrifice").getAsString()))
                        .findFirst().orElseThrow();
                sacrificed.add(choice);
                var decision = new JsonObject();
                decision.addProperty("chooser", "opponent");
                decision.add("candidates", JSON.toJsonTree(names));
                decision.addProperty("selected", name(choice));
                decision.addProperty("mana_value", choice.getCMC());
                result.add("decision", decision);
                return new CardCollection(choice);
            }
        });

        var hand = addCardToZone(FLARE, caster, ZoneType.Hand);
        addCardToZone("Ponder", opponent, ZoneType.Hand);
        addCardToZone("Swamp", caster, ZoneType.Library);
        addCardToZone("Island", opponent, ZoneType.Library);
        addPermanents(window, "caster_battlefield", caster);
        addPermanents(window, "opponent_battlefield", opponent);
        var response = window.has("response") ? window.get("response").getAsString() : "";
        var counter = response.equals("Counterspell") ? addCardToZone(response, opponent, ZoneType.Hand) : null;
        settle(game);
        game.getPhaseHandler().setPriority(caster);
        var printed = hand.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        assertTrue(hand.getType().isInstant() && hand.isBlack());
        assertFalse(printed.usesTargeting());

        var alternatives = GameActionUtil.getAlternativeCosts(printed, caster, true).stream()
                .filter(sa -> sa.getPayCosts().getCostPartByType(CostSacrifice.class) != null)
                .filter(sa -> sa.canPlay() && ComputerUtilCost.canPayCost(sa, caster, false)).toList();
        assertTrue(alternatives.size() <= 1);
        var alternative = alternatives.stream().findFirst().orElse(null);
        List<Card> payers = new ArrayList<>();
        if (alternative != null) {
            var cost = alternative.getPayCosts().getCostPartByType(CostSacrifice.class);
            var candidates = CardLists.getValidCards(caster.getCardsIn(ZoneType.Battlefield),
                    cost.getType().split(";"), caster, hand, alternative);
            payers.addAll(CardLists.filter(candidates, CardPredicates.canBeSacrificedBy(alternative, false)));
        }
        var initial = new JsonObject();
        initial.addProperty("mana_value", hand.getCMC());
        var payersJson = JSON.toJsonTree(payers.stream().map(MagicAiFlareOfMaliceTest::name).sorted().toList());
        assertEquals(payersJson, window.get("cost_candidates"));
        initial.add("cost_candidates", payersJson);
        initial.add("public", board(game, caster, opponent));
        result.add("initial", initial);

        var payment = window.get("payment").getAsString();
        if (payment.equals("blocked")) {
            assertNull(alternative);
            assertFalse(printed.canPlay() && ComputerUtilCost.canPayCost(printed, caster, false));
            assertTrue(hand.isInZone(ZoneType.Hand));
        } else {
            boolean paidBySacrifice = payment.equals("sacrifice");
            var spell = paidBySacrifice ? alternative : printed;
            assertNotNull(spell);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, spell, sa -> assertFalse(sa.usesTargeting())));
            settle(game);
            var stacked = game.getStack().peekAbility();
            assertSame(stacked.getActivatingPlayer(), caster);
            assertEquals(stacked.getHostCard().getId(), hand.getId());
            assertNotSame(stacked.getHostCard(), hand);
            assertTrue(stacked.getHostCard().isInZone(ZoneType.Stack));
            long stackStamp = stacked.getHostCard().getGameTimestamp();
            assertTrue(result.get("decision").isJsonNull());
            assertEquals(stacked.getPayingMana().size(), paidBySacrifice ? 0 : 4);
            var casterDestination = game.getCardsIn(ZoneType.Battlefield).stream()
                    .anyMatch(card -> card.getController() == opponent && card.getName().equals("Dauthi Voidwalker"))
                    ? ZoneType.Exile : ZoneType.Graveyard;
            for (var payer : payers) {
                var current = game.getCardState(payer);
                assertTrue(current.isInZone(paidBySacrifice ? casterDestination : ZoneType.Battlefield));
                if (paidBySacrifice) assertNotEquals(current.getGameTimestamp(), payer.getGameTimestamp());
            }
            var cast = new JsonObject();
            cast.addProperty("mana_value", stacked.getHostCard().getCMC());
            cast.addProperty("mana_paid", stacked.getPayingMana().size());
            cast.addProperty("payment", payment);
            cast.addProperty("targets", stacked.getTargets().size());
            cast.add("public", board(game, caster, opponent));
            result.add("cast", cast);

            if (counter != null) {
                game.getPhaseHandler().setPriority(opponent);
                var answer = counter.getFirstSpellAbility();
                answer.setActivatingPlayer(opponent);
                assertTrue(ComputerUtil.handlePlayingSpellAbility(opponent, answer, sa -> sa.getTargets().add(stacked)));
                assertEquals(game.getStack().size(), 2);
            } else if (response.equals("Karakas")) {
                game.getPhaseHandler().setPriority(opponent);
                var karakas = opponent.getCardsIn(ZoneType.Battlefield).stream()
                        .filter(card -> card.getName().equals("Karakas")).findFirst().orElseThrow();
                var hogaak = opponent.getCardsIn(ZoneType.Battlefield).stream()
                        .filter(card -> card.getName().equals(HOGAAK)).findFirst().orElseThrow();
                var answer = karakas.getSpellAbilities().stream().filter(SpellAbility::usesTargeting)
                        .findFirst().orElseThrow();
                answer.setActivatingPlayer(opponent);
                assertTrue(ComputerUtil.handlePlayingSpellAbility(opponent, answer, sa -> sa.getTargets().add(hogaak)));
                assertEquals(game.getStack().size(), 2);
                game.getStack().resolveStack();
                settle(game);
                assertTrue(game.getCardState(hogaak).isInZone(ZoneType.Hand));
                assertTrue(result.get("decision").isJsonNull());
            }
            game.getStack().resolveStack();
            settle(game);
            assertTrue(game.getStack().isEmpty());
            assertEquals(sacrificed.size(), window.has("sacrifice") ? 1 : 0);
            for (var card : sacrificed) {
                assertFalse(game.getCardsIn(ZoneType.Battlefield).contains(card));
                if (!card.isToken()) {
                    var moved = game.getCardState(card);
                    assertTrue(moved.isInZone(ZoneType.Graveyard));
                    assertNotEquals(moved.getGameTimestamp(), card.getGameTimestamp());
                } else {
                    assertFalse(game.getCardsIn(ZoneType.Graveyard).contains(card));
                }
            }
            var resolved = game.getCardState(hand);
            assertTrue(resolved.isInZone(casterDestination));
            assertNotEquals(resolved.getGameTimestamp(), stackStamp);
        }
        result.add("final", board(game, caster, opponent));
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
