package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.SpellAbility;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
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
import java.util.Locale;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiShootTheSheriffTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.sheriff.";
    private static final String SHERIFF = "Shoot the Sheriff";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final List<SubType> OUTLAWS = Arrays.asList(
            SubType.ASSASSIN, SubType.MERCENARY, SubType.PIRATE, SubType.ROGUE, SubType.WARLOCK);

    private final JsonObject window;
    private final int seat;
    private final JsonObject result = new JsonObject();
    private TestPlayer a;
    private TestPlayer b;
    private UUID handId;
    private UUID targetId;
    private int handStamp;
    private int targetStamp;
    private int stackStamp;
    private boolean sawResponseOnStack;

    public MagicAiShootTheSheriffTest(String name, JsonObject window, int seat) {
        this.window = window;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{0}, seat={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))), StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(input).getAsJsonArray().forEach(item -> {
            JsonObject row = item.getAsJsonObject();
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[]{row.get("name").getAsString(), row, seat});
        });
        return rows;
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override public boolean priority(Game game) {
            observeResponse(game);
            boolean acted = super.priority(game);
            observeResponse(game);
            return acted;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private String field(String name) {
        return window.get(name).getAsString();
    }

    private static Zone zone(String name) {
        return name.equals("Exile") ? Zone.EXILED : Zone.valueOf(name.toUpperCase(Locale.ROOT));
    }

    private void prepare(TestPlayer player, JsonArray entries) {
        entries.forEach(entry -> {
            JsonArray row = entry.getAsJsonArray();
            addCard(zone(row.get(1).getAsString()), player, row.get(0).getAsString());
        });
    }

    private Card hand(Game game) {
        return game.getPlayer(a.getId()).getHand().getCards(game).stream()
                .filter(card -> SHERIFF.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
    }

    private JsonArray targets(Game game) {
        SpellAbility spell = hand(game).getSpellAbility().copy();
        spell.setControllerId(a.getId());
        return JSON.toJsonTree(spell.getTargets().get(0).possibleTargets(a.getId(), spell, game).stream()
                .map(id -> game.getPermanent(id).getName()).sorted().collect(Collectors.toList())).getAsJsonArray();
    }

    private JsonObject board(Game game) {
        Permanent target = game.getPermanent(targetId);
        JsonObject state = new JsonObject();
        state.addProperty("target_present", target != null);
        if (target == null) {
            assertNotEquals(targetStamp, game.getState().getZoneChangeCounter(targetId));
            state.add("target_outlaw_types", JsonNull.INSTANCE);
        } else {
            assertEquals(targetStamp, target.getZoneChangeCounter(game));
            state.add("target_outlaw_types", JSON.toJsonTree(OUTLAWS.stream()
                    .filter(kind -> target.hasSubtype(kind, game))
                    .map(SubType::getDescription).collect(Collectors.toList())));
        }
        List<Player> players = Arrays.asList(game.getPlayer(a.getId()), game.getPlayer(b.getId()));
        state.add("graveyard", JSON.toJsonTree(players.stream().map(player -> player.getGraveyard().getCards(game)
                .stream().map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        state.add("exile", JSON.toJsonTree(players.stream().map(player -> game.getExile().getCardsOwned(game, player.getId())
                .stream().map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        state.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).collect(Collectors.toList())));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private void observeResponse(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN
                || !result.has("cast") || !window.has("response") || result.has("after_response")) return;
        if (!(game.getStack().getFirstOrNull() instanceof Spell)) return;
        Spell top = (Spell) game.getStack().getFirstOrNull();
        if (game.getStack().size() == 2 && field("response").equals(top.getName())) {
            assertEquals(b.getId(), top.getControllerId());
            assertEquals(targetId, top.getSpellAbility().getTargets().get(0).getFirstTarget());
            sawResponseOnStack = true;
        }
        if (sawResponseOnStack && game.getStack().size() == 1 && handId.equals(top.getSourceId())) {
            result.add("after_response", board(game));
        }
    }

    @Test
    public void sheriff() throws Exception {
        a = seat == 0 ? playerA : playerB;
        b = seat == 0 ? playerB : playerA;
        activePlayer = a;
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Forest", 2);
        addCard(Zone.LIBRARY, b, "Mountain");
        addCard(Zone.HAND, a, SHERIFF);
        addCard(Zone.HAND, b, "Ponder");
        prepare(a, window.getAsJsonArray("caster"));
        prepare(b, window.getAsJsonArray("opponent"));

        runCode("check initial target candidates", 1, MAIN, a, (info, player, game) -> {
            Card card = hand(game);
            handId = card.getId();
            handStamp = card.getZoneChangeCounter(game);
            Permanent target = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(p -> field("target").equals(p.getName())).findFirst().orElseThrow(AssertionError::new);
            targetId = target.getId();
            targetStamp = target.getZoneChangeCounter(game);
            JsonArray candidates = targets(game);
            assertEquals(window.get("initial_targets"), candidates);
            result.add("initial_targets", candidates);
        });
        if (window.has("before")) {
            if (field("before").equals("Nameless Inversion")) activateManaAbility(1, MAIN, a, "{T}: Add {B}");
            activateManaAbility(1, MAIN, a, "{T}: Add {U}");
            castSpell(1, MAIN, a, field("before"), field(window.has("before_target") ? "before_target" : "target"), true);
        }
        runCode("check current target candidates", 1, MAIN, a, (info, player, game) -> {
            assertTrue(game.getStack().isEmpty());
            JsonArray candidates = targets(game);
            assertEquals(window.get(window.has("ready_targets") ? "ready_targets" : "initial_targets"), candidates);
            result.add("ready_targets", candidates);
        });
        activateManaAbility(1, MAIN, a, "{T}: Add {B}");
        activateManaAbility(1, MAIN, a, "{T}: Add {U}");
        castSpell(1, MAIN, a, SHERIFF, field("target"));
        runCode("observe the paid spell", 1, MAIN, a, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            Spell spell = (Spell) game.getStack().peek();
            assertEquals(handId, spell.getSourceId());
            assertEquals(a.getId(), spell.getControllerId());
            stackStamp = game.getState().getZoneChangeCounter(handId);
            assertNotEquals(handStamp, stackStamp);
            assertTrue(spell.getCardType(game).contains(CardType.INSTANT));
            assertTrue(spell.getColor(game).isBlack() && spell.getColor(game).getColorCount() == 1);
            assertEquals(targetId, spell.getSpellAbility().getTargets().get(0).getFirstTarget());
            Permanent target = game.getPermanent(targetId);
            JsonObject row = new JsonObject();
            row.addProperty("target", target.getName());
            row.addProperty("controller", a.getId().equals(target.getControllerId()) ? "caster" : "opponent");
            row.addProperty("mana_value", spell.getManaValue());
            row.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
            row.addProperty("black_paid", spell.getStackAbility().getManaCostsToPay().getPayment().getBlack());
            row.addProperty("stack_size", game.getStack().size());
            result.add("cast", row);
        });
        if (window.has("response")) castSpell(1, MAIN, b, field("response"), field("target"), SHERIFF);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertTrue(result.has("cast"));
        assertEquals(window.has("response"), result.has("after_response"));
        if (!result.has("after_response")) result.add("after_response", JsonNull.INSTANCE);
        assertTrue(currentGame.getStack().isEmpty());
        assertEquals(zone(field("end_zone")), currentGame.getState().getZone(targetId));
        assertNotEquals(stackStamp, currentGame.getState().getZoneChangeCounter(handId));
        if (field("name").equals("graveyard-replacement")) {
            for (Card card : currentGame.getExile().getCardsOwned(currentGame, a.getId())) {
                assertEquals(1, card.getCounters(currentGame).getCount(CounterType.VOID));
            }
        }
        result.add("settled", board(currentGame));
        String file = field("name") + (seat == 0 ? "-One.json" : "-Two.json");
        Files.write(Paths.get(System.getProperty(IO + "output"), file), JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
