package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.GameActionUtil;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardLists;
import forge.game.cost.CostReturn;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import forge.util.MyRandom;
import org.apache.commons.lang3.tuple.ImmutablePair;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Random;
import java.util.stream.Collectors;

import static org.testng.Assert.*;

public class MagicAiLandSubtypeSettingTest extends AITest {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().create();
    private static final String URBORG = "Urborg, Tomb of Yawgmoth";
    private static final String MOON = "Blood Moon";
    private static final String CLAIM = "Nature's Claim";
    private static final String FALLS = "Thundering Falls";
    private static final String VOLCANIC = "Volcanic Island";

    private final class Scenario {
        final Game game = initAndCreateGame();
        final Player one = game.getPlayers().get(0);
        final Player two = game.getPlayers().get(1);
        final JsonObject result = new JsonObject();

        Scenario() {
            one.setLife(20, null);
            two.setLife(20, null);
            game.getPhaseHandler().devModeSet(PhaseType.MAIN1, one);
        }

        Card land(String name) { return addCard(name, one); }

        SpellAbility spell(String name) {
            var ability = addCardToZone(name, one, ZoneType.Hand).getFirstSpellAbility();
            ability.setActivatingPlayer(one);
            return ability;
        }

        void putOnStack(SpellAbility ability, Card target) {
            assertTrue(ability.canPlay(), ability.toString());
            assertTrue(ComputerUtil.handlePlayingSpellAbility(one, ability, playing -> {
                if (target != null) {
                    assertTrue(playing.canTarget(target));
                    playing.resetTargets();
                    playing.getTargets().add(target);
                }
            }), ability.toString());
        }

        void tap(Card land, String color) {
            var ability = land.getManaAbilities().stream().filter(a -> a.canProduce(color)).findFirst().orElseThrow();
            ability.setActivatingPlayer(one);
            assertTrue(ComputerUtil.playNoStack(one, ability, game, false));
        }

        void cast(String name, Card target) {
            putOnStack(spell(name), target);
            GameSimulator.resolveStack(game, two);
            assertEquals(game.getStack().size(), 0);
        }

        void update() {
            game.getAction().checkStateEffects(false, new HashSet<>());
            game.getStack().addAllTriggeredAbilitiesToStack();
        }

        void row(String key, Object... values) {
            assertFalse(result.has(key), key);
            result.add(key, JSON.toJsonTree(Arrays.asList(values)));
        }

        void lands(String key, Card... cards) {
            row(key, Arrays.stream(cards).map(MagicAiLandSubtypeSettingTest::project).toArray());
        }

        Card find(Player player, ZoneType zone, String name) {
            return player.getCardsIn(zone).stream().filter(c -> c.getName().equals(name)).findFirst().orElseThrow();
        }

        void daze(String key, Card daze) {
            var alternatives = GameActionUtil.getAlternativeCosts(daze.getFirstSpellAbility(), one, true);
            assertEquals(alternatives.size(), 1);
            var alternate = alternatives.get(0);
            alternate.setActivatingPlayer(one);
            var cost = alternate.getPayCosts().getCostParts().stream().filter(CostReturn.class::isInstance)
                    .map(CostReturn.class::cast).findFirst().orElseThrow();
            var candidates = CardLists.getValidCards(one.getCardsIn(ZoneType.Battlefield),
                    cost.getType().split(";"), one, daze, alternate);
            assertEquals(candidates.size(), cost.getMaxAmountX(alternate, one, false).intValue());
            row(key, candidates.stream().map(Card::getName).sorted().toArray());
        }

        void save(String name) throws Exception {
            Files.writeString(Path.of(System.getProperty("magicai.output"), name + ".json"), JSON.toJson(result));
        }
    }

    private static String project(Card card) {
        if (!card.isLand()) return "not-land";
        String types = card.getType().getLandTypes().stream().sorted().collect(Collectors.joining(","));
        String mana = "BCGRUW".chars().mapToObj(c -> String.valueOf((char) c))
                .filter(color -> card.getManaAbilities().stream().anyMatch(ability -> ability.canProduce(color)))
                .collect(Collectors.joining());
        String text = card.getType().isBasic() ? "basic"
                : card.getSpellAbilities().stream().anyMatch(ability -> ability.getApi() == ApiType.Destroy) ? "destroy"
                : card.getSpellAbilities().stream().anyMatch(ability -> ability.getApi() == ApiType.ChangeZone) ? "fetch" : "-";
        return (types.isEmpty() ? "-" : types) + "|" + (mana.isEmpty() ? "none" : mana) + "|" + text;
    }

    @Test public void timestamps() throws Exception {
        var s = new Scenario();
        Card waste = s.land("Wasteland"), volcanic = s.land(VOLCANIC), island = s.land("Island"), mountain = s.land("Mountain");
        Card[] probe = {waste, volcanic, island, mountain};
        addCards("Forest", 6, s.one);
        addCards("Wastes", 4, s.one);
        addCardToZone("Island", s.one, ZoneType.Library);
        Card daze = addCardToZone("Daze", s.one, ZoneType.Hand);
        s.update();
        s.lands("initial", probe);
        s.cast("Lush Growth", waste);
        s.lands("multi_set", probe);
        s.cast(MOON, null);
        s.lands("later_global", probe);
        s.daze("daze_during_global", daze);
        s.cast("Spreading Seas", waste);
        s.lands("later_targeted", probe);
        s.daze("daze_after_targeted", daze);
        s.cast("Prismatic Omen", null);
        s.lands("later_add", probe);
        for (var step : List.of(List.of("Prismatic Omen", "without_add"), List.of("Spreading Seas", "without_targeted"),
                List.of(MOON, "without_global"), List.of("Lush Growth", "restored"))) {
            s.cast(CLAIM, s.find(s.one, ZoneType.Battlefield, step.get(0)));
            s.lands(step.get(1), probe);
        }
        s.daze("daze_restored", daze);
        s.save("timestamps");
    }

