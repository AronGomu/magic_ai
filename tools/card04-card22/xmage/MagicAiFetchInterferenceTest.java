package org.mage.test.magicai;

import com.google.gson.JsonObject;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.players.Player;
import mage.target.Target;
import mage.target.TargetCard;
import mage.target.common.TargetCardInLibrary;
import mage.util.RandomUtil;
import magicai.cantrip.FetchInterferenceFixture;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.util.Arrays;
import java.util.Collection;
import java.util.Collections;
import java.util.List;
import java.util.Random;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiFetchInterferenceTest extends CardTestPlayerBase {
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private final FetchInterferenceFixture fixture;

    public MagicAiFetchInterferenceTest(FetchInterferenceFixture fixture) {
        this.fixture = fixture;
    }

    @Parameterized.Parameters(name = "{0}")
    public static List<Object[]> cases() throws Exception {
        return FetchInterferenceFixture.read().stream().map(input -> new Object[] {input})
                .collect(Collectors.toList());
    }

    private static List<String> library(Player player, Game game) {
        return player.getLibrary().getCards(game).stream().map(Card::getName).collect(Collectors.toList());
    }

    private static List<String> sortedNames(Cards cards, Game game) {
        return cards.getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList());
    }

    private JsonObject state(Game game) {
        Player one = game.getPlayer(playerA.getId());
        Player two = game.getPlayer(playerB.getId());
        return FetchInterferenceFixture.state(one.getLife(), two.getLife(), sortedNames(one.getHand(), game),
                library(one, game), game.getBattlefield().getAllActivePermanents(one.getId()).stream()
                        .map(card -> card.getName() + "|" + card.isTapped()).sorted().collect(Collectors.toList()),
                sortedNames(one.getGraveyard(), game));
    }

    private void capturePriority(Game game) {
        if (game.getTurnStepType() != MAIN) return;
        Player one = game.getPlayer(playerA.getId());
        List<String> stack = game.getStack().stream().map(item -> {
            assertEquals(one.getId(), item.getControllerId());
            return game.getCard(item.getSourceId()).getName();
        }).collect(Collectors.toList());
        Collections.reverse(stack);
        if (!fixture.has("cast") && stack.equals(Collections.singletonList(fixture.spell))) {
            assertEquals(fixture.library, library(one, game));
            fixture.point("cast", state(game), stack);
        }
        List<String> activationStack = fixture.fetchInResponse
                ? Arrays.asList(fixture.spell, fixture.fetch) : Collections.singletonList(fixture.fetch);
        if (!fixture.has("activation") && stack.equals(activationStack)) {
            assertEquals(19, one.getLife());
            fixture.point("activation", state(game), stack);
        }
        List<String> afterFetch = fixture.fetchInResponse
                ? Collections.singletonList(fixture.spell) : Collections.emptyList();
        if (!fixture.has("fetch_done") && fixture.has("fetch_shuffle") && stack.equals(afterFetch)) {
            fixture.point("fetch_done", state(game), stack);
        }
        if (!fixture.has("cantrip_done") && stack.isEmpty()
                && sortedNames(one.getGraveyard(), game).contains(fixture.spell)) {
            fixture.point("cantrip_done", state(game), stack);
        }
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) {
            super(new TestComputerPlayer(name, range));
        }

        Observer(Observer other) {
            super(other);
        }

        @Override public TestPlayer copy() {
            return new Observer(this);
        }

        @Override public boolean priority(Game game) {
            capturePriority(game);
            boolean acted = super.priority(game);
            capturePriority(game);
            return acted;
        }

        private String sourceName(Ability source, Game game) {
            assertEquals(playerA.getId(), getId());
            assertEquals(getId(), source.getControllerId());
            return game.getCard(source.getSourceId()).getName();
        }

        @Override public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target, Ability source, Game game) {
            assertTrue(target.getOriginalTarget() instanceof TargetCardInLibrary);
            assertEquals(fixture.fetch, sourceName(source, game));
            Collection<UUID> ids = target.possibleTargets(getId(), source, game, cards);
            List<String> offered = ids.stream().map(id -> game.getCard(id).getName()).sorted().collect(Collectors.toList());
            if (fixture.selectLand != null) {
                UUID choice = ids.stream().filter(id -> fixture.selectLand.equals(game.getCard(id).getName()))
                        .findFirst().orElseThrow(() -> new AssertionError("Missing choice " + fixture.selectLand));
                target.addTarget(choice, source, game);
                assertEquals(choice, target.getFirstTarget());
            }
            String selected = target.getFirstTarget() == null ? null : game.getCard(target.getFirstTarget()).getName();
            fixture.search(state(game), offered, selected);
            return selected != null;
        }

        @Override public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            assertEquals("Brainstorm", sourceName(source, game));
            if (!fixture.has("put_back")) {
                List<String> offered = target.possibleTargets(getId(), source, game).stream()
                        .map(id -> game.getCard(id).getName()).sorted().collect(Collectors.toList());
                fixture.window("put_back", state(game), offered);
            }
            return super.chooseTarget(outcome, target, source, game);
        }

        @Override public void lookAtCards(Ability source, String message, Cards cards, Game game) {
            assertEquals("Ponder", sourceName(source, game));
            List<UUID> top = getLibrary().getCardList().subList(0, 3);
            assertEquals(3, cards.size());
            assertTrue(cards.containsAll(top));
            fixture.window("ponder_order", state(game), top.stream().map(game::getCard).map(Card::getName)
                    .collect(Collectors.toList()));
            super.lookAtCards(source, message, cards, game);
        }

        @Override public boolean chooseUse(Outcome outcome, String message, String detail, String yes, String no,
                Ability source, Game game) {
            assertEquals("Ponder", sourceName(source, game));
            boolean shuffle = super.chooseUse(outcome, message, detail, yes, no, source, game);
            assertEquals(fixture.ponderShuffle, shuffle);
            fixture.shuffleChoice(state(game), shuffle);
            return shuffle;
        }

        @Override public void shuffleLibrary(Ability source, Game game) {
            String name = sourceName(source, game);
            boolean fetch = fixture.fetch.equals(name);
            if (!fetch) {
                assertEquals("Ponder", name);
                assertTrue(fixture.ponderShuffle);
            }
            List<String> before = library(this, game);
            int[] tape = fetch ? fixture.fetchTape : fixture.ponderTape;
            long seed = fixture.shuffleSeed(before.size(), tape);
            Random expected = new Random(seed);
            for (int i = 0; i < tape.length; i++) assertEquals(tape[i], expected.nextInt(before.size() - i));
            RandomUtil.setSeed(seed);
            super.shuffleLibrary(source, game);
            // Probe the position of the RNG immediately after the native shuffle.
            assertEquals(expected.nextLong(), RandomUtil.getRandom().nextLong());
            fixture.shuffled(fetch ? "fetch_shuffle" : "ponder_shuffle", before, library(this, game), tape);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    @Test
    public void castAndFetch() throws Exception {
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
        addCard(Zone.BATTLEFIELD, playerA, fixture.manaSource);
        addCard(Zone.BATTLEFIELD, playerA, fixture.fetch);
        addCard(Zone.HAND, playerA, fixture.spell);
        for (String card : fixture.hand) addCard(Zone.HAND, playerA, card);
        for (String card : FetchInterferenceFixture.reversed(fixture.library)) addCard(Zone.LIBRARY, playerA, card);
        addCard(Zone.HAND, playerB, fixture.opponentHand);
        addCard(Zone.LIBRARY, playerB, fixture.opponentLibrary);

        castSpell(1, MAIN, playerA, fixture.spell);
        if (!fixture.fetchInResponse) waitStackResolved(1, MAIN, playerA);
        activateAbility(1, MAIN, playerA, "{T}, Pay 1 life");
        if ("Brainstorm".equals(fixture.spell)) {
            for (String name : FetchInterferenceFixture.reversed(fixture.putBack)) addTarget(playerA, name);
        } else {
            List<String> bottomFirst = FetchInterferenceFixture.reversed(fixture.order);
            for (int i = 0; i + 1 < bottomFirst.size(); i++) setChoice(playerA, bottomFirst.get(i));
            setChoice(playerA, fixture.ponderShuffle ? "Yes" : "No");
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Player one = currentGame.getPlayer(playerA.getId());
        Player two = currentGame.getPlayer(playerB.getId());
        assertTrue(currentGame.getStack().isEmpty());
        assertFalse(currentGame.hasEnded());
        assertEquals(19, one.getLife());
        assertEquals(20, two.getLife());
        assertEquals(Collections.singletonList(fixture.opponentHand), sortedNames(two.getHand(), currentGame));
        assertEquals(Collections.singletonList(fixture.opponentLibrary), library(two, currentGame));
        assertTrue(two.getGraveyard().isEmpty());
        assertTrue(currentGame.getBattlefield().getAllActivePermanents(two.getId()).isEmpty());
        for (String boundary : Arrays.asList("cast", "activation", "search", "fetch_shuffle", "fetch_done", "cantrip_done")) {
            assertTrue("Missing " + boundary, fixture.has(boundary));
        }
        assertEquals(fixture.ponderShuffle, fixture.has("ponder_shuffle"));
        fixture.write();
    }
}
