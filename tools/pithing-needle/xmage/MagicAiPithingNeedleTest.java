package org.mage.test.magicai;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.Mana;
import mage.abilities.effects.common.ChooseACardNameEffect;
import mage.constants.AbilityWord;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.counters.CounterType;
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
import java.nio.file.Path;
import java.nio.file.Paths;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.UUID;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiPithingNeedleTest extends CardTestPlayerBase {
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final PhaseStep COMBAT = PhaseStep.BEGIN_COMBAT;
    private static final PhaseStep LATE = PhaseStep.POSTCOMBAT_MAIN;
    private static final String NEEDLE = "Pithing Needle";
    private static final String KARAKAS = "Karakas";
    private static final String BOSEIJU = "Boseiju, Who Endures";
    private static final String PETAL = "Lotus Petal";
    private static final String FRONT = "Tamiyo, Inquisitive Student";
    private static final String BACK = "Tamiyo, Seasoned Scholar";
    private final JsonObject input;
    private final String name;
    private final int seat;

    public MagicAiPithingNeedleTest(String name, JsonObject input, int seat) {
        this.name = name;
        this.input = input;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{0}, seat {2}")
    public static List<Object[]> windows() throws Exception {
        Path fixture = Paths.get(System.getProperty("magicai.needle.input"));
        List<Object[]> rows = new ArrayList<Object[]>();
        for (JsonElement window : JsonParser.parseString(new String(Files.readAllBytes(fixture), StandardCharsets.UTF_8)).getAsJsonArray()) {
            JsonObject input = window.getAsJsonObject();
            String key = input.get("name").getAsString();
            rows.add(new Object[]{key, input, 0});
            rows.add(new Object[]{key, input, 1});
        }
        return rows;
    }

    @Test public void needle() throws Exception {
        TestPlayer actor = seat == 0 ? playerA : playerB;
        TestPlayer opponent = seat == 0 ? playerB : playerA;
        activePlayer = actor;
        skipInitShuffling();
        setStrictChooseMode(true);
        prepare(actor, input.getAsJsonArray("actor"));
        prepare(opponent, input.getAsJsonArray("opponent"));
        JsonObject result = new JsonObject();
        castNeedle(actor, result);
        switch (name) {
            case "mixed-karakas": mixedKarakas(actor, opponent, result); break;
            case "hand-channel": handChannel(actor, opponent, result); break;
            case "named-static": namedStatic(actor, opponent, result); break;
            case "current-face": currentFace(actor, opponent, result); break;
            default: throw new IllegalArgumentException(name);
        }
        Files.write(Paths.get(System.getProperty("magicai.needle.output"),
                name + (seat == 0 ? "-One.json" : "-Two.json")), result.toString().getBytes(StandardCharsets.UTF_8));
    }

    private void prepare(TestPlayer player, JsonArray objects) {
        removeAllCardsFromLibrary(player);
        for (JsonElement item : objects) {
            JsonObject object = item.getAsJsonObject();
            int count = object.has("count") ? object.get("count").getAsInt() : 1;
            Zone zone = Zone.valueOf(object.get("zone").getAsString().toUpperCase(Locale.ROOT));
            addCard(zone, player, object.get("card").getAsString(), count);
        }
    }

    private static Permanent permanent(Game game, Player player, String name) {
        return game.getBattlefield().getAllActivePermanents(player.getId()).stream()
                .filter(card -> card.getName().equals(name)).findFirst().orElseThrow(() -> new AssertionError(name));
    }

    private static UUID handCard(Game game, Player player, String name) {
        return player.getHand().getCards(game).stream().filter(card -> card.getName().equals(name))
                .findFirst().orElseThrow(() -> new AssertionError(name)).getId();
    }

    private static boolean activation(Game game, Player player, UUID source) {
        return player.getPlayable(game, true).stream()
                .anyMatch(ability -> ability.isActivatedAbility() && !ability.isManaAbility()
                        && ability.getSourceId().equals(source));
    }

    private static Spell stackSpell(Game game, String name) {
        return game.getStack().stream().filter(Spell.class::isInstance).map(Spell.class::cast)
                .filter(s -> s.getName().equals(name)).findFirst().orElseThrow(() -> new AssertionError(name));
    }

    private void castNeedle(TestPlayer actor, JsonObject result) {
        UUID[] physical = new UUID[1];
        int[] counters = new int[2];
        String chosen = input.get("chosen").getAsString();
        runCode("Needle in hand", 1, MAIN, actor, (info, player, game) -> {
            physical[0] = handCard(game, player, NEEDLE);
            counters[0] = game.getState().getZoneChangeCounter(physical[0]);
            beforeEntry(result, "before", game, player);
        });
        String funding;
        switch (name) {
            case "named-static": funding = "{R}"; break;
            case "current-face": funding = "{U}"; break;
            default: funding = "{G}"; break;
        }
        activateManaAbility(1, MAIN, actor, "{T}: Add " + funding, 1);
        castSpell(1, MAIN, actor, NEEDLE);
        setChoice(actor, chosen);
        runCode("Needle on stack", 1, MAIN, actor, (info, player, game) -> {
            Spell spell = stackSpell(game, NEEDLE);
            assertEquals(physical[0], spell.getCard().getId());
            counters[1] = game.getState().getZoneChangeCounter(physical[0]);
            assertNotEquals(counters[0], counters[1]);
            assertNull(game.getState().getValue(physical[0].toString() + ChooseACardNameEffect.INFO_KEY));
            JsonObject stack = new JsonObject();
            stack.addProperty("mana_value", spell.getManaValue());
            stack.addProperty("colorless", spell.getCard().getColor(game).isColorless());
            stack.addProperty("artifact", spell.getCard().getCardType(game).contains(CardType.ARTIFACT));
            stack.addProperty("mana_paid", payment(spell));
            result.add("stack", stack);
            beforeEntry(result, "on_stack", game, player);
        });
        waitStackResolved(1, MAIN, actor);
        runCode("Needle entered with a name", 1, MAIN, actor, (info, player, game) -> {
            Permanent needle = permanent(game, player, NEEDLE);
            assertEquals(physical[0], needle.getId());
            assertNotEquals(counters[1], game.getState().getZoneChangeCounter(physical[0]));
            String recorded = (String) game.getState().getValue(needle.getId().toString() + ChooseACardNameEffect.INFO_KEY);
            assertEquals(chosen, recorded);
            result.addProperty("chosen", recorded);
        });
    }

    private void beforeEntry(JsonObject result, String key, Game game, Player actor) {
        if (name.equals("mixed-karakas")) result.add(key, karakas(game, actor));
        if (name.equals("hand-channel")) result.addProperty(key, channelPlayable(game, actor));
    }

    private static int payment(Spell spell) {
        Mana paid = spell.getSpellAbility().getManaCostsToPay().getPayment();
        return paid.count();
    }

    private static JsonObject karakas(Game game, Player player) {
        Permanent land = permanent(game, player, KARAKAS);
        JsonObject row = new JsonObject();
        row.addProperty("mana", land.canUseActivatedAbilities(game) && !land.getAbilities(game)
                .getAvailableActivatedManaAbilities(Zone.BATTLEFIELD, player.getId(), game).isEmpty());
        row.addProperty("bounce", activation(game, player, land.getId()));
        return row;
    }

    private void mixedKarakas(TestPlayer actor, TestPlayer opponent, JsonObject result) {
        JsonArray locked = new JsonArray();
        runCode("Karakas under Needle", 1, MAIN, actor, (info, player, game) ->
                locked.add(karakas(game, player)));
        waitStackResolved(1, MAIN, opponent);
        runCode("Opponent Karakas under Needle", 1, MAIN, opponent, (info, player, game) ->
                locked.add(karakas(game, player)));
        activateManaAbility(1, MAIN, opponent, "{T}: Add {W}", 1);
        activateManaAbility(1, MAIN, opponent, "{T}: Add {G}", 1);
        castSpell(1, MAIN, opponent, "Disenchant", NEEDLE);
        runCode("Karakas restored", 1, COMBAT, actor, (info, player, game) -> {
            result.add("restored", karakas(game, player));
            result.addProperty("funded_with_named_land", permanent(game, game.getPlayer(opponent.getId()), KARAKAS).isTapped());
        });
        activateAbility(1, COMBAT, actor, "{T}: Return target legendary creature", FRONT);
        setStopAt(1, PhaseStep.DECLARE_ATTACKERS);
        execute();
        assertGraveyardCount(actor, NEEDLE, 1);
        assertHandCount(opponent, FRONT, 1);
        assertEquals(2, locked.size());
        result.add("locked", locked);
        result.addProperty("bounced", handCard(currentGame, currentGame.getPlayer(opponent.getId()), FRONT) != null);
    }

    private static boolean channelPlayable(Game game, Player player) {
        return activation(game, player, handCard(game, player, BOSEIJU));
    }

    private void handChannel(TestPlayer actor, TestPlayer opponent, JsonObject result) {
        JsonArray locked = new JsonArray();
        runCode("Channel under Needle", 1, MAIN, actor, (info, player, game) ->
                locked.add(channelPlayable(game, player)));
        waitStackResolved(1, MAIN, opponent);
        runCode("Opponent channel under Needle", 1, MAIN, opponent, (info, player, game) ->
                locked.add(channelPlayable(game, player)));
        castSpell(1, MAIN, opponent, "Disenchant", NEEDLE);
        runCode("Channel restored", 1, COMBAT, actor, (info, player, game) ->
                result.addProperty("restored", channelPlayable(game, player)));
        activateManaAbility(1, COMBAT, actor, "{T}: Add {G}", 2);
        activateAbility(1, COMBAT, actor, AbilityWord.CHANNEL.formatWord(), PETAL);
        setChoice(opponent, false);
        setStopAt(1, PhaseStep.DECLARE_ATTACKERS);
        execute();
        assertGraveyardCount(actor, NEEDLE, 1);
        assertEquals(2, locked.size());
        result.add("locked", locked);
        result.addProperty("discarded", graveyard(actor, BOSEIJU));
        result.addProperty("petal_destroyed", graveyard(opponent, PETAL));
    }

    private boolean graveyard(TestPlayer player, String name) {
        return currentGame.getPlayer(player.getId()).getGraveyard().getCards(currentGame).stream()
                .anyMatch(card -> card.getName().equals(name));
    }

    private void namedStatic(TestPlayer actor, TestPlayer opponent, JsonObject result) {
        activateManaAbility(1, MAIN, actor, "{T}: Add {R}", 3);
        castSpell(1, MAIN, actor, "Blood Moon");
        runCode("Named spell's cost", 1, MAIN, actor, (info, player, game) ->
                result.addProperty("named_spell_paid", payment(stackSpell(game, "Blood Moon"))));
        runCode("Named static works", 1, COMBAT, opponent, (info, player, game) -> {
            Permanent waste = permanent(game, player, "Wasteland");
            result.addProperty("named_static_active", permanent(game, game.getPlayer(actor.getId()), "Blood Moon") != null
                    && waste.getSubtype(game).toString().contains("Mountain"));
            result.addProperty("wasteland_red_mana", "[{R}]".equals(player.getManaAvailable(game).toString()));
        });
        setStopAt(1, PhaseStep.DECLARE_ATTACKERS);
        execute();
    }

    private void currentFace(TestPlayer actor, TestPlayer opponent, JsonObject result) {
        UUID[] physical = new UUID[1];
        runCode("Front face while Needle names the back", 1, MAIN, actor, (info, player, game) -> {
            physical[0] = permanent(game, player, FRONT).getMainCard().getId();
        });
        activateManaAbility(1, MAIN, actor, "{T}: Add {U}", 3);
        castSpell(1, MAIN, actor, "Meditate");
        waitStackResolved(1, MAIN, actor);
        runCode("Back face under Needle", 1, MAIN, actor, (info, player, game) -> {
            Permanent back = permanent(game, player, BACK);
            assertEquals(physical[0], back.getMainCard().getId());
            assertTrue(back.isTransformed());
            assertEquals(2, back.getCounters(game).getCount(CounterType.LOYALTY));
            result.addProperty("transformed", back.getName());
            result.addProperty("loyalty_blocked", !activation(game, player, back.getId()));
        });
        castSpell(1, COMBAT, opponent, "Disenchant", NEEDLE);
        runCode("Loyalty after Needle's departure", 1, LATE, actor, (info, player, game) ->
                result.addProperty("loyalty_restored", activation(game, player, permanent(game, player, BACK).getId())));
        activateAbility(1, LATE, actor, "+2:");
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        assertGraveyardCount(actor, NEEDLE, 1);
        Permanent walker = permanent(currentGame, currentGame.getPlayer(actor.getId()), BACK);
        result.addProperty("loyalty_after_activation", walker.getCounters(currentGame).getCount(CounterType.LOYALTY));
    }
}