    @Test public void dependency() throws Exception {
        var s = new Scenario();
        Card urborg = s.land(URBORG), island = s.land("Island"), ring = s.land("Sol Ring");
        addCards("Forest", 3, s.one);
        addCards("Wastes", 5, s.one);
        s.land("Mountain");
        s.update();
        s.lands("older_source", urborg, island, ring);
        s.cast(MOON, null);
        s.lands("source_suppressed", urborg, island, ring);
        s.cast("Song of the Dryads", ring);
        s.lands("new_land_in_set", urborg, island, s.find(s.one, ZoneType.Battlefield, "Sol Ring"));
        s.cast(CLAIM, s.find(s.one, ZoneType.Battlefield, MOON));
        s.lands("restored", urborg, island, s.find(s.one, ZoneType.Battlefield, "Sol Ring"));
        s.save("dependency");
    }

    @Test public void consumers() throws Exception {
        var s = new Scenario();
        var fixture = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.fixture")))).getAsJsonObject();
        String selected = fixture.get("search_choice").getAsString();
        int[] surveilCalls = {0};
        s.one.dangerouslySetController(new PlayerControllerAi(s.game, s.one, s.one.getLobbyPlayer()) {
            @Override public Card chooseSingleCardForZoneChange(ZoneType destination, List<ZoneType> origin,
                    SpellAbility ability, CardCollection choices, DelayedReveal reveal,
                    String prompt, boolean optional, Player decider) {
                assertSame(decider, s.one);
                assertEquals(destination, ZoneType.Battlefield);
                assertEquals(origin, List.of(ZoneType.Library));
                s.row("search_candidates", choices.stream().map(Card::getName).sorted().toArray());
                return choices.stream().filter(c -> c.getName().equals(selected)).findFirst().orElseThrow();
            }

            @Override public ImmutablePair<CardCollection, CardCollection> arrangeForSurveil(CardCollection top) {
                surveilCalls[0]++;
                return new ImmutablePair<>(new CardCollection(top), new CardCollection());
            }
        });
        for (var row : fixture.getAsJsonArray("search_library")) {
            addCardToZone(row.getAsString(), s.one, ZoneType.Library);
        }
        Card libraryFalls = s.find(s.one, ZoneType.Library, FALLS);
        long libraryTimestamp = libraryFalls.getGameTimestamp();
        Card fetch = s.land("Scalding Tarn"), spare = s.land("Scalding Tarn"),
                waste = s.land("Wasteland"), volcanic = s.land(VOLCANIC);
        s.land("Vedalken Orrery");
        s.land("Forest");
        var mountains = addCards("Mountain", 4, s.one);
        addCardToZone(VOLCANIC, s.two, ZoneType.Battlefield);
        s.update();

        for (Card mountain : mountains.subList(0, 3)) s.tap(mountain, "R");
        SpellAbility search = fetch.getSpellAbilities().stream()
                .filter(ability -> ability.getApi() == ApiType.ChangeZone).findFirst().orElseThrow();
        search.setActivatingPlayer(s.one);
        s.putOnStack(search, null);
        s.row("fetch_paid", s.one.getLife(), s.game.getStack().size());
        s.putOnStack(s.spell(MOON), null);
        assertEquals(s.game.getStack().size(), 2);
        s.game.getStack().resolveStack();
        s.update();
        assertEquals(s.game.getStack().size(), 1);
        s.lands("during_global", waste, spare, volcanic);

        // As in the featured-fetch adapter, count calls to the real shuffle.
        Random original = MyRandom.getRandom();
        MyRandom.setRandom(new Random() {
            @Override public int nextInt() { return 0; }
        });
        try {
            s.game.getStack().resolveStack();
            assertEquals(MyRandom.callCount(), 3L);
            s.row("shuffle_calls", 1);
        } finally {
            MyRandom.setRandom(original);
        }
        s.update();
        Card falls = s.find(s.one, ZoneType.Battlefield, FALLS);
        assertNotEquals(falls.getGameTimestamp(), libraryTimestamp);
        boolean enteredTapped = falls.isTapped();
        GameSimulator.resolveStack(s.game, s.two);
        s.row("entry", enteredTapped, surveilCalls[0] > 0);

        // The spare fetch can fund the red symbol only after subtype setting.
        s.tap(spare, "R");
        s.tap(mountains.get(3), "R");
        s.cast("Price of Progress", null);
        s.row("price_life", s.one.getLife(), s.two.getLife());
        s.cast(CLAIM, s.find(s.one, ZoneType.Battlefield, MOON));
        s.lands("restored", waste, spare, volcanic, falls);

        var destroy = waste.getSpellAbilities().stream().filter(a -> a.getApi() == ApiType.Destroy).findFirst().orElseThrow();
        destroy.setActivatingPlayer(s.one);
        s.row("wasteland_targets", s.game.getCardsIn(ZoneType.Battlefield).stream()
                .filter(destroy::canTarget).map(Card::getName).sorted().toArray());
        Card opponentLand = s.find(s.two, ZoneType.Battlefield, VOLCANIC);
        s.putOnStack(destroy, opponentLand);
        GameSimulator.resolveStack(s.game, s.two);
        s.row("resolved", s.one.getCardsIn(ZoneType.Graveyard).contains(waste),
                s.two.getCardsIn(ZoneType.Graveyard).contains(opponentLand));
        s.save("consumers");
    }
}
