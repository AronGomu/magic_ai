package org.mage.test.magicai;

import com.google.gson.JsonObject;
import mage.abilities.Ability;
import mage.abilities.common.SimpleStaticAbility;
import mage.abilities.effects.ReplacementEffectImpl;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.CardType;
import mage.constants.Duration;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.events.GameEvent;
import mage.players.Player;
import mage.target.Target;
import mage.target.TargetCard;
import mage.util.RandomUtil;
import magicai.cantrip.CantripFixture;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;
import java.util.stream.Stream;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiCantripContinuationsTest extends CardTestPlayerBase {
    private final CantripFixture fixture;

    public MagicAiCantripContinuationsTest(CantripFixture fixture) {
        this.fixture = fixture;
    }

    @Parameterized.Parameters(name = "{0}")
    public static List<Object[]> cases() throws Exception {
        return CantripFixture.read().stream().map(input -> new Object[] {input}).collect(Collectors.toList());
    }

    private static List<String> library(Player player, Game game) {
        return player.getLibrary().getCards(game).stream().map(Card::getName).collect(Collectors.toList());
    }

    private static List<String> sortedNames(Stream<Card> cards) {
        return cards.map(Card::getName).sorted().collect(Collectors.toList());
    }

    private static JsonObject zones(Player player, Game game) {
        return CantripFixture.zones(sortedNames(player.getHand().getCards(game).stream()), library(player, game),
                sortedNames(player.getGraveyard().getCards(game).stream()),
                sortedNames(game.getExile().getCardsOwned(game, player.getId()).stream()));
    }

    private static final class OptionalExileDraw extends ReplacementEffectImpl {
        OptionalExileDraw() {
            super(Duration.WhileOnBattlefield, Outcome.Neutral);
            staticText = "If you would draw a card, you may exile your top card instead.";
        }

        private OptionalExileDraw(OptionalExileDraw other) {
            super(other);
        }

        @Override public OptionalExileDraw copy() {
            return new OptionalExileDraw(this);
        }

        @Override public boolean checksEventType(GameEvent event, Game game) {
            return event.getType() == GameEvent.EventType.DRAW_CARD;
        }

        @Override public boolean applies(GameEvent event, Ability source, Game game) {
            return source.getControllerId().equals(event.getPlayerId());
        }

        @Override public boolean replaceEvent(GameEvent event, Ability source, Game game) {
            Player player = game.getPlayer(event.getPlayerId());
            if (!player.chooseUse(Outcome.Neutral, "Exile your top card instead of drawing?", source, game)) {
                return false;
            }
            Card top = player.getLibrary().getFromTop(game);
            if (top != null) assertTrue(player.moveCardsToExile(top, source, game, true, null, null));
            return true;
        }
    }

    private final class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) {
            super(new TestComputerPlayer(name, range));
        }

        Observer(Observer other) {
            super(other);
        }

        @Override public TestPlayer copy() {
            return new Observer(this);
        }

        private void requireActor(Ability source) {
            assertEquals(playerA.getId(), getId());
            assertEquals(getId(), source.getControllerId());
        }

        @Override public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            assertEquals("Brainstorm", source.getSourceObject(game).getName());
            requireActor(source);
            assertFalse(game.hasEnded());
            List<String> cards = sortedNames(target.possibleTargets(getId(), source, game).stream().map(game::getCard));
            if (!fixture.trace.has("return")) fixture.window("return", zones(this, game), cards);
            assertTrue(super.chooseTarget(outcome, target, source, game));
            fixture.callback("brainstorm-select", cards, game.getCard(target.getFirstTarget()).getName());
            return true;
        }

        @Override public void lookAtCards(Ability source, String message, Cards cards, Game game) {
            assertEquals("Ponder", source.getSourceObject(game).getName());
            requireActor(source);
            List<UUID> top = getLibrary().getCardList().subList(0, Math.min(3, getLibrary().size()));
            assertEquals(top.size(), cards.size());
            assertTrue(cards.containsAll(top));
            List<String> window = top.stream().map(game::getCard).map(Card::getName).collect(Collectors.toList());
            fixture.callback("ponder-look", window, null);
            if (!window.isEmpty()) fixture.window("order", zones(this, game), window);
            super.lookAtCards(source, message, cards, game);
        }

        @Override public boolean choose(Outcome outcome, Cards cards, TargetCard target, Ability source, Game game) {
            assertEquals("Ponder", source.getSourceObject(game).getName());
            requireActor(source);
            assertTrue(super.choose(outcome, cards, target, source, game));
            fixture.callback("ponder-select", sortedNames(cards.getCards(game).stream()),
                    game.getCard(target.getFirstTarget()).getName());
            return true;
        }

        @Override public boolean chooseUse(Outcome outcome, String message, String detail, String yes, String no,
                Ability source, Game game) {
            requireActor(source);
            String sourceName = source.getSourceObject(game).getName();
            if (fixture.replacementSource.equals(sourceName)) {
                assertFalse(game.hasEnded());
                return fixture.nextReplacement(zones(this, game), sourceName);
            }
            assertEquals("Ponder", sourceName);
            boolean shuffle = super.chooseUse(outcome, message, detail, yes, no, source, game);
            assertEquals(fixture.shuffle, shuffle);
            fixture.shuffleChoice(zones(this, game), shuffle);
            return shuffle;
        }

        @Override public void shuffleLibrary(Ability source, Game game) {
            assertEquals("Ponder", source.getSourceObject(game).getName());
            requireActor(source);
            RandomUtil.setSeed(fixture.shuffleSeed(getLibrary().size()));
            super.shuffleLibrary(source, game);
            fixture.shuffled(library(this, game));
        }

        @Override public boolean lost(Game game) {
            assertEquals(playerA.getId(), getId());
            assertTrue(game.getStack().isEmpty());
            fixture.observe("before_loss", zones(this, game));
            return super.lost(game);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    @Test
    public void castAndResolve() throws Exception {
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, fixture.spell);
        for (String card : fixture.hand) addCard(Zone.HAND, playerA, card);
        for (String card : CantripFixture.reversed(fixture.library)) addCard(Zone.LIBRARY, playerA, card);
        addCard(Zone.HAND, playerB, fixture.opponentHand);
        addCard(Zone.LIBRARY, playerB, fixture.opponentLibrary);
        if (fixture.replacementAnswers.length > 0) {
            addCustomCardWithAbility(fixture.replacementSource, playerA,
                    new SimpleStaticAbility(new OptionalExileDraw()), null, CardType.ENCHANTMENT, "", Zone.BATTLEFIELD);
        }
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, fixture.spell);
        for (String name : CantripFixture.reversed(fixture.putBack)) addTarget(playerA, name);
        if ("Ponder".equals(fixture.spell)) {
            List<String> bottomFirst = CantripFixture.reversed(fixture.order);
            for (int i = 0; i + 1 < bottomFirst.size(); i++) setChoice(playerA, bottomFirst.get(i));
            setChoice(playerA, fixture.shuffle ? "Yes" : "No");
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Player one = currentGame.getPlayer(playerA.getId());
        Player two = currentGame.getPlayer(playerB.getId());
        assertTrue(currentGame.getStack().isEmpty());
        assertEquals(java.util.Collections.singletonList(fixture.opponentLibrary), library(two, currentGame));
        assertEquals(java.util.Collections.singletonList(fixture.opponentHand),
                sortedNames(two.getHand().getCards(currentGame).stream()));
        String outcome = two.hasWon() ? "Winner:Two" : currentGame.hasEnded() ? "Unexpected terminal" : "Active";
        fixture.finish(zones(one, currentGame), outcome);
    }
}
