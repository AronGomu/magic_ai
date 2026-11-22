package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.Mana;
import mage.ObjectColor;
import mage.abilities.keyword.TrampleAbility;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.SuperType;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.players.Player;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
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

@RunWith(Parameterized.class)
public class MagicAiHogaakTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.hogaak.";
    private static final String HOGAAK = "Hogaak, Arisen Necropolis";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final JsonObject row;
    private final int seat;

    public MagicAiHogaakTest(JsonObject row, int seat) {
        this.row = row;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{index}, seat={1}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))),
                StandardCharsets.UTF_8);
        JsonParser.parseString(input)
                .getAsJsonArray().forEach(window -> {
                    for (int seat : new int[]{0, 1}) rows.add(new Object[]{window.getAsJsonObject(), seat});
                });
        return rows;
    }

    private List<String> names(String key) {
        List<String> names = new ArrayList<>();
        row.getAsJsonArray(key).forEach(card -> names.add(card.getAsString()));
        return names;
    }

    private static JsonObject checkpoint(Player actor, Player other, Game game) {
        JsonObject state = new JsonObject();
        Mana mana = actor.getManaPool().getMana();
        state.add("floating_black_green", JSON.toJsonTree(Arrays.asList(mana.getBlack(), mana.getGreen())));
        state.add("tapped", JSON.toJsonTree(Arrays.asList(actor, other).stream()
                .map(player -> game.getBattlefield().getAllActivePermanents(player.getId()).stream()
                        .filter(card -> card.isCreature(game) && card.isTapped())
                        .map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        state.add("graveyard", JSON.toJsonTree(Arrays.asList(actor, other).stream()
                .map(player -> player.getGraveyard().getCards(game).stream().map(Card::getName)
                        .sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        state.add("exile", JSON.toJsonTree(Arrays.asList(actor, other).stream()
                .map(player -> game.getExile().getAllCards(game).stream()
                        .filter(card -> card.getOwnerId().equals(player.getId())).map(Card::getName)
                        .sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        return state;
    }

    @Test
    public void hogaak() throws Exception {
        TestPlayer actor = seat == 0 ? playerA : playerB;
        TestPlayer other = seat == 0 ? playerB : playerA;
        activePlayer = actor;
        skipInitShuffling();
        boolean fromHand = row.get("origin").getAsString().equals("Hand");
        addCard(fromHand ? Zone.HAND : Zone.GRAVEYARD, actor, HOGAAK);
        for (String name : names("convoke")) addCard(Zone.BATTLEFIELD, actor, name);
        for (String name : names("graveyard")) addCard(Zone.GRAVEYARD, actor, name);
        addCard(Zone.BATTLEFIELD, other, "Grizzly Bears");
        addCard(Zone.GRAVEYARD, other, "Ponder");
        addCard(Zone.HAND, other, "Brainstorm");
        addCard(Zone.BATTLEFIELD, actor, "Swamp");
        addCard(Zone.BATTLEFIELD, actor, "Forest");
        if (row.get("taxed").getAsBoolean()) {
            addCard(Zone.BATTLEFIELD, other, "Damping Sphere");
            addCard(Zone.HAND, actor, "Tormod's Crypt");
            castSpell(1, MAIN, actor, "Tormod's Crypt");
            waitStackResolved(1, MAIN, actor);
        }

        activateManaAbility(1, MAIN, actor, "{T}: Add {B}");
        activateManaAbility(1, MAIN, actor, "{T}: Add {G}");
        UUID[] physical = new UUID[1];
        int[] stamps = new int[2];
        JsonObject result = new JsonObject();
        result.addProperty("origin", row.get("origin").getAsString());
        runCode("observe Hogaak in its origin", 1, MAIN, actor, (info, player, game) -> {
            Cards cards = fromHand ? player.getHand() : player.getGraveyard();
            Card card = cards.getCards(game).stream().filter(c -> c.getName().equals(HOGAAK))
                    .findFirst().orElseThrow(AssertionError::new);
            physical[0] = card.getId();
            stamps[0] = card.getZoneChangeCounter(game);
        });
        castSpell(1, MAIN, actor, HOGAAK);
        addTarget(actor, String.join("^", names("convoke")));
        for (String name : names("delve")) setChoice(actor, name);
        runCode("observe Hogaak on the stack", 1, MAIN, actor, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            Spell spell = (Spell) game.getStack().peek();
            assertEquals(physical[0], spell.getSourceId());
            assertEquals(player.getId(), spell.getControllerId());
            assertTrue(spell.getStackAbility().getTargets().isEmpty());
            stamps[1] = game.getState().getZoneChangeCounter(physical[0]);
            assertNotEquals(stamps[0], stamps[1]);
            JsonObject state = checkpoint(player, game.getPlayer(other.getId()), game);
            state.addProperty("mana_value", spell.getManaValue());
            result.add("stack", state);
        });
        waitStackResolved(1, MAIN, actor);
        runCode("observe Hogaak after resolution", 1, MAIN, actor, (info, player, game) -> {
            assertTrue(game.getStack().isEmpty());
            Permanent permanent = game.getPermanent(physical[0]);
            assertNotNull(permanent);
            assertEquals(player.getId(), permanent.getControllerId());
            assertFalse(permanent.isTapped());
            assertNotEquals(stamps[1], permanent.getZoneChangeCounter(game));
            JsonObject state = checkpoint(player, game.getPlayer(other.getId()), game);
            state.addProperty("power", permanent.getPower().getValue());
            state.addProperty("toughness", permanent.getToughness().getValue());
            state.addProperty("trample", permanent.getAbilities(game).stream().anyMatch(TrampleAbility.class::isInstance));
            state.addProperty("legendary", permanent.getSuperType(game).contains(SuperType.LEGENDARY));
            state.addProperty("avatar", permanent.getSubtype(game).contains(SubType.AVATAR));
            ObjectColor colors = permanent.getColor(game);
            state.addProperty("black_green", colors.isBlack() && colors.isGreen());
            result.add("resolved", state);
        });
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertTrue(result.has("resolved"));
        Files.write(Paths.get(System.getProperty(IO + "output"),
                row.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
