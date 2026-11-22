package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.effects.common.ChooseACardNameEffect;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.events.TableEvent;
import mage.game.stack.Spell;
import mage.players.Player;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiCabalTherapyTest extends CardTestPlayerBase {
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String THERAPY = "Cabal Therapy";
    private static final String SACRIFICE = "Grizzly Bears";
    private final JsonObject input;
    private final int seat;

    public MagicAiCabalTherapyTest(String name, JsonObject input, int seat) {
        this.input = input;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{0}, seat {2}")
    public static List<Object[]> windows() throws Exception {
        Path source = Paths.get(System.getProperty("magicai.cabal.input"));
        List<Object[]> rows = new ArrayList<Object[]>();
        for (JsonElement row : JsonParser.parseString(new String(Files.readAllBytes(source), StandardCharsets.UTF_8)).getAsJsonArray()) {
            JsonObject input = row.getAsJsonObject();
            rows.add(new Object[]{input.get("name").getAsString(), input, 0});
            rows.add(new Object[]{input.get("name").getAsString(), input, 1});
        }
        return rows;
    }

    @Test public void therapy() throws Exception {
        TestPlayer actor = seat == 0 ? playerA : playerB;
        TestPlayer opponent = seat == 0 ? playerB : playerA;
        activePlayer = actor;
        skipInitShuffling();
        setStrictChooseMode(true);
        boolean flashback = input.get("origin").getAsString().equals("Graveyard");
        boolean selfTarget = input.get("self_target").getAsBoolean();
        TestPlayer target = selfTarget ? actor : opponent;
        String choice = input.get("chosen").isJsonNull() ? null : input.get("chosen").getAsString();
        String response = input.has("response") ? input.get("response").getAsString() : null;
        addCard(flashback ? Zone.GRAVEYARD : Zone.HAND, actor, THERAPY);
        addCard(Zone.BATTLEFIELD, actor, "Swamp");
        addCard(Zone.BATTLEFIELD, actor, SACRIFICE);
        addCard(Zone.BATTLEFIELD, opponent, "Island", 3);
        for (JsonElement card : input.getAsJsonArray("hand")) addCard(Zone.HAND, target, card.getAsString());
        if (response != null) addCard(Zone.HAND, opponent, response);

        JsonObject result = new JsonObject();
        UUID[] physical = new UUID[1];
        int[] counters = new int[2];
        List<String> revealed = new ArrayList<>();
        currentGame.addTableEventListener(event -> {
            if (event.getEventType() == TableEvent.EventType.INFO && event.getMessage().contains(" reveals ")) {
                Game game = currentGame;
                assertTrue(revealed.isEmpty());
                assertEquals(choice, game.getState().getValue(physical[0].toString() + ChooseACardNameEffect.INFO_KEY));
                // XMage clears the revealed-card window by the next priority checkpoint.
                revealed.addAll(game.getState().getRevealed().values().stream()
                        .flatMap(cards -> cards.getCards(game).stream()).map(Card::getName)
                        .sorted().collect(Collectors.toList()));
            }
        });
        runCode("Therapy before announcement", 1, MAIN, actor, (info, player, game) -> {
            physical[0] = (flashback ? player.getGraveyard() : player.getHand()).getCards(game).stream()
                    .filter(card -> card.getName().equals(THERAPY)).findFirst().orElseThrow(() -> new AssertionError(THERAPY)).getId();
            counters[0] = game.getState().getZoneChangeCounter(physical[0]);
        });
        if (flashback) {
            activateAbility(1, MAIN, actor, "Flashback", target);
            setChoice(actor, SACRIFICE);
        } else {
            activateManaAbility(1, MAIN, actor, "{T}: Add {B}", 1);
            castSpell(1, MAIN, actor, THERAPY, target);
        }
        if (choice != null) setChoice(actor, choice);
        runCode("Therapy on the stack", 1, MAIN, actor, (info, player, game) -> {
            Spell spell = game.getStack().stream().filter(Spell.class::isInstance).map(Spell.class::cast)
                    .filter(item -> item.getName().equals(THERAPY)).findFirst().orElseThrow(() -> new AssertionError(THERAPY));
            assertEquals(physical[0], spell.getCard().getId());
            counters[1] = game.getState().getZoneChangeCounter(physical[0]);
            assertNotEquals(counters[0], counters[1]);
            assertNull(game.getState().getValue(physical[0].toString() + ChooseACardNameEffect.INFO_KEY));
            assertTrue(game.getState().getRevealed().values().isEmpty());
            JsonObject stack = new JsonObject();
            stack.addProperty("self_target", player.getId().equals(spell.getSpellAbility().getTargets().getFirstTarget()));
            stack.addProperty("mana_value", spell.getManaValue());
            stack.addProperty("mana_paid", spell.getSpellAbility().getManaCostsToPay().getPayment().count());
            stack.addProperty("sacrificed", names(player.getGraveyard(), game).contains(SACRIFICE));
            result.add("stack", stack);
        });
        if (response != null) {
            // Cast the front of the modal card. TestPlayer matches the face by its printed name.
            castSpell(1, MAIN, opponent, response, THERAPY);
        }
        waitStackResolved(1, MAIN, actor);
        runCode("Therapy after the stack clears", 1, MAIN, actor, (info, player, game) -> {
            assertNotEquals(counters[1], game.getState().getZoneChangeCounter(physical[0]));
            Player handOwner = game.getPlayer(target.getId());
            Zone destination = game.getState().getZone(physical[0]);
            String chosen = (String) game.getState().getValue(physical[0].toString() + ChooseACardNameEffect.INFO_KEY);
            assertEquals(choice, chosen);
            Gson gson = new Gson();
            result.addProperty("destination", destination == Zone.EXILED ? "EXILE" : destination.name());
            result.addProperty("named", chosen);
            result.add("revealed", gson.toJsonTree(revealed));
            result.add("hand", gson.toJsonTree(names(handOwner.getHand(), game)));
            result.add("discarded", gson.toJsonTree(names(handOwner.getGraveyard(), game).stream()
                    .filter(card -> !card.equals(THERAPY) && !card.equals(response)).collect(Collectors.toList())));
        });
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        Files.write(Paths.get(System.getProperty("magicai.cabal.output"),
                input.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")),
                result.toString().getBytes(StandardCharsets.UTF_8));
    }

    private static List<String> names(Cards cards, Game game) {
        return cards.getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList());
    }
}
