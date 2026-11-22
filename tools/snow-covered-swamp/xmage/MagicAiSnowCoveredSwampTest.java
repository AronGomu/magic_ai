package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.players.Player;
import mage.target.TargetCard;
import mage.target.common.TargetCardInLibrary;
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.Arrays;
import java.util.List;
import java.util.function.Consumer;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

public class MagicAiSnowCoveredSwampTest extends CardTestPlayerBase {
    private static final String SNOW = "Snow-Covered Swamp";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final Gson GSON = new Gson();
    private List<String> candidates;

    @Test
    public void playOne() throws Exception { play(playerA, playerB, "One"); }

    @Test
    public void playTwo() throws Exception { play(playerB, playerA, "Two"); }

    @Test public void mireOne() throws Exception {
        fetch(playerA, playerB, "One", "Bloodstained Mire", "Mountain");
    }

    @Test public void mireTwo() throws Exception {
        fetch(playerB, playerA, "Two", "Bloodstained Mire", "Mountain");
    }

    @Test public void deltaOne() throws Exception {
        fetch(playerA, playerB, "One", "Polluted Delta", "Island");
    }

    @Test public void deltaTwo() throws Exception {
        fetch(playerB, playerA, "Two", "Polluted Delta", "Island");
    }

    @Test public void flatsOne() throws Exception {
        fetch(playerA, playerB, "One", "Marsh Flats", "Plains");
    }

    @Test public void flatsTwo() throws Exception {
        fetch(playerB, playerA, "Two", "Marsh Flats", "Plains");
    }

    @Test public void catacombsOne() throws Exception {
        fetch(playerA, playerB, "One", "Verdant Catacombs", "Forest");
    }

    @Test public void catacombsTwo() throws Exception {
        fetch(playerB, playerA, "Two", "Verdant Catacombs", "Forest");
    }

    @Test public void tarnOne() throws Exception {
        fetch(playerA, playerB, "One", "Scalding Tarn", "Island");
    }

    @Test public void tarnTwo() throws Exception {
        fetch(playerB, playerA, "Two", "Scalding Tarn", "Island");
    }

    private void play(TestPlayer actor, TestPlayer opponent, String role) throws Exception {
        activePlayer = actor;
        addCard(Zone.HAND, actor, SNOW);
        addCard(Zone.HAND, actor, "Swamp");
        addCard(Zone.HAND, opponent, SNOW);
        JsonObject result = new JsonObject();

        playLand(1, MAIN, actor, SNOW);
        runCode("special action and land limits", 1, MAIN, actor, (info, player, game) -> {
            Permanent land = land(player, game, SNOW);
            assertEquals(0, game.getStack().size());
            JsonObject afterPlay = new JsonObject();
            afterPlay.add("land", landState(land, game, SNOW));
            afterPlay.addProperty("stack_size", game.getStack().size());
            result.add("after_play", afterPlay);

            Player other = game.getPlayer(opponent.getId());
            boolean secondRejected = !player.playLand(hand(player, game, "Swamp"), game, false);
            boolean otherRejected = !other.playLand(hand(other, game, SNOW), game, false);
            assertTrue(secondRejected);
            assertTrue(otherRejected);
            JsonObject rejected = new JsonObject();
            rejected.addProperty("second_land", secondRejected);
            rejected.addProperty("opposing_turn", otherRejected);
            result.add("rejected", rejected);
        });
        activateManaAbility(1, MAIN, actor, "{T}: Add {B}");
        runCode("immediate black mana", 1, MAIN, actor, (info, player, game) -> {
            Permanent land = land(player, game, SNOW);
            assertTrue(land.isTapped());
            assertEquals(0, game.getStack().size());
            assertEquals(1, player.getManaPool().getBlack());
            assertEquals(1, player.getManaPool().count());
            JsonObject afterTap = new JsonObject();
            afterTap.addProperty("tapped", land.isTapped());
            afterTap.addProperty("black", player.getManaPool().getBlack());
            afterTap.addProperty("pool", player.getManaPool().count());
            afterTap.addProperty("stack_size", game.getStack().size());
            result.add("after_tap", afterTap);
        });
        runCode("pool expiry", 1, PhaseStep.BEGIN_COMBAT, actor, (info, player, game) -> {
            assertTrue(player.getManaPool().isEmpty());
            result.addProperty("empty_at_combat", player.getManaPool().isEmpty());
        });
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        write("play", role, result);
    }

