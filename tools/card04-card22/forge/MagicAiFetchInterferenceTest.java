package forge.ai.simulation;

import com.google.gson.JsonObject;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardCollectionView;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.player.PlayerActionConfirmMode;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import forge.util.MyRandom;
import magicai.cantrip.FetchInterferenceFixture;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Random;

import static org.testng.Assert.*;

public class MagicAiFetchInterferenceTest extends AITest {
    @DataProvider
    public Object[][] cases() throws Exception {
        return FetchInterferenceFixture.read().stream().map(input -> new Object[] {input}).toArray(Object[][]::new);
    }

    private static List<String> names(CardCollectionView cards) {
        return cards.stream().map(Card::getName).toList();
    }

    private static Card named(CardCollectionView cards, String name) {
        var matches = cards.stream().filter(card -> card.getName().equals(name)).toList();
        assertEquals(matches.size(), 1, name + " in " + names(cards));
        return matches.get(0);
    }

    private static JsonObject state(Player one, Player two) {
        return FetchInterferenceFixture.state(one.getLife(), two.getLife(),
                names(one.getCardsIn(ZoneType.Hand)).stream().sorted().toList(),
                names(one.getCardsIn(ZoneType.Library)),
                one.getCardsIn(ZoneType.Battlefield).stream()
                        .map(card -> card.getName() + "|" + card.isTapped()).sorted().toList(),
                names(one.getCardsIn(ZoneType.Graveyard)).stream().sorted().toList());
    }

    private static void point(FetchInterferenceFixture fixture, String boundary, Game game, Player one, Player two,
            List<String> expectedStack) {
        var actual = new ArrayList<String>();
        game.getStack().reverseIterator().forEachRemaining(item -> {
            var ability = item.getSpellAbility();
            assertSame(ability.getActivatingPlayer(), one);
            actual.add(ability.getHostCard().getName());
        });
        assertEquals(actual, expectedStack);
        fixture.point(boundary, state(one, two), actual);
    }

