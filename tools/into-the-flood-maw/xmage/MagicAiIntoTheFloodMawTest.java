package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.ObjectColor;
import mage.abilities.SpellAbility;
import mage.abilities.condition.common.GiftWasPromisedCondition;
import mage.abilities.keyword.GiftAbility;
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
import mage.util.CardUtil;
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
public class MagicAiIntoTheFloodMawTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String MAW = "Into the Flood Maw";
    private static final String CRYPT = "Tormod's Crypt";
    private static final String WARDEN = "Essence Warden";
    private static final String COUNTER = "Counterspell";
    private static final String BOLT = "Lightning Bolt";
    private static final String PREFIX = "magicai.into-the-flood-maw.";

    private final String name;
    private final String targetName;
    private final boolean gift;
    private final String response;
    private final boolean mirrored;
    private final JsonObject trace = new JsonObject();
    private UUID caster;
    private UUID opponent;
    private UUID targetId;
    private boolean observedWarden;

    public MagicAiIntoTheFloodMawTest(String name, JsonObject input, boolean mirrored) {
        this.name = name;
        targetName = input.get("target").getAsString();
        gift = input.get("gift").getAsBoolean();
        response = input.has("response") ? input.get("response").getAsString() : "";
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String json = new String(Files.readAllBytes(Paths.get(System.getProperty(PREFIX + "input"))),
                StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        for (JsonElement entry : JsonParser.parseString(json).getAsJsonArray()) {
            JsonObject input = entry.getAsJsonObject();
            for (boolean seat : new boolean[]{false, true}) {
                rows.add(new Object[]{input.get("name").getAsString(), input, seat});
            }
        }
        return rows;
    }

    private static List<Permanent> fish(Game game, UUID player) {
        return game.getBattlefield().getAllActivePermanents(player).stream()
                .filter(card -> card.isToken() && card.getSubtype(game).contains(SubType.FISH))
                .collect(Collectors.toList());
    }

    private static List<String> graveyard(Game game, Player player) {
        return player.getGraveyard().getCards(game).stream().map(Card::getName)
                .sorted().collect(Collectors.toList());
    }

    private JsonObject token(Game game, Permanent card) {
        assertEquals(opponent, card.getControllerId());
        assertEquals(opponent, card.getOwnerId());
        assertTrue(card.isTapped() && card.isToken());
        assertEquals(Arrays.asList(CardType.CREATURE), card.getCardType(game));
        ObjectColor color = card.getColor(game);
        assertTrue(color.isBlue() && !color.isWhite() && !color.isBlack() && !color.isRed() && !color.isGreen());
        assertEquals(1, card.getPower().getValue());
        assertEquals(1, card.getToughness().getValue());
        assertTrue(card.getSubtype(game).contains(SubType.FISH));
        JsonObject out = new JsonObject();
        out.addProperty("name", card.getName());
        out.addProperty("owner", "opponent");
        out.addProperty("controller", "opponent");
        out.addProperty("tapped", card.isTapped());
        out.addProperty("token", card.isToken());
        out.add("colors", JSON.toJsonTree(Arrays.asList("Blue")));
        out.add("types", JSON.toJsonTree(Arrays.asList("Creature")));
        out.add("subtypes", JSON.toJsonTree(Arrays.asList("Fish")));
        out.add("stats", JSON.toJsonTree(Arrays.asList(card.getPower().getValue(), card.getToughness().getValue())));
        return out;
    }

    private void capture(Game game) {
        if (caster == null || game.getTurnNum() != 1 || game.getStep().getType() != MAIN) return;
        Spell maw = game.getStack().stream().filter(Spell.class::isInstance).map(Spell.class::cast)
                .filter(spell -> MAW.equals(spell.getName())).findFirst().orElse(null);
        if (maw != null && !trace.has("cast")) {
            SpellAbility ability = maw.getSpellAbility();
            assertEquals(caster, maw.getControllerId());
            targetId = ability.getFirstTarget();
            Permanent target = game.getPermanent(targetId);
            assertEquals(targetName, target.getName());
            assertEquals(opponent, target.getControllerId());
            assertEquals(gift, GiftWasPromisedCondition.TRUE.apply(game, ability));
            if (gift) assertEquals(opponent, CardUtil.getSourceCostsTag(game, ability,
                    GiftAbility.GIFT_ACTIVATION_VALUE_KEY, new UUID(0, 0)));
            assertTrue(fish(game, caster).isEmpty() && fish(game, opponent).isEmpty());
            boolean islandTapped = game.getBattlefield().getAllActivePermanents(caster).stream()
                    .anyMatch(card -> card.getName().equals("Island") && card.isTapped());
            assertTrue(islandTapped);
            int paid = ability.getManaCostsToPay().getPayment().count();
            assertEquals(1, paid);
            JsonObject cast = new JsonObject();
            cast.addProperty("target", target.getName());
            cast.addProperty("gift_recipient", gift ? "opponent" : null);
            cast.addProperty("fish_count", fish(game, opponent).size());
            cast.addProperty("caster_island_tapped", islandTapped);
            cast.addProperty("mana_paid", paid);
            trace.add("cast", cast);
        }
        if (maw == null && WARDEN.equals(targetName) && trace.has("cast") && !observedWarden
                && game.getStack().stream().anyMatch(stack -> targetId.equals(stack.getSourceId()))) {
            assertEquals(20, game.getPlayer(opponent).getLife());
            assertEquals(1, fish(game, opponent).size());
            assertTrue(fish(game, opponent).get(0).isTapped());
            assertNull(game.getPermanent(targetId));
            observedWarden = true;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private final class Observer extends TestPlayer {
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

    @Test
    public void floodMaw() throws Exception {
        TestPlayer a = mirrored ? playerB : playerA;
        TestPlayer b = mirrored ? playerA : playerB;
        activePlayer = a;
        caster = a.getId();
        opponent = b.getId();
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Ponder");
        addCard(Zone.LIBRARY, b, "Ponder");
        addCard(Zone.BATTLEFIELD, a, "Island");
        addCard(Zone.BATTLEFIELD, b, "Island", COUNTER.equals(response) ? 2 : 1);
        addCard(Zone.BATTLEFIELD, a, "Craw Wurm");
        addCard(Zone.BATTLEFIELD, a, "Grafdigger's Cage");
        addCard(Zone.HAND, b, "Ponder");
        addCard(Zone.BATTLEFIELD, b, targetName);
        if (!CRYPT.equals(targetName)) addCard(Zone.BATTLEFIELD, b, CRYPT);
        addCard(Zone.HAND, a, MAW);

        setChoice(a, gift);
        if (gift) setChoice(a, b.getName());
        // The native target adjuster runs after announcement of the gift.
        addTarget(a, targetName);
        castSpell(1, MAIN, a, MAW);
        if (!response.isEmpty()) {
            if (BOLT.equals(response)) addCard(Zone.BATTLEFIELD, b, "Mountain");
            addCard(Zone.HAND, b, response);
            castSpell(1, MAIN, b, response, BOLT.equals(response) ? targetName : MAW, MAW);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(trace.has("cast"));
        assertEquals(WARDEN.equals(targetName), observedWarden);
        Game game = currentGame;
        Player casterEnd = game.getPlayer(caster);
        Player opponentEnd = game.getPlayer(opponent);
        assertTrue(game.getStack().isEmpty());
        assertTrue(fish(game, caster).isEmpty());
        assertEquals(gift && response.isEmpty() ? 1 : 0, fish(game, opponent).size());
        boolean onBattlefield = game.getBattlefield().getAllActivePermanents(opponent).stream()
                .anyMatch(card -> card.getId().equals(targetId));
        boolean inHand = opponentEnd.getHand().getCards(game).stream()
                .anyMatch(card -> card.getId().equals(targetId));
        assertEquals(COUNTER.equals(response), onBattlefield);
        assertEquals(response.isEmpty(), inHand);
        JsonObject end = new JsonObject();
        end.addProperty("target_on_battlefield", onBattlefield);
        end.addProperty("target_in_owner_hand", inHand);
        end.add("fish", JSON.toJsonTree(fish(game, opponent).stream().map(card -> token(game, card))
                .collect(Collectors.toList())));
        end.add("life", JSON.toJsonTree(Arrays.asList(casterEnd.getLife(), opponentEnd.getLife())));
        end.add("graveyard", JSON.toJsonTree(Arrays.asList(graveyard(game, casterEnd), graveyard(game, opponentEnd))));
        end.addProperty("stack_size", game.getStack().size());
        trace.add("final", end);
        Files.write(Paths.get(System.getProperty(PREFIX + "output"),
                        name + (mirrored ? "-Two.json" : "-One.json")),
                JSON.toJson(trace).getBytes(StandardCharsets.UTF_8));
    }
}