    private void fetch(TestPlayer actor, TestPlayer opponent, String role, String fetch, String otherType) throws Exception {
        boolean findsSwamp = !fetch.equals("Scalding Tarn");
        String chosen = findsSwamp ? SNOW : "Mountain";
        activePlayer = actor;
        removeAllCardsFromLibrary(actor);
        removeAllCardsFromLibrary(opponent);
        skipInitShuffling();
        addCard(Zone.BATTLEFIELD, actor, fetch);
        for (String name : Arrays.asList(SNOW, "Swamp", "Mountain", "Island", "Plains", "Forest")) {
            addCard(Zone.LIBRARY, actor, name);
        }
        addCard(Zone.LIBRARY, opponent, SNOW);

        JsonObject result = new JsonObject();
        activateAbility(1, MAIN, actor, "{T}, Pay 1 life");
        runCode("fetch activation", 1, MAIN, actor, (info, player, game) -> {
            boolean inGraveyard = player.getGraveyard().getCards(game).stream()
                    .anyMatch(card -> card.getName().equals(fetch));
            assertTrue(inGraveyard);
            assertEquals(1, game.getStack().size());
            assertEquals(19, player.getLife());
            JsonObject activation = new JsonObject();
            activation.addProperty("life", player.getLife());
            activation.addProperty("source_in_graveyard", inGraveyard);
            activation.addProperty("stack_size", game.getStack().size());
            activation.addProperty("library_size", player.getLibrary().size());
            result.add("activation", activation);
        });
        addTarget(actor, chosen);
        waitStackResolved(1, MAIN, actor);
        runCode("fetch resolution", 1, MAIN, actor, (info, player, game) -> {
            assertEquals(0, game.getStack().size());
            assertEquals(5, player.getLibrary().size());
            assertEquals(1, game.getPlayer(opponent.getId()).getLibrary().size());
            JsonObject resolution = new JsonObject();
            resolution.add("land", landState(land(player, game, chosen), game, chosen));
            resolution.addProperty("stack_size", game.getStack().size());
            resolution.addProperty("library_size", player.getLibrary().size());
            result.add("resolution", resolution);
        });
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertEquals(findsSwamp ? Arrays.asList(otherType, SNOW, "Swamp") : Arrays.asList("Island", "Mountain"), candidates);
        result.add("candidates", GSON.toJsonTree(candidates));
        write(fetch.replace(' ', '-').toLowerCase(java.util.Locale.ROOT), role, result);
    }

    private static Card hand(Player player, Game game, String name) {
        return player.getHand().getCards(game).stream().filter(card -> card.getName().equals(name))
                .findFirst().orElseThrow(() -> new AssertionError(name));
    }

    private static Permanent land(Player player, Game game, String name) {
        return game.getBattlefield().getAllActivePermanents(player.getId()).stream()
                .filter(card -> card.getName().equals(name))
                .findFirst().orElseThrow(() -> new AssertionError(name));
    }

    private static JsonObject landState(Permanent land, Game game, String name) {
        boolean snow = name.equals(SNOW);
        boolean swamp = land.hasSubtype(SubType.SWAMP, game);
        assertEquals(name, land.getName());
        assertTrue(land.isLand(game));
        assertTrue(land.isBasic(game));
        assertEquals(snow, land.isSnow(game));
        assertEquals(snow, swamp);
        assertTrue(land.hasSubtype(snow ? SubType.SWAMP : SubType.MOUNTAIN, game));
        assertFalse(land.isTapped());
        JsonObject result = new JsonObject();
        result.addProperty("name", land.getName());
        result.addProperty("basic", land.isBasic(game));
        result.addProperty("snow", land.isSnow(game));
        result.addProperty("swamp", swamp);
        result.addProperty("untapped", !land.isTapped());
        return result;
    }

    @Override
    protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new SearchPlayer(name, range, names -> candidates = names);
    }

    private static class SearchPlayer extends TestPlayer {
        private final Consumer<List<String>> capture;

        SearchPlayer(String name, RangeOfInfluence range, Consumer<List<String>> capture) {
            super(new TestComputerPlayer(name, range));
            this.capture = capture;
        }

        SearchPlayer(SearchPlayer other) {
            super(other);
            this.capture = other.capture;
        }

        @Override
        public TestPlayer copy() { return new SearchPlayer(this); }

        @Override
        public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target, Ability source, Game game) {
            if (target.getOriginalTarget() instanceof TargetCardInLibrary) {
                capture.accept(cards.getCards(game).stream()
                        .filter(card -> target.getFilter().match(card, source.getControllerId(), source, game))
                        .map(Card::getName).sorted().collect(Collectors.toList()));
            }
            return super.chooseTarget(outcome, cards, target, source, game);
        }
    }

    private static void write(String window, String seat, JsonObject projection) throws Exception {
        Files.write(Paths.get(System.getProperty("magicai.output"), window + "-" + seat + ".json"),
                GSON.toJson(projection).getBytes(StandardCharsets.UTF_8));
    }
}
