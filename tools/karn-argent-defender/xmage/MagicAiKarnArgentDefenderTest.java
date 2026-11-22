package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.MageObject;
import mage.abilities.ActivatedAbility;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.SuperType;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackAbility;
import mage.players.Player;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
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

/** Headless authored windows using the unmodified printed card and XMage scripts. */
@RunWith(Parameterized.class)
public class MagicAiKarnArgentDefenderTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.karn.";
    private static final String KARN = "Karn, Argent Defender";
    private static final String KARAKAS = "Karakas";
    private static final String WARDEN = "Essence Warden";
    private static final String SUPPLIER = "Stitcher's Supplier";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final JsonObject window;
    private final int seat;
    private final JsonObject result = new JsonObject();
    private TestPlayer a;
    private TestPlayer b;
    private String probe;
    private UUID karnId;
    private int handStamp;
    private int stackStamp;
    private int battlefieldStamp;

    public MagicAiKarnArgentDefenderTest(JsonObject window, int seat) {
        this.window = window;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{index}, seat={1}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))),
                StandardCharsets.UTF_8);
        JsonParser.parseString(input).getAsJsonArray().forEach(window -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[]{window.getAsJsonObject(), seat});
        });
        return rows;
    }

    private static Card hand(Player owner, String name, Game game) {
        return owner.getHand().getCards(game).stream().filter(c -> c.getName().equals(name))
                .findFirst().orElseThrow(AssertionError::new);
    }

    private static Permanent permanent(Player controller, String name, Game game) {
        return game.getBattlefield().getAllActivePermanents(controller.getId()).stream()
                .filter(c -> c.getName().equals(name)).findFirst().orElseThrow(AssertionError::new);
    }

    private static JsonObject printed(MageObject karn, Game game) {
        assertEquals(KARN, karn.getName());
        assertTrue(karn.getCardType(game).containsAll(Arrays.asList(CardType.ARTIFACT, CardType.CREATURE)));
        assertTrue(karn.getSuperType(game).contains(SuperType.LEGENDARY));
        assertTrue(karn.getSubtype(game).contains(SubType.GOLEM));
        assertEquals(1, karn.getPower().getValue());
        assertEquals(3, karn.getToughness().getValue());
        assertEquals(2, karn.getManaValue());
        assertTrue(karn.getColor(game).isColorless());
        JsonObject row = new JsonObject();
        row.add("types", JSON.toJsonTree(karn.getCardType(game).stream().map(CardType::toString)
                .sorted().collect(Collectors.toList())));
        row.add("supertypes", JSON.toJsonTree(karn.getSuperType(game).stream().map(SuperType::toString)
                .sorted().collect(Collectors.toList())));
        row.add("subtypes", JSON.toJsonTree(karn.getSubtype(game).stream().map(SubType::getDescription)
                .sorted().collect(Collectors.toList())));
        row.add("stats", JSON.toJsonTree(Arrays.asList(karn.getPower().getValue(), karn.getToughness().getValue())));
        row.addProperty("mana_value", karn.getManaValue());
        row.addProperty("colorless", karn.getColor(game).isColorless());
        return row;
    }

    private JsonObject state(Game game) {
        assertTrue(game.getStack().isEmpty());
        Player p = game.getPlayer(a.getId());
        JsonObject row = new JsonObject();
        row.add("life", JSON.toJsonTree(Arrays.asList(p.getLife(), game.getPlayer(b.getId()).getLife())));
        row.addProperty("caster_library", p.getLibrary().size());
        row.addProperty("probe_battlefield", game.getBattlefield().getAllActivePermanents(p.getId()).stream()
                .filter(c -> c.getName().equals(probe)).count());
        row.addProperty("probe_graveyard", p.getGraveyard().getCards(game).stream()
                .filter(c -> c.getName().equals(probe)).count());
        return row;
    }

    private void captureTriggers(String label) {
        waitStackResolved(1, MAIN, a, true);
        runCode("capture immediate triggers for " + label, 1, MAIN, a, (info, player, game) -> {
            List<String> triggers = new ArrayList<>();
            game.getStack().forEach(item -> {
                assertTrue(item instanceof StackAbility);
                StackAbility ability = (StackAbility) item;
                assertTrue(ability.isTriggeredAbility());
                MageObject source = ability.getSourcePermanentOrLKI(game);
                assertNotNull(source);
                String role = player.getId().equals(ability.getControllerId()) ? "caster" : "opponent";
                triggers.add(role + ":" + source.getName());
            });
            triggers.sort(String::compareTo);
            JsonObject row = new JsonObject();
            row.add("triggers", JSON.toJsonTree(triggers));
            result.add(label, row);
        });
        waitStackResolved(1, MAIN, a);
        runCode("capture resolved state for " + label, 1, MAIN, a, (info, player, game) ->
                result.getAsJsonObject(label).add("state", state(game)));
    }

    private void tap(String land) {
        String mana;
        switch (land) {
            case "Forest": mana = "G"; break;
            case "Swamp": mana = "B"; break;
            case "Mountain": mana = "R"; break;
            default: throw new AssertionError("unexpected funding land " + land);
        }
        activateManaAbility(1, MAIN, a, "{T}: Add {" + mana + "}");
    }

    private void castProbe(String label) {
        window.getAsJsonArray("lands").forEach(land -> tap(land.getAsString()));
        castSpell(1, MAIN, a, probe);
        captureTriggers(label);
    }

    @Test
    public void karn() throws Exception {
        a = seat == 0 ? playerA : playerB;
        b = seat == 0 ? playerB : playerA;
        activePlayer = a;
        probe = window.get("spell").getAsString();
        skipInitShuffling();
        for (TestPlayer player : Arrays.asList(a, b)) {
            removeAllCardsFromLibrary(player);
            addCard(Zone.LIBRARY, player, player == a ? "Island" : "Forest", 8);
            addCard(Zone.BATTLEFIELD, player, WARDEN);
        }
        addCard(Zone.HAND, b, "Ponder");
        addCard(Zone.HAND, a, KARN);
        addCard(Zone.BATTLEFIELD, a, KARAKAS);
        addCard(Zone.BATTLEFIELD, a, "Mountain", 2);
        addCard(Zone.HAND, a, probe, 2);
        window.getAsJsonArray("lands").forEach(land -> addCard(Zone.BATTLEFIELD, a, land.getAsString(), 2));
        if (window.has("removal")) {
            addCard(Zone.HAND, a, window.get("removal").getAsString());
            addCard(Zone.BATTLEFIELD, a, "Mountain");
        }

        runCode("record Karn's hand identity", 1, MAIN, a, (info, player, game) -> {
            Card karn = hand(player, KARN, game);
            karnId = karn.getId();
            handStamp = karn.getZoneChangeCounter(game);
        });
        tap("Mountain");
        tap("Mountain");
        castSpell(1, MAIN, a, KARN);
        runCode("observe the paid spell", 1, MAIN, a, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            Spell spell = (Spell) game.getStack().peek();
            assertEquals(karnId, spell.getSourceId());
            assertEquals(player.getId(), spell.getControllerId());
            stackStamp = game.getState().getZoneChangeCounter(karnId);
            assertNotEquals(handStamp, stackStamp);
            JsonObject row = new JsonObject();
            row.add("printed", printed(spell, game));
            row.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
            row.addProperty("targets", spell.getStackAbility().getTargets().size());
            result.add("cast", row);
        });
        waitStackResolved(1, MAIN, a, true);
        runCode("observe Karn after its own entry", 1, MAIN, a, (info, player, game) -> {
            Permanent karn = game.getPermanent(karnId);
            assertNotNull(karn);
            assertEquals(player.getId(), karn.getControllerId());
            battlefieldStamp = karn.getZoneChangeCounter(game);
            assertNotEquals(stackStamp, battlefieldStamp);
            JsonObject row = new JsonObject();
            row.add("printed", printed(karn, game));
            row.add("state", state(game));
            result.add("resolved", row);
        });

        castProbe("under");
        if (window.has("removal")) {
            tap("Mountain");
            castSpell(1, MAIN, a, window.get("removal").getAsString(), probe);
            captureTriggers("death");
        }

        runCode("check Karakas's legal target set", 1, MAIN, a, (info, player, game) -> {
            Permanent karakas = permanent(player, KARAKAS, game);
            ActivatedAbility ability = karakas.getAbilities(game).getActivatedAbilities(Zone.BATTLEFIELD).stream()
                    .filter(candidate -> !candidate.isManaAbility()).findFirst().orElseThrow(AssertionError::new);
            assertEquals(1, ability.getTargets().size());
            assertEquals(java.util.Collections.singleton(karnId),
                    ability.getTargets().get(0).possibleTargets(player.getId(), ability, game));
        });
        activateAbility(1, MAIN, a, "{T}: Return target legendary creature", KARN);
        runCode("record the activated ability before resolution", 1, MAIN, a, (info, player, game) -> {
            StackAbility ability = (StackAbility) game.getStack().peek();
            assertNotNull(ability);
            assertEquals(1, game.getStack().size());
            assertEquals(karnId, ability.getFirstTarget());
            Permanent karn = game.getPermanent(karnId);
            assertEquals(battlefieldStamp, karn.getZoneChangeCounter(game));
            JsonObject row = new JsonObject();
            row.addProperty("target", karn.getName());
            row.addProperty("karakas_tapped", permanent(player, KARAKAS, game).isTapped());
            result.add("return", row);
        });
        waitStackResolved(1, MAIN, a, true);
        runCode("observe the returned card", 1, MAIN, a, (info, player, game) -> {
            assertTrue(game.getStack().isEmpty());
            assertNull(game.getPermanent(karnId));
            Card returned = hand(player, KARN, game);
            assertEquals(karnId, returned.getId());
            assertNotEquals(battlefieldStamp, returned.getZoneChangeCounter(game));
            result.getAsJsonObject("return").addProperty("karn_returned", true);
        });
        if (probe.equals(SUPPLIER)) setChoice(a, WARDEN);
        castProbe("restored");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertTrue(result.getAsJsonObject("restored").has("state"));
        Files.write(Paths.get(System.getProperty(IO + "output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
