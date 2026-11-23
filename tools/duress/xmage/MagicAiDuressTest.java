package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.Mana;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.stack.Spell;
import mage.players.Player;
import mage.target.TargetCard;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collection;
import java.util.Collections;
import java.util.List;
import java.util.Set;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiDuressTest extends CardTestPlayerBase {
    private static final String DURESS = "Duress";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final Gson GSON = new Gson();
    private final JsonObject input;
    private final int seat;
    private List<String> revealed = Collections.emptyList();
    private JsonObject choice;

    public MagicAiDuressTest(String name, JsonObject input, int seat) {
        this.input = input;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{0}, seat {2}")
    public static List<Object[]> windows() throws Exception {
        Path path = Paths.get(System.getProperty("magicai.duress.input"));
        JsonArray input = JsonParser.parseString(
                new String(Files.readAllBytes(path), StandardCharsets.UTF_8)).getAsJsonArray();
        List<Object[]> rows = new ArrayList<>();
        for (JsonElement row : input) {
            JsonObject window = row.getAsJsonObject();
            for (int seat = 0; seat < 2; seat++) {
                rows.add(new Object[]{window.get("name").getAsString(), window, seat});
            }
        }
        return rows;
    }

    private UUID casterId() {
        return (seat == 0 ? playerA : playerB).getId();
    }

    private static final class TracePlayer extends TestPlayer {
        private final MagicAiDuressTest trace;

        TracePlayer(String name, RangeOfInfluence range, MagicAiDuressTest trace) {
            super(new TestComputerPlayer(name, range));
            this.trace = trace;
        }

        TracePlayer(TracePlayer other) {
            super(other);
            trace = other.trace;
        }

        @Override public TestPlayer copy() {
            return new TracePlayer(this);
        }

        @Override public void revealCards(String title, Cards cards, Game game) {
            assertNotEquals(trace.casterId(), getId());
            assertTrue(trace.revealed.isEmpty());
            assertEquals(names(getHand().getCards(game)), names(cards.getCards(game)));
            super.revealCards(title, cards, game);
            trace.revealed = game.getState().getRevealed().values().stream()
                    .flatMap(shown -> shown.getCards(game).stream()).map(Card::getName)
                    .sorted().collect(Collectors.toList());
            assertEquals(names(cards.getCards(game)), trace.revealed);
        }

        @Override public boolean choose(Outcome outcome, Cards cards, TargetCard target,
                Ability source, Game game) {
            if (!DURESS.equals(game.getCard(source.getSourceId()).getName())) {
                return super.choose(outcome, cards, target, source, game);
            }
            assertEquals(trace.casterId(), getId());
            assertNull(trace.choice);
            assertFalse(trace.revealed.isEmpty());
            assertEquals(trace.revealed, names(cards.getCards(game)));
            assertEquals(1, target.getMinNumberOfTargets());
            assertEquals(1, target.getMaxNumberOfTargets());
            List<String> candidates = new ArrayList<>();
            for (UUID id : cards) {
                if (target.canTarget(getId(), id, source, cards, game)) {
                    candidates.add(game.getCard(id).getName());
                }
            }
            candidates.sort(String::compareTo);
            assertTrue(super.choose(outcome, cards, target, source, game));
            assertEquals(1, target.getTargets().size());
            trace.choice = new JsonObject();
            trace.choice.addProperty("actor", "caster");
            trace.choice.addProperty("minimum", target.getMinNumberOfTargets());
            trace.choice.addProperty("maximum", target.getMaxNumberOfTargets());
            trace.choice.add("candidates", GSON.toJsonTree(candidates));
            trace.choice.addProperty("selected", game.getCard(target.getFirstTarget()).getName());
            return true;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new TracePlayer(name, range, this);
    }

    @Test public void duress() throws Exception {
        TestPlayer caster = seat == 0 ? playerA : playerB;
        TestPlayer opponent = seat == 0 ? playerB : playerA;
        activePlayer = caster;
        skipInitShuffling();
        setStrictChooseMode(true);
        String selected = input.get("choose").isJsonNull() ? null : input.get("choose").getAsString();
        boolean voidwalker = input.has("voidwalker") && input.get("voidwalker").getAsBoolean();
        addCard(Zone.HAND, caster, DURESS);
        addCard(Zone.HAND, caster, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, caster, "Swamp");
        addCard(Zone.BATTLEFIELD, opponent, "Island", 2);
        for (JsonElement name : input.getAsJsonArray("hand")) addCard(Zone.HAND, opponent, name.getAsString());
        if (voidwalker) addCard(Zone.BATTLEFIELD, caster, "Dauthi Voidwalker");

        JsonObject result = new JsonObject();
        JsonObject cast = new JsonObject();
        UUID[] physical = new UUID[1];
        int[] castCounter = new int[1];
        runCode("Duress before announcement", 1, MAIN, caster, (info, player, game) -> {
            Card card = player.getHand().getCards(game).stream()
                    .filter(item -> DURESS.equals(item.getName())).findFirst().orElseThrow(AssertionError::new);
            physical[0] = card.getId();
            castCounter[0] = card.getZoneChangeCounter(game);
            Ability spell = card.getSpellAbility();
            Set<UUID> targets = spell.getTargets().get(0).possibleTargets(player.getId(), spell, game);
            assertEquals(Collections.singleton(opponent.getId()), targets);
            cast.add("legal_targets", GSON.toJsonTree(targets.stream()
                    .map(target -> target.equals(player.getId()) ? "caster" : "opponent")
                    .collect(Collectors.toList())));
        });
        activateManaAbility(1, MAIN, caster, "{T}: Add {B}", 1);
        castSpell(1, MAIN, caster, DURESS, opponent);
        if (selected != null) setChoice(caster, selected);
        runCode("Duress on the stack", 1, MAIN, caster, (info, player, game) -> {
            Spell spell = (Spell) game.getStack().peek();
            assertEquals(DURESS, spell.getName());
            assertEquals(physical[0], spell.getCard().getId());
            int stacked = spell.getCard().getZoneChangeCounter(game);
            assertNotEquals(castCounter[0], stacked);
            castCounter[0] = stacked;
            assertEquals(opponent.getId(), spell.getSpellAbility().getTargets().getFirstTarget());
            Mana payment = spell.getSpellAbility().getManaCostsToPay().getPayment();
            assertEquals(1, payment.getBlack());
            assertTrue(revealed.isEmpty());
            assertNull(choice);
            cast.addProperty("target", "opponent");
            cast.addProperty("mana_value", spell.getManaValue());
            cast.addProperty("mana_paid", payment.count());
            result.add("stack", cast);
        });
        if (input.has("response")) {
            String response = input.get("response").getAsString();
            if (response.equals("Counterspell")) {
                castSpell(1, MAIN, opponent, response, DURESS);
            } else {
                castSpell(1, MAIN, opponent, response);
            }
        }
        waitStackResolved(1, MAIN, caster);
        runCode("Duress after resolution", 1, MAIN, caster, (info, player, game) -> {
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(physical[0]));
            assertNotEquals(castCounter[0], game.getState().getZoneChangeCounter(physical[0]));
            assertEquals(selected, choice == null ? null : choice.get("selected").getAsString());
            Player other = game.getPlayer(opponent.getId());
            if (voidwalker) {
                Card exiled = game.getExile().getCardsOwned(game, other.getId()).stream()
                        .filter(card -> card.getName().equals(selected)).findFirst().orElseThrow(AssertionError::new);
                assertEquals(Zone.EXILED, game.getState().getZone(exiled.getId()));
                assertEquals(1, exiled.getCounters(game).getCount(CounterType.VOID));
            }
            result.add("revealed", GSON.toJsonTree(revealed));
            result.add("choice", choice);
            result.add("caster", zones(player, game));
            result.add("opponent", zones(other, game));
            result.add("life", GSON.toJsonTree(Arrays.asList(player.getLife(), other.getLife())));
        });
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertTrue(result.has("opponent"));
        Files.write(Paths.get(System.getProperty("magicai.duress.output"),
                input.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")),
                result.toString().getBytes(StandardCharsets.UTF_8));
    }

    private static List<String> names(Collection<Card> cards) {
        return cards.stream().map(Card::getName).sorted().collect(Collectors.toList());
    }

    private static JsonObject zones(Player player, Game game) {
        JsonObject result = new JsonObject();
        result.add("hand", GSON.toJsonTree(names(player.getHand().getCards(game))));
        result.add("graveyard", GSON.toJsonTree(names(player.getGraveyard().getCards(game))));
        result.add("exile", GSON.toJsonTree(names(game.getExile().getCardsOwned(game, player.getId()))));
        return result;
    }
}
