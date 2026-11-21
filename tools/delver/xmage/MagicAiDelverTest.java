package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.TriggeredAbility;
import mage.abilities.keyword.FlyingAbility;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackAbility;
import mage.game.stack.StackObject;
import mage.players.Library;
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
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiDelverTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String FRONT = "Delver of Secrets";
    private final JsonObject input;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private final JsonObject look = new JsonObject();
    private final List<String> revealed = new ArrayList<>();
    private TestPlayer owner;
    private TestPlayer opponent;
    private UUID source;
    private int castCounter;
    private int battlefieldCounter;
    private List<UUID> library;
    private Card privateCard;

    public MagicAiDelverTest(String name, JsonObject input, boolean mirrored) {
        this.input = input;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        byte[] fixture = Files.readAllBytes(Paths.get(System.getProperty("magicai.delver.input")));
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(new String(fixture, StandardCharsets.UTF_8)).getAsJsonArray().forEach(row -> {
            JsonObject input = row.getAsJsonObject();
            for (boolean mirrored : new boolean[]{false, true}) {
                rows.add(new Object[]{input.get("name").getAsString(), input, mirrored});
            }
        });
        return rows;
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override public boolean priority(Game game) {
            capture(game);
            boolean acted = super.priority(game);
            capture(game);
            return acted;
        }

        @Override public void lookAtCards(String message, Cards cards, Game game) {
            assertEquals(owner.getId(), getId());
            assertEquals(PhaseStep.UPKEEP, game.getTurnStepType());
            assertTrue(result.has("upkeep"));
            assertNull(privateCard);
            assertEquals(1, cards.size());
            privateCard = cards.getCards(game).iterator().next();
            assertEquals(library.get(0), privateCard.getId());
            assertTrue(game.getState().getRevealed().values().stream()
                    .noneMatch(window -> window.contains(privateCard.getId())));
            super.lookAtCards(message, cards, game);
        }

        @Override public boolean chooseUse(Outcome outcome, String message, Ability ability, Game game) {
            if (source == null || !source.equals(ability.getSourceId())) {
                return super.chooseUse(outcome, message, ability, game);
            }
            assertEquals(owner.getId(), getId());
            assertEquals(PhaseStep.UPKEEP, game.getTurnStepType());
            assertNotNull(privateCard);
            assertFalse(look.has("card"));
            if (input.has("response")) assertNull(game.getPermanent(source));
            boolean answer = input.get("reveal").getAsBoolean();
            look.addProperty("card", privateCard.getName());
            look.addProperty("reveal", answer);
            return answer;
        }

        @Override public void revealCards(Ability ability, Cards cards, Game game) {
            assertEquals(owner.getId(), getId());
            assertEquals(source, ability.getSourceId());
            assertTrue(look.get("reveal").getAsBoolean());
            assertEquals(1, cards.size());
            assertTrue(cards.contains(privateCard.getId()));
            super.revealCards(ability, cards, game);
            assertTrue(game.getState().getRevealed().values().stream()
                    .anyMatch(window -> window.contains(privateCard.getId())));
            revealed.add(privateCard.getName());
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private List<Card> library(Game game) {
        Library cards = game.getPlayer(owner.getId()).getLibrary();
        return new ArrayList<>(cards.getTopCards(game, cards.size()));
    }

    private JsonObject face(Permanent card, Game game) {
        assertTrue(card.isCreature(game));
        assertEquals(owner.getId(), card.getControllerId());
        JsonObject result = new JsonObject();
        result.addProperty("name", card.getName());
        result.addProperty("power", card.getPower().getValue());
        result.addProperty("toughness", card.getToughness().getValue());
        result.addProperty("blue", card.getColor(game).isBlue() && card.getColor(game).getColorCount() == 1);
        result.addProperty("human", card.hasSubtype(SubType.HUMAN, game));
        result.addProperty("wizard", card.hasSubtype(SubType.WIZARD, game));
        result.addProperty("insect", card.hasSubtype(SubType.INSECT, game));
        result.addProperty("flying", card.hasAbility(FlyingAbility.getInstance(), game));
        result.addProperty("mana_value", card.getManaValue());
        result.addProperty("same_object", source.equals(card.getId())
                && card.getZoneChangeCounter(game) == battlefieldCounter);
        return result;
    }

    private void capture(Game game) {
        StackObject top = game.getStack().getFirstOrNull();
        if (game.getTurnNum() == 1 && game.getTurnStepType() == PhaseStep.PRECOMBAT_MAIN) {
            if (source == null && top instanceof Spell && FRONT.equals(top.getName())) {
                source = top.getSourceId();
                castCounter = game.getState().getZoneChangeCounter(source);
                assertEquals(owner.getId(), top.getControllerId());
                assertEquals(1, top.getStackAbility().getManaCostsToPay().getPayment().count());
            }
            if (source != null && !result.has("cast") && game.getPermanent(source) != null) {
                Permanent permanent = game.getPermanent(source);
                battlefieldCounter = permanent.getZoneChangeCounter(game);
                assertNotEquals(castCounter, battlefieldCounter);
                result.add("cast", face(permanent, game));
                library = library(game).stream().map(Card::getId).collect(Collectors.toList());
            }
        }
        if (game.getTurnStepType() != PhaseStep.UPKEEP) return;
        if (game.getTurnNum() == 2) {
            assertEquals(opponent.getId(), game.getActivePlayerId());
            assertTrue(game.getStack().isEmpty());
        }
        if (game.getTurnNum() != 3) return;
        assertEquals(owner.getId(), game.getActivePlayerId());
        if (!result.has("upkeep") && top instanceof StackAbility) {
            assertTrue(result.has("cast"));
            assertTrue(top.getStackAbility() instanceof TriggeredAbility);
            assertEquals(source, top.getSourceId());
            assertEquals(owner.getId(), top.getControllerId());
            assertTrue(top.getStackAbility().getTargets().isEmpty());
            JsonObject upkeep = new JsonObject();
            upkeep.addProperty("trigger_controller", "owner");
            upkeep.addProperty("stack_count", game.getStack().size());
            result.add("upkeep", upkeep);
        }
        if (!result.has("upkeep") || top != null || result.has("resolution")) return;
        assertEquals(library, library(game).stream().map(Card::getId).collect(Collectors.toList()));
        assertTrue(game.getPlayer(owner.getId()).getHand().isEmpty());
        assertEquals(!library.isEmpty(), look.has("card"));
        result.add("look", library.isEmpty() ? JsonNull.INSTANCE : look);
        Permanent permanent = game.getPermanent(source);
        if (input.has("response")) {
            assertNull(permanent);
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(source));
            assertEquals(FRONT, game.getCard(source).getName());
        }
        JsonObject resolution = new JsonObject();
        resolution.add("permanent", permanent == null ? JsonNull.INSTANCE : face(permanent, game));
        resolution.add("revealed", JSON.toJsonTree(revealed));
        resolution.add("library", JSON.toJsonTree(library(game).stream()
                .map(Card::getName).collect(Collectors.toList())));
        resolution.addProperty("stack_count", game.getStack().size());
        result.add("resolution", resolution);
    }

    @Test public void delver() throws Exception {
        owner = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = owner;
        skipInitShuffling();
        removeAllCardsFromLibrary(owner);
        removeAllCardsFromLibrary(opponent);
        JsonArray cards = input.getAsJsonArray("library");
        for (int i = cards.size() - 1; i >= 0; i--) {
            addCard(Zone.LIBRARY, owner, cards.get(i).getAsString());
        }
        addCard(Zone.LIBRARY, opponent, "Plains");
        addCard(Zone.HAND, owner, FRONT);
        addCard(Zone.BATTLEFIELD, owner, "Island");
        addCard(Zone.BATTLEFIELD, opponent, "Mountain");
        addCard(Zone.HAND, opponent,
                input.has("response") ? input.get("response").getAsString() : "Stifle");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, owner, FRONT);
        if (input.has("response")) castSpell(3, PhaseStep.UPKEEP, opponent, "Lightning Bolt", FRONT);
        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.DRAW);
        execute();

        assertTrue(result.toString(), result.has("resolution"));
        String file = input.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty("magicai.delver.output"), file),
                result.toString().getBytes(StandardCharsets.UTF_8));
    }
}
