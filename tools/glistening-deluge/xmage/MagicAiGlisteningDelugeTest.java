package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackAbility;
import mage.game.stack.StackObject;
import mage.players.Player;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.file.Files;
import java.nio.file.Paths;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

/** Records the printed resolution under the native priority and trigger loop. */
@RunWith(Parameterized.class)
public class MagicAiGlisteningDelugeTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.glistening.";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String DELUGE = "Glistening Deluge";
    private static final String PAINTER = "Painter's Servant";
    private static final String ZULAPORT = "Zulaport Cutthroat";
    private static final String LATE = "Ornithopter";

    private final String name;
    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID handId;
    private int handStamp;
    private int stackStamp;

    public MagicAiGlisteningDelugeTest(String name, JsonObject window, boolean mirrored) {
        this.name = name;
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> cases = new ArrayList<>();
        JsonParser.parseString(new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))),
                StandardCharsets.UTF_8))
                .getAsJsonArray().forEach(entry -> {
                    JsonObject row = entry.getAsJsonObject();
                    for (boolean mirrored : new boolean[]{false, true}) {
                        cases.add(new Object[]{row.get("name").getAsString(), row, mirrored});
                    }
                });
        return cases;
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override public boolean priority(Game game) {
            capture(game);
            boolean acted = super.priority(game);
            capture(game);
            return acted;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private boolean blocked() { return name.equals("wrong-colors") || name.equals("off-turn"); }

    private List<Permanent> permanents(Game game, UUID controller) {
        return game.getBattlefield().getAllActivePermanents().stream()
                .filter(card -> card.getControllerId().equals(controller)).collect(Collectors.toList());
    }

    private JsonObject board(Game game) {
        List<List<String>> creatures = new ArrayList<List<String>>();
        List<List<String>> noncreatures = new ArrayList<List<String>>();
        List<List<String>> graveyards = new ArrayList<List<String>>();
        List<Integer> life = new ArrayList<Integer>();
        for (TestPlayer seat : Arrays.asList(caster, opponent)) {
            Player player = game.getPlayer(seat.getId());
            List<Permanent> battlefield = permanents(game, player.getId());
            creatures.add(battlefield.stream().filter(card -> card.getCardType(game).contains(CardType.CREATURE))
                    .map(card -> (card.isToken() ? "Soldier" : card.getName()) + ":" + card.getPower().getValue() + "/"
                            + card.getToughness().getValue() + "/" + card.getDamage() + ":"
                            + (card.getColor(game).isGreen() || card.getColor(game).isWhite() ? "GW" : "other"))
                    .sorted().collect(Collectors.toList()));
            noncreatures.add(battlefield.stream().filter(card ->
                    !card.getCardType(game).contains(CardType.CREATURE) && !card.getCardType(game).contains(CardType.LAND))
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            graveyards.add(player.getGraveyard().getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList()));
            life.add(player.getLife());
        }
        JsonObject state = new JsonObject();
        state.add("creatures", JSON.toJsonTree(creatures));
        state.add("noncreatures", JSON.toJsonTree(noncreatures));
        state.add("graveyards", JSON.toJsonTree(graveyards));
        state.add("life", JSON.toJsonTree(life));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private void initial(Game game) {
        Player player = game.getPlayer(caster.getId());
        Card hand = player.getHand().getCards(game).stream().filter(card -> DELUGE.equals(card.getName()))
                .findFirst().orElseThrow(AssertionError::new);
        handId = hand.getId();
        handStamp = hand.getZoneChangeCounter(game);
        JsonObject initial = new JsonObject();
        initial.addProperty("mana_value", hand.getManaValue());
        initial.addProperty("sorcery", hand.getCardType(game).contains(CardType.SORCERY));
        initial.addProperty("black", hand.getColor(game).isBlack());
        boolean payable = player.getPlayable(game, false).stream()
                .anyMatch(ability -> handId.equals(ability.getSourceId()));
        assertEquals(!blocked(), payable);
        initial.addProperty("mana_payable", payable);
        initial.add("state", board(game));
        result.add("initial", initial);
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        if (!result.has("initial")) initial(game);
        StackObject top = game.getStack().getFirstOrNull();
        if (top instanceof Spell && DELUGE.equals(top.getName())) {
            Spell spell = (Spell) top;
            if (!result.has("cast")) {
                assertEquals(caster.getId(), spell.getControllerId());
                assertEquals(handId, spell.getSourceId());
                stackStamp = game.getState().getZoneChangeCounter(handId);
                assertNotEquals(handStamp, stackStamp);
                JsonObject cast = new JsonObject();
                cast.addProperty("mana_value", spell.getManaValue());
                cast.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
                cast.addProperty("targets", spell.getSpellAbility().getTargets().size());
                cast.add("state", board(game));
                result.add("cast", cast);
            } else if (!result.has("before_resolution")) {
                boolean newTokens = name.equals("temporal") && permanents(game, opponent.getId()).stream()
                        .filter(Permanent::isToken).count() == 2;
                boolean markedPainter = name.equals("painted") && permanents(game, caster.getId()).stream()
                        .anyMatch(card -> PAINTER.equals(card.getName()) && card.getDamage() == 2);
                boolean removedPainter = name.equals("unpainted") && permanents(game, caster.getId()).stream()
                        .noneMatch(card -> PAINTER.equals(card.getName()));
                if (newTokens || markedPainter || removedPainter) result.add("before_resolution", board(game));
            }
        } else if (game.getState().getZone(handId) == Zone.GRAVEYARD) {
            if (name.equals("temporal") && top instanceof StackAbility && !result.has("death_triggers")) {
                assertEquals(4, game.getStack().size());
                for (StackObject trigger : game.getStack()) {
                    assertTrue(trigger instanceof StackAbility && ((StackAbility) trigger).isTriggeredAbility());
                    assertEquals(ZULAPORT, game.getCard(trigger.getSourceId()).getName());
                    assertEquals(opponent.getId(), trigger.getControllerId());
                }
                result.add("death_triggers", board(game));
            } else if (top == null && !result.has("resolved")) {
                result.add("resolved", board(game));
            } else if (top == null && name.equals("temporal") && !result.has("later")
                    && permanents(game, caster.getId()).stream().anyMatch(card -> LATE.equals(card.getName()))) {
                result.add("later", board(game));
            }
        }
    }

    @Test public void glisteningDeluge() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = name.equals("off-turn") ? opponent : caster;
        skipInitShuffling();
        List<TestPlayer> players = Arrays.asList(caster, opponent);
        for (int index = 0; index < players.size(); index++) {
            TestPlayer player = players.get(index);
            removeAllCardsFromLibrary(player);
            addCard(Zone.LIBRARY, player, "Forest", 2);
            window.getAsJsonArray("battlefield").get(index).getAsJsonArray()
                    .forEach(card -> addCard(Zone.BATTLEFIELD, player, card.getAsString()));
        }
        window.getAsJsonArray("lands").forEach(land -> addCard(Zone.BATTLEFIELD, caster, land.getAsString()));
        addCard(Zone.HAND, caster, DELUGE);
        addCard(Zone.HAND, opponent, "Ponder");
        if (name.equals("painted") || name.equals("unpainted")) setChoice(caster, "Green");
        boolean response = Arrays.asList("temporal", "painted", "unpainted", "countered").contains(name);
        if (!blocked()) castSpell(1, MAIN, caster, DELUGE, response);
        if (name.equals("temporal")) {
            addCard(Zone.BATTLEFIELD, opponent, "Plains", 2);
            addCard(Zone.HAND, opponent, "Raise the Alarm");
            addCard(Zone.HAND, caster, LATE);
            castSpell(1, MAIN, opponent, "Raise the Alarm", TestPlayer.NO_TARGET, DELUGE);
            setChoice(opponent, "Whenever {this}", 3);
            castSpell(1, MAIN, caster, LATE);
            setStopAt(2, PhaseStep.UPKEEP);
        } else {
            if (name.equals("painted")) {
                addCard(Zone.BATTLEFIELD, opponent, "Mountain");
                addCard(Zone.HAND, opponent, "Unholy Heat");
                castSpell(1, MAIN, opponent, "Unholy Heat", PAINTER, DELUGE);
            } else if (name.equals("unpainted")) {
                addCard(Zone.BATTLEFIELD, opponent, "Plains", 2);
                addCard(Zone.HAND, opponent, "Disenchant");
                castSpell(1, MAIN, opponent, "Disenchant", PAINTER, DELUGE);
            } else if (name.equals("countered")) {
                addCard(Zone.BATTLEFIELD, opponent, "Island", 2);
                addCard(Zone.HAND, opponent, "Counterspell");
                castSpell(1, MAIN, opponent, "Counterspell", DELUGE, DELUGE);
            }
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
        }
        setStrictChooseMode(true);
        execute();
        Game game = currentGame;
        assertTrue(result.has("initial"));
        assertEquals(!blocked(), result.has("cast"));
        assertTrue(game.getStack().isEmpty());
        assertEquals(blocked() ? Zone.HAND : Zone.GRAVEYARD, game.getState().getZone(handId));
        if (blocked()) {
            assertEquals(handStamp, game.getState().getZoneChangeCounter(handId));
            result.add("resolved", board(game));
        } else {
            assertNotEquals(stackStamp, game.getState().getZoneChangeCounter(handId));
            assertTrue(result.has("resolved"));
        }
        if (name.equals("temporal")) {
            assertTrue(result.has("death_triggers"));
            assertTrue(result.has("later"));
            result.add("cleanup", board(game));
        }
        assertEquals(response && !name.equals("countered"), result.has("before_resolution"));
        Files.write(Paths.get(System.getProperty(IO + "output"),
                name + (mirrored ? "-Two.json" : "-One.json")), JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
