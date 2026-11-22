package org.mage.test.magicai;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.keyword.CrewAbility;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.PhaseStep;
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

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.UUID;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiCursedTotemTest extends CardTestPlayerBase {
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final PhaseStep AFTER = PhaseStep.POSTCOMBAT_MAIN;
    private static final String TOTEM = "Cursed Totem";
    private static final String DRYAD = "Dryad Arbor";
    private static final String PETAL = "Lotus Petal";
    private static final String PASHALIK = "Pashalik Mons";
    private static final String SUPPLIER = "Stitcher's Supplier";
    private static final String HEARSE = "Unlicensed Hearse";
    private static final String GREEN = "{T}: Add {G}";
    private final String name;
    private final JsonObject window;
    private final boolean mirrored;

    public MagicAiCursedTotemTest(String name, JsonObject window, boolean mirrored) {
        this.name = name;
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        byte[] bytes = Files.readAllBytes(Paths.get(System.getProperty("magicai.totem.input")));
        List<Object[]> rows = new ArrayList<>();
        for (JsonElement element : JsonParser.parseString(new String(bytes, StandardCharsets.UTF_8)).getAsJsonArray()) {
            JsonObject window = element.getAsJsonObject();
            String name = window.get("name").getAsString();
            rows.add(new Object[]{name, window, false});
            rows.add(new Object[]{name, window, true});
        }
        return rows;
    }

    private void prepare(TestPlayer player, JsonArray objects, boolean casting) {
        removeAllCardsFromLibrary(player);
        for (JsonElement element : objects) {
            JsonObject row = element.getAsJsonObject();
            Zone zone = Zone.valueOf(row.get("zone").getAsString().toUpperCase(Locale.ROOT));
            String name = row.get("card").getAsString();
            int count = row.has("count") ? row.get("count").getAsInt() : 1;
            if (zone == Zone.BATTLEFIELD && name.equals("Forest")) {
                for (int i = 0; i < count; ++i) {
                    addCard(zone, player, name + "@totemforest" + i);
                }
            } else {
                addCard(zone, player, casting && name.equals(DRYAD) ? name + "@totemdryad" : name, count);
            }
        }
    }

    @Test public void cursedTotem() throws Exception {
        TestPlayer actor = mirrored ? playerB : playerA;
        TestPlayer opponent = mirrored ? playerA : playerB;
        activePlayer = actor;
        skipInitShuffling();
        setStrictChooseMode(true);
        prepare(actor, window.getAsJsonArray("actor"), true);
        prepare(opponent, window.getAsJsonArray("opponent"), false);
        JsonObject projection;
        if ("cast-and-departure".equals(name)) {
            projection = castAndDeparture(actor, opponent);
        } else if ("current-creature-type".equals(name)) {
            projection = currentType(actor);
        } else {
            throw new IllegalArgumentException(name);
        }
        Files.write(Paths.get(System.getProperty("magicai.totem.output"),
                name + (mirrored ? "-Two.json" : "-One.json")), projection.toString().getBytes(StandardCharsets.UTF_8));
    }

    private static Permanent permanent(Game game, Player player, String name) {
        return game.getBattlefield().getAllActivePermanents(player.getId()).stream()
                .filter(c -> c.getName().equals(name)).findFirst().orElseThrow(() -> new AssertionError(name));
    }

    private static boolean mana(Game game, Player player, Permanent card) {
        return !card.isTapped() && card.canUseActivatedAbilities(game)
                && !card.getAbilities(game).getAvailableActivatedManaAbilities(
                        Zone.BATTLEFIELD, player.getId(), game).isEmpty();
    }

    private static JsonObject sources(Game game, Player player, boolean blocked, boolean petalPresent) {
        Permanent dryad = permanent(game, player, DRYAD);
        Permanent pashalik = permanent(game, player, PASHALIK);
        assertTrue(dryad.isCreature(game) && dryad.isLand(game) && !dryad.isTapped());
        boolean dryadMana = mana(game, player, dryad);
        boolean activation = player.getPlayable(game, true).stream()
                .anyMatch(a -> a.getSourceId().equals(pashalik.getId()) && !a.isManaAbility());
        boolean basic = mana(game, player, permanent(game, player, "Island"));
        boolean petal = game.getBattlefield().getAllActivePermanents(player.getId()).stream()
                .anyMatch(card -> card.getName().equals(PETAL) && mana(game, player, card));
        assertEquals(!blocked, dryadMana);
        assertEquals(!blocked, activation);
        assertTrue(basic);
        assertEquals(petalPresent, petal);
        JsonObject state = new JsonObject();
        state.addProperty("dryad_mana", dryadMana);
        state.addProperty("pashalik_activation", activation);
        state.addProperty("basic_mana", basic);
        state.addProperty("petal_mana", petal);
        return state;
    }

    private JsonObject castAndDeparture(TestPlayer actor, TestPlayer opponent) {
        JsonObject projection = new JsonObject();
        UUID[] physical = new UUID[1];
        int[] zoneChange = new int[3];
        runCode("Totem in hand", 1, MAIN, actor, (info, player, game) -> {
            Card card = player.getHand().getCards(game).stream()
                    .filter(c -> c.getName().equals(TOTEM)).findFirst().orElseThrow(AssertionError::new);
            physical[0] = card.getId();
            zoneChange[0] = game.getState().getZoneChangeCounter(physical[0]);
            projection.add("hand", sources(game, player, false, true));
        });
        activateManaAbility(1, MAIN, actor, "@totemforest0 " + GREEN);
        activateManaAbility(1, MAIN, actor, "@totemforest1 " + GREEN);
        castSpell(1, MAIN, actor, TOTEM);
        runCode("Totem on stack", 1, MAIN, actor, (info, player, game) -> {
            Spell spell = game.getStack().stream().filter(Spell.class::isInstance).map(Spell.class::cast)
                    .filter(s -> s.getName().equals(TOTEM)).findFirst().orElseThrow(AssertionError::new);
            assertEquals(physical[0], spell.getCard().getId());
            zoneChange[1] = game.getState().getZoneChangeCounter(physical[0]);
            assertNotEquals(zoneChange[0], zoneChange[1]);
            JsonObject stack = new JsonObject();
            stack.addProperty("mana_value", spell.getManaValue());
            stack.addProperty("artifact", spell.getCard().getCardType(game).contains(CardType.ARTIFACT));
            stack.addProperty("colorless", spell.getCard().getColor(game).isColorless());
            stack.addProperty("mana_paid", spell.getSpellAbility().getManaCostsToPay().getPayment().count());
            stack.add("available", sources(game, player, false, true));
            projection.add("stack", stack);
        });
        waitStackResolved(1, MAIN, actor);
        runCode("Totem on battlefield", 1, MAIN, actor, (info, player, game) -> {
            assertEquals(physical[0], permanent(game, player, TOTEM).getId());
            zoneChange[2] = game.getState().getZoneChangeCounter(physical[0]);
            assertNotEquals(zoneChange[1], zoneChange[2]);
            projection.add("battlefield", sources(game, player, true, true));
        });
        waitStackResolved(1, MAIN, opponent);
        runCode("Both players restricted", 1, MAIN, opponent, (info, player, game) ->
                projection.add("battlefield_opponent", sources(game, player, true, true)));
        castSpell(1, MAIN, actor, SUPPLIER);
        setChoice(actor, "Black");
        waitStackResolved(1, MAIN, actor);
        runCode("Supplier trigger resolved", 1, MAIN, actor, (info, player, game) -> {
            JsonObject trigger = new JsonObject();
            trigger.addProperty("creature_entered", permanent(game, player, SUPPLIER).isCreature(game));
            trigger.addProperty("milled", player.getGraveyard().getCards(game).stream()
                    .filter(card -> card.getName().equals("Ponder")).count());
            trigger.addProperty("petal_sacrificed", player.getGraveyard().getCards(game).stream()
                    .anyMatch(card -> card.getName().equals(PETAL)));
            projection.add("trigger", trigger);
        });
        castSpell(1, PhaseStep.BEGIN_COMBAT, opponent, "Disenchant", TOTEM);
        runCode("Totem removed", 1, AFTER, actor, (info, player, game) -> {
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(physical[0]));
            assertNotEquals(zoneChange[2], game.getState().getZoneChangeCounter(physical[0]));
            projection.add("removed", sources(game, player, false, false));
        });
        activateManaAbility(1, AFTER, actor, "@totemdryad " + GREEN);
        runCode("Dryad produced green mana", 1, AFTER, actor, (info, player, game) -> {
            assertTrue(permanent(game, player, DRYAD).isTapped());
            projection.addProperty("restored_mana", player.getManaPool().getGreen());
        });
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        return projection;
    }

    private static JsonObject hearseState(Game game, Player player) {
        Permanent hearse = permanent(game, player, HEARSE);
        boolean crew = false;
        boolean exile = false;
        for (mage.abilities.Ability ability : player.getPlayable(game, true)) {
            if (ability.getSourceId().equals(hearse.getId())) {
                if (ability instanceof CrewAbility) {
                    crew = true;
                } else {
                    exile = true;
                }
            }
        }
        JsonObject state = new JsonObject();
        state.addProperty("creature", hearse.isCreature(game));
        state.addProperty("artifact", hearse.isArtifact(game));
        state.addProperty("tapped", hearse.isTapped());
        state.addProperty("power", hearse.isCreature(game) ? hearse.getPower().getValue() : 0);
        state.addProperty("crew_legal", crew);
        state.addProperty("exile_legal", exile);
        state.addProperty("exiled_targets", game.getExile().getAllCards(game).size());
        int pilots = 0;
        for (String name : new String[]{"Grizzly Bears", PASHALIK}) {
            if (!permanent(game, player, name).isTapped()) {
                ++pilots;
            }
        }
        state.addProperty("ready_pilots", pilots);
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private JsonObject currentType(TestPlayer actor) {
        JsonObject projection = new JsonObject();
        runCode("Noncreature Vehicle", 1, MAIN, actor, (info, player, game) ->
                projection.add("initial", hearseState(game, player)));
        activateAbility(1, MAIN, actor, "{T}: Exile up to two target cards",
                new String[]{"Ponder", "Preordain"});
        runCode("Hearse ready after untap", 3, MAIN, actor, (info, player, game) -> {
            assertEquals(2, game.getExile().getAllCards(game).size());
            projection.add("before_crew", hearseState(game, player));
        });
        activateAbility(3, MAIN, actor, "Crew 2");
        setChoice(actor, "Grizzly Bears");
        setChoice(actor, TestPlayer.CHOICE_SKIP);
        runCode("Crew awaiting resolution", 3, MAIN, actor, (info, player, game) ->
                projection.add("crew_on_stack", hearseState(game, player)));
        waitStackResolved(3, MAIN, actor);
        runCode("Crewed creature under Totem", 3, MAIN, actor, (info, player, game) ->
                projection.add("crewed", hearseState(game, player)));
        runCode("Crew expired at cleanup", 4, PhaseStep.UPKEEP, actor, (info, player, game) ->
                projection.add("after_cleanup", hearseState(game, player)));
        setStopAt(4, MAIN);
        execute();
        return projection;
    }
}