    private static void activate(Player player, SpellAbility ability) {
        ability.setActivatingPlayer(player);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability, playing -> {}));
    }

    @Test(dataProvider = "cases")
    public void castAndFetch(FetchInterferenceFixture fixture) throws Exception {
        Game game = initAndCreateGame();
        Player one = game.getPlayers().get(0);
        Player two = game.getPlayers().get(1);
        one.setLife(20, null);
        two.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, one);
        Card island = addCardToZone(fixture.manaSource, one, ZoneType.Battlefield);
        Card fetch = addCardToZone(fixture.fetch, one, ZoneType.Battlefield);
        Card spell = addCardToZone(fixture.spell, one, ZoneType.Hand);
        for (String card : fixture.hand) addCardToZone(card, one, ZoneType.Hand);
        for (String card : fixture.library) addCardToZone(card, one, ZoneType.Library);
        addCardToZone(fixture.opponentHand, two, ZoneType.Hand);
        addCardToZone(fixture.opponentLibrary, two, ZoneType.Library);
        assertEquals(names(one.getCardsIn(ZoneType.Library)), fixture.library);
        Random originalRandom = MyRandom.getRandom();
        var controller = new PlayerControllerAi(game, one, one.getLobbyPlayer()) {
            private int selected;
            private String shuffling;
            private int[] tape;
            private boolean confirmedDecline;

            private void startShuffle(String boundary, int size, int[] outcomes) {
                assertNull(shuffling);
                shuffling = boundary;
                tape = outcomes;
                MyRandom.setRandom(new Random(fixture.shuffleSeed(size, outcomes)));
            }

            @Override
            public Card chooseSingleCardForZoneChange(ZoneType destination, List<ZoneType> origin,
                    SpellAbility ability, CardCollection cards, DelayedReveal reveal, String prompt,
                    boolean optional, Player decider) {
                assertSame(decider, one);
                assertSame(ability.getActivatingPlayer(), one);
                var offered = names(cards).stream().sorted().toList();
                if (ability.getHostCard().getName().equals(fixture.fetch)) {
                    assertEquals(origin, List.of(ZoneType.Library));
                    assertEquals(destination, ZoneType.Battlefield);
                    Card choice = fixture.selectLand == null ? null : named(cards, fixture.selectLand);
                    fixture.search(state(one, two), offered, choice == null ? null : choice.getName());
                    int size = one.getCardsIn(ZoneType.Library).size() - (choice == null ? 0 : 1);
                    startShuffle("fetch_shuffle", size, fixture.fetchTape);
                    return choice;
                }
                assertEquals(ability.getHostCard().getName(), "Brainstorm");
                assertEquals(origin, List.of(ZoneType.Hand));
                assertEquals(destination, ZoneType.Library);
                if (selected == 0) fixture.window("put_back", state(one, two), offered);
                return named(cards, fixture.putBack.get(selected++));
            }

            @Override
            public CardCollectionView orderMoveToZoneList(CardCollectionView cards, ZoneType destination,
                    SpellAbility ability) {
                assertSame(ability.getActivatingPlayer(), one);
                assertEquals(destination, ZoneType.Library);
                List<String> order = fixture.putBack;
                if (ability.getHostCard().getName().equals("Ponder")) {
                    fixture.window("ponder_order", state(one, two), names(cards));
                    order = fixture.order;
                } else {
                    assertEquals(ability.getHostCard().getName(), "Brainstorm");
                    assertEquals(selected, 2);
                }
                CardCollection ordered = new CardCollection();
                for (String name : FetchInterferenceFixture.reversed(order)) ordered.add(named(cards, name));
                assertEquals(ordered.size(), cards.size());
                return ordered;
            }

            @Override
            public boolean confirmAction(SpellAbility ability, PlayerActionConfirmMode mode, String message,
                    List<String> options, Card shown, Map<String, Object> params) {
                assertSame(ability.getActivatingPlayer(), one);
                if (ability.getHostCard().getName().equals(fixture.fetch)) {
                    assertEquals(mode, PlayerActionConfirmMode.ChangeZoneGeneral);
                    assertTrue(fixture.has("search"));
                    assertNull(fixture.selectLand);
                    assertFalse(confirmedDecline);
                    confirmedDecline = true;
                    return true;
                }
                assertEquals(ability.getHostCard().getName(), "Ponder");
                fixture.shuffleChoice(state(one, two), fixture.ponderShuffle);
                if (fixture.ponderShuffle) {
                    startShuffle("ponder_shuffle", one.getCardsIn(ZoneType.Library).size(), fixture.ponderTape);
                }
                return fixture.ponderShuffle;
            }

            @Override
            public CardCollectionView cheatShuffle(CardCollectionView cards) {
                assertNotNull(shuffling);
                assertEquals(MyRandom.callCount(), (long) tape.length);
                fixture.shuffled(shuffling, names(one.getCardsIn(ZoneType.Library)), names(cards), tape);
                shuffling = null;
                MyRandom.setRandom(originalRandom);
                return cards;
            }
        };
        one.dangerouslySetController(controller);

        SpellAbility mana = island.getManaAbilities().get(0);
        mana.setActivatingPlayer(one);
        assertTrue(ComputerUtil.playNoStack(one, mana, game, false));
        SpellAbility ability = fetch.getSpellAbilities().stream()
                .filter(a -> a.getApi() == ApiType.ChangeZone).findFirst().orElseThrow();
        activate(one, spell.getFirstSpellAbility());
        point(fixture, "cast", game, one, two, List.of(fixture.spell));
        try {
            if (!fixture.fetchInResponse) {
                game.getStack().resolveStack();
                point(fixture, "cantrip_done", game, one, two, List.of());
            }
            activate(one, ability);
            point(fixture, "activation", game, one, two,
                    fixture.fetchInResponse ? List.of(fixture.spell, fixture.fetch) : List.of(fixture.fetch));
            game.getStack().resolveStack();
            point(fixture, "fetch_done", game, one, two,
                    fixture.fetchInResponse ? List.of(fixture.spell) : List.of());
            if (fixture.fetchInResponse) {
                game.getStack().resolveStack();
                point(fixture, "cantrip_done", game, one, two, List.of());
            }
        } finally {
            MyRandom.setRandom(originalRandom);
        }

        assertEquals(one.getLife(), 19);
        assertEquals(two.getLife(), 20);
        assertEquals(names(two.getCardsIn(ZoneType.Hand)), List.of(fixture.opponentHand));
        assertEquals(names(two.getCardsIn(ZoneType.Library)), List.of(fixture.opponentLibrary));
        assertTrue(two.getCardsIn(ZoneType.Graveyard).isEmpty());
        assertTrue(two.getCardsIn(ZoneType.Battlefield).isEmpty());
        assertEquals(controller.confirmedDecline, fixture.selectLand == null);
        assertTrue(fixture.has("fetch_shuffle"));
        assertEquals(fixture.has("ponder_shuffle"), fixture.ponderShuffle);
        assertFalse(game.isGameOver());
        fixture.write();
    }
}
