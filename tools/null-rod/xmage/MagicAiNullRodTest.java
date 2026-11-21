package org.mage.test.magicai;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.Mana;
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

import java.nio.file.Files;
import java.nio.file.Paths;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collection;
import java.util.List;
import java.util.Locale;
import java.util.UUID;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiNullRodTest extends CardTestPlayerBase {
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final PhaseStep AFTER = PhaseStep.BEGIN_COMBAT;
    private static final String ROD = "Null Rod";
    private static final String PETAL = "Lotus Petal";
    private static final String CRYPT = "Tormod's Crypt";
    private static final String BOLT = "Lightning Bolt";
    private final JsonObject input;
    private final String name;
    private final boolean mirrored;

    public MagicAiNullRodTest(String name, JsonObject input, boolean mirrored) {
        this.name = name;
        this.input = input;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        byte[] fixture = Files.readAllBytes(Paths.get(System.getProperty("magicai.nullrod.input")));
        List<Object[]> rows = new ArrayList<>();
        for (JsonElement window : JsonParser.parseString(new String(fixture, StandardCharsets.UTF_8)).getAsJsonArray()) {
            JsonObject input = window.getAsJsonObject();
            String name = input.get("name").getAsString();
            rows.add(new Object[] {name, input, false});
            rows.add(new Object[] {name, input, true});
        }
        return rows;
    }

    private void prepare(TestPlayer player, JsonArray objects, boolean caster) {
        removeAllCardsFromLibrary(player);
        for (JsonElement entry : objects) {
            JsonObject object = entry.getAsJsonObject();
            int count = object.has("count") ? object.get("count").getAsInt() : 1;
            Zone zone = Zone.valueOf(object.get("zone").getAsString().toUpperCase(Locale.ROOT));
            String card = object.get("card").getAsString();
            addCard(zone, player, caster && CRYPT.equals(card) ? card + "@crypt" : card, count);
        }
    }

    @Test public void nullRod() throws Exception {
        TestPlayer actor = mirrored ? playerB : playerA;
        TestPlayer opponent = mirrored ? playerA : playerB;
        activePlayer = actor;
        skipInitShuffling();
        prepare(actor, input.getAsJsonArray("actor"), true);
        prepare(opponent, input.getAsJsonArray("opponent"), false);
        setStrictChooseMode(true);
        JsonObject result;
        switch (name) {
            case "cast-and-departure":
                result = castAndDeparture(actor, opponent);
                break;
            case "current-artifact-type":
                result = currentType(actor);
                break;
            default:
                throw new IllegalArgumentException(name);
        }
        Files.write(Paths.get(System.getProperty("magicai.nullrod.output"),
                name + (mirrored ? "-Two.json" : "-One.json")), result.toString().getBytes(StandardCharsets.UTF_8));
    }

    private static Permanent permanent(Game game, Player player, String name) {
        return game.getBattlefield().getAllActivePermanents(player.getId()).stream()
                .filter(card -> card.getName().equals(name)).findFirst().orElseThrow(() -> new AssertionError(name));
    }

    private static boolean mana(Game game, Player player, Permanent card) {
        return card.canUseActivatedAbilities(game)
                && !card.getAbilities(game).getAvailableActivatedManaAbilities(
                        Zone.BATTLEFIELD, player.getId(), game).isEmpty();
    }

    private static boolean nonmana(Game game, Player player, Permanent card) {
        return player.getPlayable(game, true).stream()
                .anyMatch(ability -> ability.getSourceId().equals(card.getId()) && !ability.isManaAbility());
    }

    private static boolean boltFundable(Game game, Player player) {
        return player.getPlayable(game, true).stream()
                .anyMatch(ability -> ability instanceof mage.abilities.SpellAbility
                        && ability.toString().startsWith("Cast " + BOLT));
    }

    private static JsonObject artifacts(Game game, Player player, String land, boolean expected) {
        JsonObject result = new JsonObject();
        Permanent petal = permanent(game, player, PETAL);
        Permanent crypt = permanent(game, player, CRYPT);
        assertFalse(petal.isTapped());
        assertFalse(crypt.isTapped());
        boolean petalMana = mana(game, player, petal);
        boolean cryptAbility = nonmana(game, player, crypt);
        boolean landMana = mana(game, player, permanent(game, player, land));
        assertEquals(expected, petalMana);
        assertEquals(expected, cryptAbility);
        assertTrue(landMana);
        result.addProperty("petal_mana", petalMana);
        result.addProperty("crypt_activation", cryptAbility);
        result.addProperty("basic_mana", landMana);
        return result;
    }

    private JsonObject castAndDeparture(TestPlayer actor, TestPlayer opponent) {
        JsonObject result = new JsonObject();
        UUID[] physical = new UUID[1];
        int[] counters = new int[3];
        runCode("Rod in hand", 1, MAIN, actor, (info, player, game) -> {
            Card card = player.getHand().getCards(game).stream()
                    .filter(c -> ROD.equals(c.getName())).findFirst().orElseThrow(() -> new AssertionError(ROD));
            physical[0] = card.getId();
            counters[0] = game.getState().getZoneChangeCounter(physical[0]);
            result.add("hand", artifacts(game, player, "Island", true));
        });
        activateManaAbility(1, MAIN, actor, "{T}: Add {G}", 2);
        castSpell(1, MAIN, actor, ROD);
        runCode("Rod on stack", 1, MAIN, actor, (info, player, game) -> {
            Spell spell = game.getStack().stream().filter(Spell.class::isInstance).map(Spell.class::cast)
                    .filter(s -> ROD.equals(s.getName())).findFirst().orElseThrow(() -> new AssertionError(ROD));
            assertEquals(physical[0], spell.getCard().getId());
            counters[1] = game.getState().getZoneChangeCounter(physical[0]);
            assertNotEquals(counters[0], counters[1]);
            JsonObject stack = new JsonObject();
            stack.addProperty("mana_value", spell.getManaValue());
            stack.addProperty("colorless", spell.getCard().getColor(game).isColorless());
            stack.addProperty("artifact", spell.getCard().getCardType(game).contains(CardType.ARTIFACT));
            Mana paid = spell.getSpellAbility().getManaCostsToPay().getPayment();
            stack.addProperty("mana_paid", paid.count());
            stack.add("available", artifacts(game, player, "Island", true));
            result.add("stack", stack);
        });
        waitStackResolved(1, MAIN, actor);
        runCode("Rod blocks controller", 1, MAIN, actor, (info, player, game) -> {
            Permanent rod = permanent(game, player, ROD);
            assertEquals(physical[0], rod.getId());
            counters[2] = game.getState().getZoneChangeCounter(physical[0]);
            assertNotEquals(counters[1], counters[2]);
            result.add("battlefield", artifacts(game, player, "Island", false));
            assertFalse(boltFundable(game, player));
        });
        waitStackResolved(1, MAIN, opponent);
        runCode("Rod blocks opponent", 1, MAIN, opponent, (info, player, game) ->
                result.add("battlefield_opponent", artifacts(game, player, "Plains", false)));
        castSpell(1, MAIN, opponent, "Disenchant", ROD);
        runCode("Rod removed", 1, AFTER, actor, (info, player, game) -> {
            assertNotEquals(counters[2], game.getState().getZoneChangeCounter(physical[0]));
            result.add("removed", artifacts(game, player, "Island", true));
            assertTrue(boltFundable(game, player));
        });
        activateAbility(1, AFTER, actor, "@crypt {T}, Sacrifice", opponent);
        waitStackResolved(1, AFTER, actor);
        castSpell(1, AFTER, actor, BOLT, "Grizzly Bears");
        setChoice(actor, "Red");
        setStopAt(1, PhaseStep.DECLARE_ATTACKERS);
        execute();

        assertGraveyardCount(actor, ROD, 1);
        assertGraveyardCount(actor, CRYPT, 1);
        assertGraveyardCount(actor, PETAL, 1);
        assertExileCount(opponent, "Ponder", 1);
        assertGraveyardCount(opponent, "Grizzly Bears", 1);
        JsonObject effects = new JsonObject();
        effects.addProperty("rod_graveyard", currentGame.getState().getZone(physical[0]) == Zone.GRAVEYARD);
        effects.addProperty("crypt_paid", present(actor, CRYPT, Zone.GRAVEYARD));
        effects.addProperty("petal_paid", present(actor, PETAL, Zone.GRAVEYARD));
        effects.addProperty("grave_exiled", present(opponent, "Ponder", Zone.EXILED));
        effects.addProperty("creature_destroyed", present(opponent, "Grizzly Bears", Zone.GRAVEYARD));
        result.add("effects", effects);
        return result;
    }

    private boolean present(TestPlayer player, String name, Zone zone) {
        Collection<Card> cards = zone == Zone.EXILED ? currentGame.getExile().getCardsOwned(currentGame, player.getId())
                : currentGame.getPlayer(player.getId()).getGraveyard().getCards(currentGame);
        return cards.stream().anyMatch(card -> name.equals(card.getName()));
    }

    private static JsonObject lands(Game game, Player actor, boolean artifact) {
        Permanent island = permanent(game, actor, "Island");
        Permanent waste = permanent(game, actor, "Wasteland");
        assertTrue(island.isLand(game) && waste.isLand(game));
        assertEquals(artifact, island.isArtifact(game));
        assertEquals(artifact, waste.isArtifact(game));
        JsonObject result = new JsonObject();
        result.addProperty("island_is_artifact", island.isArtifact(game));
        result.addProperty("wasteland_is_artifact", waste.isArtifact(game));
        boolean islandMana = mana(game, actor, island);
        boolean wasteMana = mana(game, actor, waste);
        boolean wasteDestroy = nonmana(game, actor, waste);
        assertEquals(!artifact, islandMana);
        assertEquals(!artifact, wasteMana);
        assertEquals(!artifact, wasteDestroy);
        result.addProperty("island_mana", islandMana);
        result.addProperty("wasteland_mana", wasteMana);
        result.addProperty("wasteland_activation", wasteDestroy);
        return result;
    }

    private JsonObject currentType(TestPlayer actor) {
        JsonObject result = new JsonObject();
        runCode("before Lattice", 1, MAIN, actor, (info, player, game) ->
                result.add("before_lattice", lands(game, player, false)));
        activateManaAbility(1, MAIN, actor, "{T}: Add {G}", 6);
        castSpell(1, MAIN, actor, "Mycosynth Lattice", true);
        runCode("with Lattice", 1, MAIN, actor, (info, player, game) -> {
            result.add("with_lattice", lands(game, player, true));
            assertTrue(player.getManaAvailable(game).stream().allMatch(mana -> mana.count() == 0));
        });
        setStopAt(1, AFTER);
        execute();
        return result;
    }
}
