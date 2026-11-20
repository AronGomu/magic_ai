package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.Mana;
import mage.abilities.SpellAbility;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.Zone;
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

import java.nio.file.Files;
import java.nio.file.Paths;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collection;
import java.util.Collections;
import java.util.List;
import java.util.Locale;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;
import static java.util.Arrays.asList;

@RunWith(Parameterized.class)
public class MagicAiNegationAdventureTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().create();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String KNIGHT = "Foulmire Knight";
    private static final String INSIGHT = "Profane Insight";
    private static final String FORCE = "Force of Negation";
    private final String name;
    private final boolean countered;
    private final JsonArray objects;
    private final JsonObject trace = new JsonObject();
    private final JsonObject points = new JsonObject();
    private final JsonObject payments = new JsonObject();
    private UUID physicalId;
    private UUID adventureId;

    public MagicAiNegationAdventureTest(String name, boolean countered, JsonArray objects) {
        this.name = name;
        this.countered = countered;
        this.objects = objects;
    }

    @Parameterized.Parameters(name = "{0}")
    public static Collection<Object[]> windows() throws Exception {
        JsonObject spec = JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.card11.adventure.input"))),
                StandardCharsets.UTF_8)).getAsJsonObject();
        List<Object[]> rows = new ArrayList<>();
        spec.getAsJsonArray("windows").forEach(window -> {
            JsonObject row = window.getAsJsonObject();
            rows.add(new Object[]{row.get("name").getAsString(), row.get("countered").getAsBoolean(),
                    spec.getAsJsonArray("objects")});
        });
        return rows;
    }

    private class Scripted extends TestPlayer {
        Scripted(String name, RangeOfInfluence range) {
            super(new TestComputerPlayer(name, range));
        }

        Scripted(Scripted other) {
            super(other);
        }

        @Override public TestPlayer copy() {
            return new Scripted(this);
        }

        @Override public boolean priority(Game game) {
            capture(game, this);
            boolean result = super.priority(game);
            capture(game, this);
            return result;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Scripted(name, range);
    }

    @Test
    public void run() throws Exception {
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
        for (JsonElement entry : objects) {
            JsonArray row = entry.getAsJsonArray();
            TestPlayer player = row.get(1).getAsString().equals("active") ? playerA : playerB;
            addCard(Zone.valueOf(row.get(2).getAsString().toUpperCase(Locale.ROOT)),
                    player, row.get(0).getAsString());
        }
        checkPlayableAbility("normal in hand", 1, MAIN, playerA, "Cast " + KNIGHT, true);
        checkPlayableAbility("Adventure in hand", 1, MAIN, playerA, "Cast " + INSIGHT, true);
        activateManaAbility(1, MAIN, playerA, "{T}: Add {B}", 3);
        castSpell(1, MAIN, playerA, INSIGHT);
        if (countered) {
            castSpell(1, MAIN, playerB, FORCE, INSIGHT, null, INSIGHT);
            setChoice(playerB, "Cast with alternative cost: ");
            setChoice(playerB, "Ponder");
        }
        waitStackResolved(1, MAIN);
        checkPlayableAbility("normal from exile", 1, MAIN, playerA, "Cast " + KNIGHT, !countered);
        checkPlayableAbility("Adventure from exile", 1, MAIN, playerA, "Cast " + INSIGHT, false);
        if (!countered) castSpell(1, MAIN, playerA, KNIGHT, true);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(points.keySet().toString(), points.has("final"));
        assertLife(playerA, countered ? 20 : 19);
        assertLife(playerB, 20);
        assertHandCount(playerA, countered ? 0 : 1);
        assertExileCount(playerA, KNIGHT, countered ? 1 : 0);
        assertPermanentCount(playerA, KNIGHT, countered ? 0 : 1);
        trace.add("points", points);
        trace.add("payments", payments);
        Files.write(Paths.get(System.getProperty("magicai.card11.adventure.output"),
                name + ".json"), JSON.toJson(trace).getBytes(StandardCharsets.UTF_8));
    }

    private void capture(Game game, TestPlayer actor) {
        if (game.getTurnNum() != 1 || game.getStep().getType() != MAIN) return;
        assertEquals(playerA.getId(), game.getActivePlayerId());
        Player active = game.getPlayer(playerA.getId());
        if (!points.has("setup")) {
            Card hand = hand(game, active, KNIGHT);
            physicalId = hand.getId();
            point(game, "setup", hand, "Hand", null);
        }
        Spell insight = spell(game, INSIGHT);
        Spell force = spell(game, FORCE);
        Spell knight = spell(game, KNIGHT);
        if (insight != null && !points.has("adventure-on-stack")) {
            adventureId = insight.getId();
            assertEquals(physicalId, insight.getCard().getMainCard().getId());
            assertTrue(forceTargets(game, insight));
            trace.addProperty("force_targets_adventure", true);
            payment("adventure", insight);
            point(game, "adventure-on-stack", insight.getCard(), "Stack", insight);
        }
        if (force != null && !points.has("force-on-stack")) {
            assertNotNull(insight);
            assertEquals(adventureId, force.getSpellAbility().getFirstTarget());
            payment("force", force);
            point(game, "force-on-stack", insight.getCard(), "Stack", insight);
        }
        if (adventureId != null && game.getStack().isEmpty() && !points.has("adventure-departed")
                && actor.getId().equals(active.getId())) {
            Card exile = game.getExile().getCardsOwned(game, active.getId()).stream()
                    .filter(card -> card.getId().equals(physicalId)).findFirst().orElseThrow(AssertionError::new);
            assertEquals(KNIGHT, exile.getName());
            point(game, "adventure-departed", exile, "Exile", null);
            assertEquals(3, untappedSwamps(game));
            List<String> playable = actor.getPlayable(game, true).stream().map(Object::toString)
                    .collect(Collectors.toList());
            List<Boolean> choices = asList(
                    playable.stream().anyMatch(ability -> ability.startsWith("Cast " + KNIGHT)),
                    playable.stream().anyMatch(ability -> ability.startsWith("Cast " + INSIGHT)));
            assertEquals(asList(!countered, false), choices);
            trace.add("exile_cast_choices", JSON.toJsonTree(choices));
            if (countered) point(game, "final", exile, "Exile", null);
        }
        if (knight != null && !points.has("knight-on-stack")) {
            assertTrue(points.has("adventure-departed"));
            assertEquals(physicalId, knight.getCard().getId());
            assertFalse(forceTargets(game, knight));
            trace.addProperty("force_targets_knight", false);
            payment("knight", knight);
            point(game, "knight-on-stack", knight.getCard(), "Stack", knight);
        }
        if (points.has("knight-on-stack") && !points.has("final") && game.getStack().isEmpty()) {
            Permanent permanent = game.getPermanent(physicalId);
            assertNotNull(permanent);
            assertEquals(1, permanent.getPower().getValue());
            assertEquals(1, permanent.getToughness().getValue());
            point(game, "final", permanent, "Battlefield", null);
        }
    }

    private boolean forceTargets(Game game, Spell target) {
        Card force = hand(game, game.getPlayer(playerB.getId()), FORCE);
        SpellAbility ability = force.getSpellAbility().copy();
        ability.setControllerId(playerB.getId());
        return ability.getTargets().get(0).possibleTargets(playerB.getId(), ability, game)
                .contains(target.getId());
    }

    private static Spell spell(Game game, String name) {
        return game.getStack().stream().filter(Spell.class::isInstance).map(Spell.class::cast)
                .filter(spell -> name.equals(spell.getName())).findFirst().orElse(null);
    }

    private static Card hand(Game game, Player player, String name) {
        return player.getHand().getCards(game).stream()
                .filter(card -> name.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
    }

    private long untappedSwamps(Game game) {
        return game.getBattlefield().getAllActivePermanents(playerA.getId()).stream()
                .filter(card -> card.getName().equals("Swamp") && !card.isTapped()).count();
    }

    private void payment(String label, Spell spell) {
        Mana mana = spell.getSpellAbility().getManaCostsToPay().getPayment();
        payments.add(label, JSON.toJsonTree(new int[]{
                mana.getWhite(), mana.getBlue(), mana.getBlack(), mana.getRed(), mana.getGreen(), mana.getColorless()
        }));
    }

    private static List<String> names(Collection<Card> cards) {
        return cards.stream().map(Card::getName).sorted().collect(Collectors.toList());
    }

    private void point(Game game, String label, Card card, String zone, Spell spell) {
        JsonObject row = new JsonObject();
        JsonObject knight = new JsonObject();
        knight.addProperty("id", card.getId() + "@" + card.getZoneChangeCounter(game));
        knight.addProperty("physical_id", card.getMainCard().getId().toString());
        knight.addProperty("zone", zone);
        knight.addProperty("name", spell == null ? card.getName() : spell.getName());
        knight.addProperty("mana_value", spell == null ? card.getManaValue() : spell.getManaValue());
        knight.addProperty("black", card.getColor(game).isBlack());
        knight.addProperty("creature", card.getCardType(game).contains(CardType.CREATURE));
        knight.addProperty("instant", card.getCardType(game).contains(CardType.INSTANT));
        List<String> subtypes = new ArrayList<>();
        for (SubType subtype : card.getSubtype(game)) subtypes.add(subtype.toString());
        Collections.sort(subtypes);
        knight.add("subtypes", JSON.toJsonTree(subtypes));
        if (spell != null) knight.addProperty("stack_instance", spell.getId().toString());
        row.add("knight", knight);
        List<String> stack = new ArrayList<>();
        game.getStack().forEach(item -> stack.add(item.getName()));
        Collections.reverse(stack);
        row.add("stack", JSON.toJsonTree(stack));
        row.addProperty("swamps_tapped", 6 - untappedSwamps(game));
        Player active = game.getPlayer(playerA.getId());
        Player responder = game.getPlayer(playerB.getId());
        row.add("life", JSON.toJsonTree(asList(active.getLife(), responder.getLife())));
        row.add("library_sizes", JSON.toJsonTree(asList(active.getLibrary().size(), responder.getLibrary().size())));
        row.add("hands", JSON.toJsonTree(asList(names(active.getHand().getCards(game)),
                names(responder.getHand().getCards(game)))));
        row.add("graveyards", JSON.toJsonTree(asList(names(active.getGraveyard().getCards(game)),
                names(responder.getGraveyard().getCards(game)))));
        row.add("exile", JSON.toJsonTree(asList(names(game.getExile().getCardsOwned(game, active.getId())),
                names(game.getExile().getCardsOwned(game, responder.getId())))));
        points.add(label, row);
    }
}
