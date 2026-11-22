package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.stack.Spell;
import mage.game.stack.StackObject;
import mage.players.Player;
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
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

/** Strict native cost submissions and observations before and after resolution. */
@RunWith(Parameterized.class)
public final class MagicAiNethergoyfTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String GOYF = "Nethergoyf";
    private static final String IO = "magicai.nethergoyf.";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final String name;
    private final JsonObject window;
    private final int seat;
    private final JsonObject trace = new JsonObject();
    private TestPlayer a;
    private TestPlayer b;
    private UUID source;

    public MagicAiNethergoyfTest(String name, JsonObject window, int seat) {
        this.name = name;
        this.window = window;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{0}, seat={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))),
                StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(input).getAsJsonArray().forEach(raw -> {
            JsonObject row = raw.getAsJsonObject();
            for (int i = 0; i < 2; i++) rows.add(new Object[]{row.get("name").getAsString(), row, i});
        });
        return rows;
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override public boolean priority(Game game) {
            captureCast(game);
            boolean acted = super.priority(game);
            captureCast(game);
            return acted;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private JsonObject state(Game game, Card goyf, String zone) {
        List<Player> players = Arrays.asList(game.getPlayer(a.getId()), game.getPlayer(b.getId()));
        JsonObject row = new JsonObject();
        row.add("graveyard", JSON.toJsonTree(players.stream().map(p -> p.getGraveyard().getCards(game)
                .stream().map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        row.add("exile", JSON.toJsonTree(players.stream().map(p -> game.getExile().getCardsOwned(game, p.getId())
                .stream().map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        row.addProperty("zone", zone);
        row.add("stats", JSON.toJsonTree(Arrays.asList(goyf.getPower().getValue(), goyf.getToughness().getValue())));
        row.addProperty("mana_value", goyf.getManaValue());
        row.addProperty("stack", game.getStack().size());
        row.addProperty("swamps_tapped", game.getBattlefield().getAllActivePermanents(a.getId()).stream()
                .filter(p -> p.getName().equals("Swamp") && p.isTapped()).count());
        return row;
    }

    private void captureCast(Game game) {
        if (source == null || trace.has("cast") || game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        for (StackObject object : game.getStack()) {
            if (object instanceof Spell && source.equals(object.getSourceId())) {
                Spell spell = (Spell) object;
                assertEquals(a.getId(), spell.getControllerId());
                assertTrue(spell.getSpellAbility().getTargets().isEmpty());
                trace.add("cast", state(game, spell, "Stack"));
                return;
            }
        }
    }

    @Test
    public void nethergoyf() throws Exception {
        a = seat == 0 ? playerA : playerB;
        b = seat == 0 ? playerB : playerA;
        activePlayer = a;
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Island");
        addCard(Zone.LIBRARY, b, "Island");
        boolean hand = window.get("origin").getAsString().equals("Hand");
        boolean playable = window.has("exile");
        Zone origin = hand ? Zone.HAND : Zone.GRAVEYARD;
        addCard(origin, a, GOYF);
        addCard(Zone.BATTLEFIELD, a, "Swamp", window.get("swamps").getAsInt());
        addCard(Zone.EXILED, a, "Brainstorm");
        addCard(Zone.GRAVEYARD, b, "Grizzly Bears");
        addCard(Zone.GRAVEYARD, b, "Lightning Bolt");
        window.getAsJsonArray("graveyard").forEach(card -> addCard(Zone.GRAVEYARD, a, card.getAsString()));
        if (window.has("opponent_permanent")) {
            addCard(Zone.BATTLEFIELD, b, window.get("opponent_permanent").getAsString());
        }
        if (window.has("counter")) {
            addCard(Zone.BATTLEFIELD, b, "Island", 2);
            addCard(Zone.HAND, b, "Counterspell");
        }
        runCode("before cast", 1, MAIN, a, (info, player, game) -> {
            Player actual = game.getPlayer(a.getId());
            Card goyf = (hand ? actual.getHand() : actual.getGraveyard()).getCards(game).stream()
                    .filter(c -> c.getName().equals(GOYF)).findFirst().orElseThrow(AssertionError::new);
            source = goyf.getId();
            trace.add("before", state(game, goyf, window.get("origin").getAsString()));
        });
        String announce = hand ? GOYF : GOYF + " with Escape";
        checkPlayableAbility("Nethergoyf cast availability", 1, MAIN, a, "Cast " + announce, playable);
        if (playable) {
            castSpell(1, MAIN, a, announce);
            if (!hand) {
                String choice = window.getAsJsonArray("exile").asList().stream()
                        .map(card -> card.getAsString()).collect(Collectors.joining("^"));
                setChoice(a, choice);
                if (window.getAsJsonArray("graveyard").size() > window.getAsJsonArray("exile").size()) {
                    setChoice(a, TestPlayer.CHOICE_SKIP);
                }
            }
            if (window.has("counter")) {
                castSpell(1, MAIN, b, "Counterspell", GOYF, GOYF);
            }
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertEquals(playable, trace.has("cast"));
        if (playable) {
            boolean countered = window.has("counter");
            assertTrue(currentGame.getStack().isEmpty());
            assertEquals(countered ? Zone.GRAVEYARD : Zone.BATTLEFIELD, currentGame.getState().getZone(source));
            Card goyf = countered ? currentGame.getCard(source) : currentGame.getPermanent(source);
            trace.add("after", state(currentGame, goyf, countered ? "Graveyard" : "Battlefield"));
        }
        trace.addProperty("playable", playable);
        String file = name + (seat == 0 ? "-One.json" : "-Two.json");
        Files.write(Paths.get(System.getProperty(IO + "output"), file),
                JSON.toJson(trace).getBytes(StandardCharsets.UTF_8));
    }
}
