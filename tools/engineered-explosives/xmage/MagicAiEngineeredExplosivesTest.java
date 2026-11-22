package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackAbility;
import mage.players.Player;
import mage.util.CardUtil;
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

@RunWith(Parameterized.class)
public class MagicAiEngineeredExplosivesTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String CARD = "Engineered Explosives";

    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private TestPlayer a;
    private TestPlayer b;
    private UUID handId;
    private int handStamp;
    private int stackStamp;
    private int entryStamp;

    public MagicAiEngineeredExplosivesTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.explosives.input"))), StandardCharsets.UTF_8))
                .getAsJsonArray().forEach(entry -> {
                    JsonObject row = entry.getAsJsonObject();
                    for (boolean mirror : new boolean[]{false, true}) {
                        rows.add(new Object[]{row.get("name").getAsString(), row, mirror});
                    }
                });
        return rows;
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override
        public int announceX(int min, int max, String message, Game game, Ability source, boolean isManaPay) {
            if (handId != null && handId.equals(source.getSourceId())) {
                int x = window.get("x").getAsInt();
                assertTrue(x >= min && x <= max);
                return x;
            }
            return super.announceX(min, max, message, game, source, isManaPay);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private JsonObject zones(Game game) {
        List<List<String>> battlefield = new ArrayList<>();
        List<List<String>> graveyard = new ArrayList<>();
        List<List<String>> exile = new ArrayList<>();
        for (Player p : Arrays.asList(a, b)) {
            battlefield.add(game.getBattlefield().getAllActivePermanents().stream()
                    .filter(c -> c.getOwnerId().equals(p.getId()))
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            graveyard.add(game.getPlayer(p.getId()).getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            exile.add(game.getExile().getAllCards(game).stream()
                    .filter(c -> c.getOwnerId().equals(p.getId()))
                    .map(Card::getName).sorted().collect(Collectors.toList()));
        }
        JsonObject result = new JsonObject();
        result.add("battlefield", JSON.toJsonTree(battlefield));
        result.add("graveyard", JSON.toJsonTree(graveyard));
        result.add("exile", JSON.toJsonTree(exile));
        return result;
    }

    @Test
    public void castAndSacrifice() throws Exception {
        a = mirrored ? playerB : playerA;
        b = mirrored ? playerA : playerB;
        activePlayer = a;
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Swamp");
        addCard(Zone.LIBRARY, b, "Plains");
        addCard(Zone.HAND, a, CARD);
        addCard(Zone.HAND, b, "Lightning Bolt");
        addCard(Zone.BATTLEFIELD, a, "Swamp", 2);
        addCard(Zone.BATTLEFIELD, b, "Forest");
        for (JsonElement card : window.getAsJsonArray("caster_battlefield")) {
            addCard(Zone.BATTLEFIELD, a, card.getAsString());
            if (card.getAsString().equals("Delver of Secrets")) {
                setChoice(a, "No"); // First upkeep, before the authored main phase.
            }
        }
        window.getAsJsonArray("opponent_battlefield").forEach(card -> addCard(Zone.BATTLEFIELD, b, card.getAsString()));
        if (window.has("cast_first")) {
            String first = window.get("cast_first").getAsString();
            addCard(Zone.HAND, a, first);
            castSpell(1, MAIN, a, first);
            waitStackResolved(1, MAIN, a);
        }
        int index = 0;
        for (JsonElement source : window.getAsJsonArray("sources")) {
            String card = source.getAsJsonArray().get(0).getAsString();
            String alias = "cast" + (++index);
            String mana;
            switch (source.getAsJsonArray().get(1).getAsString()) {
                case "Blue": mana = "{U}"; break;
                case "Red": mana = "{R}"; break;
                case "Colorless": mana = "{C}{C}"; break;
                default: throw new AssertionError(source.toString());
            }
            addCard(Zone.BATTLEFIELD, a, card + "@" + alias);
            activateManaAbility(1, MAIN, a, "@" + alias + " {T}: Add " + mana);
        }
        runCode("before casting", 1, MAIN, a, (info, player, game) -> {
            Card card = player.getHand().getCards(game).stream()
                    .filter(c -> c.getName().equals(CARD)).findFirst().orElseThrow(AssertionError::new);
            handId = card.getId();
            handStamp = card.getZoneChangeCounter(game);
            assertEquals(0, card.getManaValue());
        });
        castSpell(1, MAIN, a, CARD);
        runCode("on the stack", 1, MAIN, a, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            Spell spell = (Spell) game.getStack().peek();
            assertEquals(handId, spell.getSourceId());
            assertEquals(a.getId(), spell.getControllerId());
            stackStamp = game.getState().getZoneChangeCounter(handId);
            assertNotEquals(handStamp, stackStamp);
            JsonObject cast = new JsonObject();
            cast.addProperty("x", CardUtil.getSourceCostsTag(game, spell.getSpellAbility(), "X", 0));
            cast.addProperty("mana_value", spell.getManaValue());
            cast.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
            cast.addProperty("life", player.getLife());
            cast.add("zones", zones(game));
            result.add("cast", cast);
        });
        waitStackResolved(1, MAIN, a);
        runCode("on the battlefield", 1, MAIN, a, (info, player, game) -> {
            Permanent permanent = game.getPermanent(handId);
            assertNotNull(permanent);
            entryStamp = permanent.getZoneChangeCounter(game);
            assertNotEquals(stackStamp, entryStamp);
            JsonObject entry = new JsonObject();
            entry.addProperty("charge", permanent.getCounters(game).getCount(CounterType.CHARGE));
            entry.addProperty("mana_value", permanent.getManaValue());
            entry.addProperty("tapped", permanent.isTapped());
            entry.add("zones", zones(game));
            result.add("entry", entry);
        });
        activateManaAbility(1, MAIN, a, "{T}: Add {B}", 2);
        activateAbility(1, MAIN, a, "{2}, Sacrifice");
        runCode("after paying the sacrifice", 1, MAIN, a, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            StackAbility ability = (StackAbility) game.getStack().peek();
            assertEquals(handId, ability.getSourceId());
            assertEquals(a.getId(), ability.getControllerId());
            assertNull(game.getPermanent(handId));
            assertNotEquals(entryStamp, game.getState().getZoneChangeCounter(handId));
            JsonObject activation = new JsonObject();
            activation.addProperty("targets", ability.getTargets().size());
            activation.addProperty("stack_size", game.getStack().size());
            activation.add("zones", zones(game));
            result.add("activation", activation);
        });
        waitStackResolved(1, MAIN, a);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(currentGame.getStack().isEmpty());
        result.add("final", zones(currentGame));
        String name = window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty("magicai.explosives.output"), name),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
