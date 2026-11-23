package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.keyword.DeathtouchAbility;
import mage.abilities.keyword.FlyingAbility;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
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
public class MagicAiBalefulStrixTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.strix.";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String STRIX = "Baleful Strix";
    private static final String GROUNDER = "Grizzly Bears";
    private static final String FLIER = "Gilded Drake";

    private final String window;
    private final int seat;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID strixId;
    private int handVersion;
    private int stackVersion;
    private int permanentVersion;
    private String response;
    private boolean responseSeen;

    public MagicAiBalefulStrixTest(String window, int seat) {
        this.window = window;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{0}, seat={1}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))),
                StandardCharsets.UTF_8);
        List<Object[]> cases = new ArrayList<>();
        JsonParser.parseString(input).getAsJsonArray().forEach(caseName -> {
            for (int i : new int[] {0, 1}) cases.add(new Object[] {caseName.getAsString(), i});
        });
        return cases;
    }

    private static JsonObject body(Card card, Game game) {
        assertTrue(card.isCreature(game) && card.isArtifact(game));
        assertTrue(card.getColor(game).isBlue() && card.getColor(game).isBlack()
                && card.getColor(game).getColorCount() == 2);
        assertTrue(card.getSubtype(game).contains(SubType.BIRD));
        assertTrue(card.getAbilities(game).containsClass(FlyingAbility.class));
        assertTrue(card.getAbilities(game).containsClass(DeathtouchAbility.class));
        JsonObject result = new JsonObject();
        result.add("types", JSON.toJsonTree(Arrays.asList("Artifact", "Creature")));
        result.add("subtypes", JSON.toJsonTree(Arrays.asList("Bird")));
        result.add("stats", JSON.toJsonTree(Arrays.asList(
                card.getPower().getValue(), card.getToughness().getValue())));
        result.add("keywords", JSON.toJsonTree(Arrays.asList("Deathtouch", "Flying")));
        result.addProperty("mana_value", card.getManaValue());
        return result;
    }

    private JsonObject state(Game game) {
        JsonObject state = new JsonObject();
        List<Player> players = Arrays.asList(game.getPlayer(caster.getId()), game.getPlayer(opponent.getId()));
        state.add("hands", JSON.toJsonTree(players.stream().map(p -> p.getHand().getCards(game)
                .stream().map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        state.add("graveyards", JSON.toJsonTree(players.stream().map(p -> p.getGraveyard().getCards(game)
                .stream().map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        state.add("library_sizes", JSON.toJsonTree(players.stream().map(p -> p.getLibrary().size())
                .collect(Collectors.toList())));
        state.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).collect(Collectors.toList())));
        Zone zone = game.getState().getZone(strixId);
        switch (zone) {
            case STACK: state.addProperty("strix_zone", "Stack"); break;
            case GRAVEYARD: state.addProperty("strix_zone", "Graveyard"); break;
            case BATTLEFIELD: state.addProperty("strix_zone", "Battlefield"); break;
            default: throw new AssertionError(zone);
        }
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private void capture(Game game) {
        if (strixId == null || game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        StackObject top = game.getStack().getFirstOrNull();
        if (top instanceof Spell) {
            Spell spell = (Spell) top;
            if (spell.getName().equals(response)) responseSeen = true;
            return;
        }
        Permanent strix = game.getPermanent(strixId);
        if (result.get("entry").isJsonNull() && strix != null) {
            permanentVersion = strix.getZoneChangeCounter(game);
            assertNotEquals(stackVersion, permanentVersion);
            boolean triggers = !window.equals("torpor-orb");
            assertEquals(triggers ? 1 : 0, game.getStack().size());
            if (triggers) {
                assertTrue(top instanceof StackAbility);
                StackAbility trigger = (StackAbility) top;
                assertTrue(trigger.isTriggeredAbility() && trigger.getTargets().isEmpty());
                assertEquals(caster.getId(), trigger.getControllerId());
                assertEquals(strixId, trigger.getSourceId());
            }
            JsonObject entry = new JsonObject();
            entry.add("body", body(strix, game));
            entry.addProperty("draw_trigger", triggers);
            entry.add("state", state(game));
            result.add("entry", entry);
        }
        if (responseSeen && !window.equals("countered") && result.get("after_response").isJsonNull()) {
            if (window.equals("source-removed")) {
                assertNull(strix);
                assertTrue(top instanceof StackAbility);
                assertEquals(strixId, top.getSourceId());
                assertEquals(caster.getId(), top.getControllerId());
            } else {
                assertTrue(game.getStack().isEmpty());
            }
            result.add("after_response", state(game));
        }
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

    private Permanent find(Game game, String name) {
        return game.getBattlefield().getAllActivePermanents().stream()
                .filter(p -> p.getName().equals(name)).findFirst().orElseThrow(AssertionError::new);
    }

    private void combat() {
        addCard(Zone.BATTLEFIELD, caster, STRIX);
        addCard(Zone.BATTLEFIELD, opponent, GROUNDER);
        addCard(Zone.BATTLEFIELD, opponent, FLIER);
        runCode("record body and possible blockers", 1, PhaseStep.BEGIN_COMBAT, caster, (info, actor, game) -> {
            Permanent strix = find(game, STRIX);
            strixId = strix.getId();
            permanentVersion = strix.getZoneChangeCounter(game);
            assertTrue(game.getStack().isEmpty());
            List<String> legal = Arrays.asList(find(game, GROUNDER), find(game, FLIER)).stream()
                    .filter(blocker -> blocker.canBlock(strixId, game)).map(Card::getName)
                    .collect(Collectors.toList());
            assertEquals(Arrays.asList(FLIER), legal);
            JsonObject trace = new JsonObject();
            trace.add("body", body(strix, game));
            trace.add("legal_blockers", JSON.toJsonTree(legal));
            result.add("combat", trace);
        });
        attack(1, caster, STRIX, opponent);
        block(1, opponent, FLIER, STRIX);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
    }

    private void castStrix() {
        addCard(Zone.HAND, caster, STRIX);
        addCard(Zone.BATTLEFIELD, caster, "Island");
        addCard(Zone.BATTLEFIELD, caster, "Swamp");
        addCard(Zone.HAND, opponent, "Brainstorm");
        switch (window) {
            case "countered":
                response = "Counterspell";
                addCard(Zone.BATTLEFIELD, opponent, "Island", 2);
                break;
            case "stifled":
                response = "Stifle";
                addCard(Zone.BATTLEFIELD, opponent, "Island");
                break;
            case "source-removed":
                response = "Disenchant";
                addCard(Zone.BATTLEFIELD, opponent, "Plains");
                addCard(Zone.BATTLEFIELD, opponent, "Forest");
                break;
            case "torpor-orb": addCard(Zone.BATTLEFIELD, opponent, "Torpor Orb"); break;
            case "notion-thief": addCard(Zone.BATTLEFIELD, opponent, "Notion Thief"); break;
            default: break;
        }
        if (response != null) addCard(Zone.HAND, opponent, response);
        runCode("record hand identity", 1, MAIN, caster, (info, actor, game) -> {
            Card card = game.getPlayer(caster.getId()).getHand().getCards(game).stream()
                    .filter(c -> c.getName().equals(STRIX)).findFirst().orElseThrow(AssertionError::new);
            body(card, game);
            strixId = card.getId();
            handVersion = card.getZoneChangeCounter(game);
        });
        castSpell(1, MAIN, caster, STRIX);
        runCode("record paid stack spell", 1, MAIN, caster, (info, actor, game) -> {
            assertEquals(1, game.getStack().size());
            Spell spell = (Spell) game.getStack().getFirst();
            assertEquals(strixId, spell.getSourceId());
            assertEquals(caster.getId(), spell.getControllerId());
            assertTrue(spell.getSpellAbility().getTargets().isEmpty());
            stackVersion = game.getState().getZoneChangeCounter(strixId);
            assertNotEquals(handVersion, stackVersion);
            body(spell.getCard(), game);
            List<String> funding = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(p -> p.getControllerId().equals(caster.getId()) && p.isLand(game) && p.isTapped())
                    .map(Card::getName).sorted().collect(Collectors.toList());
            assertEquals(Arrays.asList("Island", "Swamp"), funding);
            JsonObject paid = new JsonObject();
            paid.add("funding", JSON.toJsonTree(funding));
            paid.addProperty("mana_value", spell.getManaValue());
            paid.add("state", state(game));
            result.add("paid_stack", paid);
        });
        if (window.equals("countered")) {
            castSpell(1, MAIN, opponent, response, STRIX, STRIX);
        } else if (window.equals("stifled")) {
            waitStackResolved(1, MAIN, opponent, true);
            castSpell(1, MAIN, opponent, response, "stack ability (When {this} enters");
        } else if (window.equals("source-removed")) {
            castSpell(1, MAIN, opponent, response, STRIX, "When");
        }
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
    }

    @Test public void strix() throws Exception {
        caster = seat == 0 ? playerA : playerB;
        opponent = seat == 0 ? playerB : playerA;
        activePlayer = caster;
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, caster, "Ponder");
        addCard(Zone.LIBRARY, opponent, "Mountain");
        for (String key : Arrays.asList("paid_stack", "entry", "after_response", "combat")) {
            result.add(key, JsonNull.INSTANCE);
        }
        if (window.equals("combat")) combat();
        else castStrix();
        setStrictChooseMode(true);
        execute();

        assertTrue(currentGame.getStack().isEmpty());
        assertEquals(response != null, responseSeen);
        assertEquals(window.equals("combat"), result.get("paid_stack").isJsonNull());
        assertEquals(window.equals("combat") || window.equals("countered"), result.get("entry").isJsonNull());
        assertEquals(!(window.equals("source-removed") || window.equals("stifled")), result.get("after_response").isJsonNull());
        boolean removed = Arrays.asList("countered", "source-removed", "combat").contains(window);
        assertEquals(removed ? Zone.GRAVEYARD : Zone.BATTLEFIELD, currentGame.getState().getZone(strixId));
        int priorVersion = window.equals("countered") ? stackVersion : permanentVersion;
        assertEquals(!removed, priorVersion == currentGame.getState().getZoneChangeCounter(strixId));
        if (window.equals("combat")) assertNotNull(find(currentGame, GROUNDER));
        result.add("final", state(currentGame));
        String name = window + (seat == 0 ? "-One.json" : "-Two.json");
        Files.write(Paths.get(System.getProperty(IO + "output"), name),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
