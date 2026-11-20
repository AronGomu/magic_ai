package forge.ai.simulation;

import com.google.gson.JsonObject;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.CardRarity;
import forge.card.CardRules;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardCollectionView;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.player.PlayerActionConfirmMode;
import forge.game.replacement.ReplacementEffect;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import forge.item.PaperCard;
import forge.util.MyRandom;
import magicai.cantrip.CantripFixture;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.util.List;
import java.util.Map;
import java.util.Random;

import static org.testng.Assert.*;

public class MagicAiCantripContinuationsTest extends AITest {
    @DataProvider
    public Object[][] cases() throws Exception {
        return CantripFixture.read().stream().map(input -> new Object[] {input}).toArray(Object[][]::new);
    }

    private static List<String> names(CardCollectionView cards) {
        return cards.stream().map(Card::getName).toList();
    }

    private static JsonObject zones(Player player) {
        return CantripFixture.zones(player.getCardsIn(ZoneType.Hand).stream().map(Card::getName).sorted().toList(),
                names(player.getCardsIn(ZoneType.Library)),
                player.getCardsIn(ZoneType.Graveyard).stream().map(Card::getName).sorted().toList(),
                player.getCardsIn(ZoneType.Exile).stream().map(Card::getName).sorted().toList());
    }

    private static Card named(CardCollectionView cards, String name) {
        var matches = cards.stream().filter(card -> card.getName().equals(name)).toList();
        assertEquals(matches.size(), 1, name + " in " + names(cards));
        return matches.get(0);
    }

    private static void addBlindArchive(Player owner, String name) {
        var rules = new CardRules.Reader();
        String text = "If you would draw a card, you may exile your top card instead.";
        List.of("Name:" + name, "ManaCost:0", "Types:Enchantment",
                "R:Event$ Draw | ActiveZones$ Battlefield | ValidPlayer$ You | Optional$ True"
                        + " | ReplaceWith$ ExileTop | Description$ " + text,
                "SVar:ExileTop:DB$ Dig | Defined$ ReplacedPlayer | DigNum$ 1 | ChangeNum$ All"
                        + " | DestinationZone$ Exile | NoReveal$ True",
                "Oracle:" + text)
                .forEach(rules::parseLine);
        Card card = Card.fromPaperCard(new PaperCard(rules.getCard(), "BFZ", CardRarity.Common), owner);
        card.setGameTimestamp(owner.getGame().getNextTimestamp());
        owner.getZone(ZoneType.Battlefield).add(card);
    }

    @Test(dataProvider = "cases")
    public void castAndResolve(CantripFixture fixture) throws Exception {
        Game game = initAndCreateGame();
        Player one = game.getPlayers().get(0);
        Player two = game.getPlayers().get(1);
        one.setLife(20, null);
        two.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, one);
        Card island = addCardToZone("Island", one, ZoneType.Battlefield);
        Card cast = addCardToZone(fixture.spell, one, ZoneType.Hand);
        for (String card : fixture.hand) addCardToZone(card, one, ZoneType.Hand);
        for (String card : fixture.library) addCardToZone(card, one, ZoneType.Library);
        addCardToZone(fixture.opponentHand, two, ZoneType.Hand);
        addCardToZone(fixture.opponentLibrary, two, ZoneType.Library);
        if (fixture.replacementAnswers.length > 0) addBlindArchive(one, fixture.replacementSource);
        assertEquals(names(one.getCardsIn(ZoneType.Library)), fixture.library);
        JsonObject otherZones = zones(two);

