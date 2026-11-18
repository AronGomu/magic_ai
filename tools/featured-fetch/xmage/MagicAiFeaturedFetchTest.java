package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonElement;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.players.Player;
import mage.target.TargetCard;
import mage.target.common.TargetCardInLibrary;
import mage.util.RandomUtil;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Random;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiFeaturedFetchTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().setPrettyPrinting().create();
    private final JsonObject input;
    private final JsonObject row;
    private final boolean decline;
    private final JsonObject result = new JsonObject();

    public MagicAiFeaturedFetchTest(JsonObject input, JsonObject row, boolean decline) {
        this.input = input;
        this.row = row;
        this.decline = decline;
    }

    @Parameterized.Parameters(name = "{index}")
    public static List<Object[]> cases() throws Exception {
        JsonObject input = JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.fixture"))), StandardCharsets.UTF_8)).getAsJsonObject();
        List<Object[]> cases = new ArrayList<>();
        for (JsonElement row : input.getAsJsonArray("fetches")) {
            for (boolean decline : new boolean[] {false, true}) {
                cases.add(new Object[] {input, row.getAsJsonObject(), decline});
            }
        }
        return cases;
    }

    private class SearchPlayer extends TestPlayer {
        SearchPlayer(String name, RangeOfInfluence range) {
            super(new TestComputerPlayer(name, range));
        }

        SearchPlayer(SearchPlayer other) { super(other); }

        @Override public TestPlayer copy() { return new SearchPlayer(this); }

        @Override public boolean priority(Game game) {
            capture(game);
            boolean answer = super.priority(game);
            capture(game);
            return answer;
        }

        @Override
        public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target, Ability source, Game game) {
            if (!(target.getOriginalTarget() instanceof TargetCardInLibrary)) {
                return super.chooseTarget(outcome, cards, target, source, game);
            }
            assertEquals(playerA.getId(), getId());
            assertTrue(result.has("activation"));
            assertFalse(result.has("candidates"));
            result.add("candidates", JSON.toJsonTree(target.possibleTargets(getId(), source, game, cards)
                    .stream().map(id -> game.getCard(id).getName()).sorted().collect(Collectors.toList())));
            if (decline) {
                result.add("selected", JSON.toJsonTree(null));
                return false;
            }
            assertTrue(super.chooseTarget(outcome, cards, target, source, game));
            result.addProperty("selected", game.getCard(target.getFirstTarget()).getName());
            return true;
        }

        @Override public void shuffleLibrary(Ability source, Game game) {
            assertEquals(playerA.getId(), getId());
            assertTrue(result.has("selected"));
            assertFalse(result.has("shuffle_calls"));
            List<String> before = library(this, game);
            List<String> expected = new ArrayList<>(inputLibrary());
            if (!decline) expected.remove(choice());
            assertEquals(expected, before);
            // Match zero draws for the fixture using XMage's seeded Random.
            int size = before.size();
            long seed = 0;
            while (!allZero(seed, size)) seed++;
            RandomUtil.setSeed(seed);
            super.shuffleLibrary(source, game);
            // The exact order below will be checked against the Rust random tape.
            result.addProperty("shuffle_calls", 1);
        }

        @Override public Player.SurveilResult doSurveil(int count, Ability source, Game game) {
            assertEquals(playerA.getId(), getId());
            assertTrue(result.has("entry_stack"));
            assertFalse(result.has("surveil"));
            result.add("surveil", JSON.toJsonTree(library(this, game).stream().limit(count).collect(Collectors.toList())));
            return super.doSurveil(count, source, game);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new SearchPlayer(name, range);
    }

    private static boolean allZero(long seed, int size) {
        Random random = new Random(seed);
        for (int bound = size; bound > 1; bound--) {
            if (random.nextInt(bound) != 0) return false;
        }
        return true;
    }

    private String choice() { return input.get("choose").getAsString(); }
    private List<String> inputLibrary() {
        return Arrays.asList(JSON.fromJson(input.get("library"), String[].class));
    }

    private static List<String> library(Player player, Game game) {
        return player.getLibrary().getCards(game).stream().map(Card::getName).collect(Collectors.toList());
    }

    private List<String> battlefield(Game game) {
        return game.getBattlefield().getAllActivePermanents(playerA.getId()).stream()
                .map(card -> card.getName() + "|" + card.isTapped()).sorted().collect(Collectors.toList());
    }

    private void capture(Game game) {
        Player one = game.getPlayer(playerA.getId()), two = game.getPlayer(playerB.getId());
        if (!result.has("activation") && one.getLife() == 19 && game.getStack().size() == 1) {
            assertTrue(battlefield(game).isEmpty());
            result.add("activation", JSON.toJsonTree(Arrays.asList(one.getLife(), two.getLife(),
                    game.getStack().size(), one.getGraveyard().getCards(game).stream().map(Card::getName).collect(Collectors.toList()),
                    one.getLibrary().size())));
        }
        if (!result.has("entry_stack") && result.has("shuffle_calls") && game.getStack().size() == 1
                && !battlefield(game).isEmpty()) {
            result.addProperty("entry_stack", game.getStack().size());
            result.add("battlefield", JSON.toJsonTree(battlefield(game)));
        }
    }

    @Test
    public void search() throws Exception {
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
        List<String> library = inputLibrary();
        for (int i = library.size() - 1; i >= 0; i--) addCard(Zone.LIBRARY, playerA, library.get(i));
        addCard(Zone.BATTLEFIELD, playerA, row.get("name").getAsString());
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life");
        if (!decline) {
            addTarget(playerA, choice());
            addTarget(playerA, TestPlayer.TARGET_SKIP);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(currentGame.getStack().isEmpty());
        if (decline) {
            result.addProperty("entry_stack", 0);
            result.add("battlefield", JSON.toJsonTree(battlefield(currentGame)));
        }
        result.add("library", JSON.toJsonTree(library(currentGame.getPlayer(playerA.getId()), currentGame)));
        String branch = decline ? "decline" : "falls";
        Files.write(Paths.get(System.getProperty("magicai.output"), row.get("ticket").getAsString()
                + "-" + branch + ".json"), JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