        Random originalRandom = MyRandom.getRandom();
        one.dangerouslySetController(new PlayerControllerAi(game, one, one.getLobbyPlayer()) {
            private int selected;

            @Override
            public Card chooseSingleCardForZoneChange(ZoneType destination, List<ZoneType> origin,
                    SpellAbility ability, CardCollection cards, DelayedReveal reveal, String prompt,
                    boolean optional, Player decider) {
                assertSame(decider, one);
                assertSame(ability.getActivatingPlayer(), one);
                assertEquals(ability.getHostCard().getName(), "Brainstorm");
                assertEquals(origin, List.of(ZoneType.Hand));
                assertEquals(destination, ZoneType.Library);
                assertFalse(optional);
                assertFalse(game.isGameOver());
                assertNull(reveal);
                if (cards.isEmpty()) {
                    fixture.callback("brainstorm-select", List.of(), null);
                    return null;
                }
                List<String> offered = cards.stream().map(Card::getName).sorted().toList();
                if (selected == 0) fixture.window("return", zones(one), offered);
                Card chosen = named(cards, fixture.putBack.get(selected++));
                fixture.callback("brainstorm-select", offered, chosen.getName());
                return chosen;
            }

            @Override
            public CardCollectionView orderMoveToZoneList(CardCollectionView cards, ZoneType destination,
                    SpellAbility ability) {
                assertEquals(destination, ZoneType.Library);
                assertSame(ability.getActivatingPlayer(), one);
                assertFalse(game.isGameOver());
                List<String> requested;
                if ("Brainstorm".equals(ability.getHostCard().getName())) {
                    fixture.callback("brainstorm-order", names(cards), null);
                    if (!cards.isEmpty() && !fixture.trace.has("return")) {
                        // Auto-selected cards must be the entire hand.
                        List<String> all = one.getCardsIn(ZoneType.Hand).stream().map(Card::getName).sorted().toList();
                        List<String> autoSelected = cards.stream().map(Card::getName).sorted().toList();
                        assertEquals(autoSelected, all);
                        fixture.window("return", zones(one), autoSelected);
                    }
                    requested = fixture.putBack;
                } else {
                    assertEquals(ability.getHostCard().getName(), "Ponder");
                    fixture.callback("ponder-order", names(cards), null);
                    if (!cards.isEmpty()) fixture.window("order", zones(one), names(cards));
                    requested = fixture.order;
                }
                CardCollection ordered = new CardCollection();
                for (String name : CantripFixture.reversed(requested)) ordered.add(named(cards, name));
                assertEquals(ordered.size(), cards.size());
                return ordered;
            }

            @Override
            public boolean confirmAction(SpellAbility ability, PlayerActionConfirmMode mode, String message,
                    List<String> options, Card shown, Map<String, Object> params) {
                assertEquals(ability.getHostCard().getName(), "Ponder");
                assertSame(ability.getActivatingPlayer(), one);
                fixture.shuffleChoice(zones(one), fixture.shuffle);
                if (fixture.shuffle) {
                    MyRandom.setRandom(new Random(fixture.shuffleSeed(one.getCardsIn(ZoneType.Library).size())));
                }
                return fixture.shuffle;
            }

            @Override
            public CardCollectionView cheatShuffle(CardCollectionView cards) {
                assertEquals(MyRandom.callCount(), (long) fixture.tape.length);
                fixture.shuffled(names(cards));
                MyRandom.setRandom(originalRandom);
                return cards; // Preserve the actual native shuffle.
            }

            @Override
            public boolean confirmReplacementEffect(ReplacementEffect replacement, SpellAbility ability,
                    GameEntity affected, String question) {
                assertSame(affected, one);
                assertFalse(game.isGameOver());
                return fixture.nextReplacement(zones(one), replacement.getHostCard().getName());
            }
        });

        SpellAbility mana = island.getManaAbilities().get(0);
        mana.setActivatingPlayer(one);
        assertTrue(ComputerUtil.playNoStack(one, mana, game, false));
        SpellAbility spell = cast.getFirstSpellAbility();
        spell.setActivatingPlayer(one);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(one, spell, playing -> {}));
        assertEquals(game.getStack().size(), 1);
        try {
            game.getStack().resolveStack();
        } finally {
            MyRandom.setRandom(originalRandom);
        }
        assertTrue(game.getStack().isEmpty());
        assertFalse(game.isGameOver());
        JsonObject afterResolution = zones(one);
        game.getAction().checkStateEffects(false);
        if (game.isGameOver()) fixture.observe("before_loss", afterResolution);
        assertEquals(zones(two), otherZones);
        String outcome = two.hasWon() ? "Winner:Two" : game.isGameOver() ? "Unexpected terminal" : "Active";
        fixture.finish(zones(one), outcome);
    }
}
