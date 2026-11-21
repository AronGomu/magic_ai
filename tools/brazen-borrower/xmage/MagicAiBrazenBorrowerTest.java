package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.Mana;
import mage.abilities.ActivatedAbility;
import mage.abilities.SpellAbility;
import mage.abilities.keyword.FlashAbility;
import mage.abilities.keyword.FlyingAbility;
import mage.cards.AdventureCard;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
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
import java.util.Arrays;
import java.util.List;
import java.util.Set;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiBrazenBorrowerTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String BORROWER = "Brazen Borrower";
    private static final String THEFT = "Petty Theft";
    private static final String GROUND = "Grizzly Bears";
    private static final String FLIER = "Ornithopter";
    private static final String PIKER = "Goblin Piker";
    private static final String CRYPT = "Tormod's Crypt";
    private final String name;
    private final JsonObject input;
    private final boolean mirrored;
    private final String result;
    private final JsonObject trace = new JsonObject();
    private TestPlayer owner;
    private TestPlayer opponent;
    private UUID physical;
    private UUID oldExile;
    private UUID adventureFace;
    private UUID target;
    private int handCounter;
    private int targetCounter;
    private int creatureStackCounter;
    private JsonObject creatureStack;

    public MagicAiBrazenBorrowerTest(String name, JsonObject input, boolean mirrored) {
        this.name = name + (mirrored ? "-Two" : "-One");
        this.input = input;
        this.mirrored = mirrored;
        result = input.get("result").getAsString();
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        byte[] fixture = Files.readAllBytes(Paths.get(System.getProperty("magicai.borrower.input")));
        JsonParser.parseString(new String(fixture, StandardCharsets.UTF_8))
                .getAsJsonArray().forEach(entry -> {
                    JsonObject input = entry.getAsJsonObject();
                    String name = input.get("name").getAsString();
                    rows.add(new Object[]{name, input, false});
                    rows.add(new Object[]{name, input, true});
                });
        return rows;
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }
        @Override public boolean priority(Game game) {
            capture(game, this);
            boolean acted = super.priority(game);
            capture(game, this);
            return acted;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    @Test public void borrower() throws Exception {
        owner = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        boolean combat = result.equals("combat");
        activePlayer = combat ? opponent : owner;
        skipInitShuffling();
        removeAllCardsFromLibrary(owner);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.HAND, owner, BORROWER);
        addCard(Zone.BATTLEFIELD, combat ? opponent : owner, GROUND);
        addCard(Zone.BATTLEFIELD, opponent, "Forest");
        addCard(Zone.BATTLEFIELD, owner, "Island", input.get("islands").getAsInt());
        if (input.get("target").getAsBoolean()) {
            addCard(Zone.BATTLEFIELD, opponent, PIKER);
            if (!result.equals("availability")) addCard(Zone.BATTLEFIELD, opponent, CRYPT);
        }
        if (result.equals("resolve")) addCard(Zone.EXILED, owner, BORROWER);
        if (result.equals("fizzle")) {
            addCard(Zone.BATTLEFIELD, opponent, "Mountain");
            addCard(Zone.HAND, opponent, "Lightning Bolt");
        }
        if (result.equals("counter")) {
            addCard(Zone.BATTLEFIELD, opponent, "Island", 2);
            addCard(Zone.HAND, opponent, "Counterspell");
        }
        if (combat) {
            assertNotEquals(activePlayer.getId(), owner.getId());
            addCard(Zone.BATTLEFIELD, opponent, FLIER);
            castSpell(1, MAIN, owner, BORROWER);
            attack(1, opponent, GROUND);
            attack(1, opponent, FLIER);
            block(1, owner, BORROWER, FLIER);
        } else if (!result.equals("availability")) {
            castSpell(1, MAIN, owner, THEFT, PIKER);
            if (result.equals("fizzle")) {
                castSpell(1, MAIN, opponent, "Lightning Bolt", PIKER, THEFT);
            } else if (result.equals("counter")) {
                castSpell(1, MAIN, opponent, "Counterspell", THEFT, THEFT);
            }
            waitStackResolved(1, MAIN, owner);
            if (result.equals("resolve")) castSpell(1, MAIN, owner, BORROWER, true);
        }
        setStrictChooseMode(true);
        setStopAt(1, combat ? PhaseStep.POSTCOMBAT_MAIN : PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(trace.toString(), trace.has("initial"));
        assertEquals(!combat && !result.equals("availability"), trace.has("departed"));
        assertEquals(combat || result.equals("resolve"), trace.has("creature"));
        if (combat) {
            assertLife(owner, 18);
            assertGraveyardCount(opponent, FLIER, 1);
        }
        if (result.equals("resolve")) {
            assertExileCount(owner, BORROWER, 1);
            assertEquals(Zone.EXILED, currentGame.getState().getZone(oldExile));
        }
        Files.write(Paths.get(System.getProperty("magicai.borrower.output"), name + ".json"),
                trace.toString().getBytes(StandardCharsets.UTF_8));
    }

    private void capture(Game game, TestPlayer priorityPlayer) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        assertEquals(activePlayer.getId(), game.getActivePlayerId());
        if (!trace.has("initial") && priorityPlayer.getId().equals(owner.getId())) {
            captureInitial(game, priorityPlayer);
        }
        Spell theft = spell(game, THEFT);
        if (theft != null && !trace.has("adventure")) {
            assertEquals(owner.getId(), theft.getControllerId());
            assertEquals(physical, theft.getCard().getMainCard().getId());
            assertEquals(adventureFace, theft.getCard().getId());
            assertNotEquals(physical, theft.getId());
            assertEquals(target, theft.getSpellAbility().getFirstTarget());
            JsonObject point = new JsonObject();
            point.add("stack", face(game, theft.getCard(), theft));
            point.add("payment", payment(theft));
            point.addProperty("target", game.getPermanent(target).getName());
            trace.add("adventure", point);
        }
        if (game.getStack().isEmpty() && trace.has("adventure") && !trace.has("departed")
                && priorityPlayer.getId().equals(owner.getId())) {
            captureDeparture(game, priorityPlayer);
        }
        Spell borrower = spell(game, BORROWER);
        if (borrower != null && creatureStack == null) {
            assertEquals(owner.getId(), borrower.getControllerId());
            assertEquals(physical, borrower.getCard().getId());
            creatureStackCounter = game.getState().getZoneChangeCounter(physical);
            assertNotEquals(handCounter, creatureStackCounter);
            creatureStack = new JsonObject();
            creatureStack.add("stack", face(game, borrower.getCard(), borrower));
            creatureStack.add("payment", payment(borrower));
        }
        if (creatureStack != null && game.getStack().isEmpty() && !trace.has("creature")) {
            Permanent permanent = game.getPermanent(physical);
            assertNotNull(permanent);
            assertNotEquals(creatureStackCounter, permanent.getZoneChangeCounter(game));
            creatureStack.add("stats", JSON.toJsonTree(Arrays.asList(
                    permanent.getPower().getValue(), permanent.getToughness().getValue())));
            creatureStack.addProperty("flash", permanent.hasAbility(FlashAbility.getInstance(), game));
            creatureStack.addProperty("flying", permanent.hasAbility(FlyingAbility.getInstance(), game));
            trace.add("creature", creatureStack);
            if (result.equals("combat")) {
                List<String> eligible = game.getBattlefield().getAllActivePermanents(opponent.getId())
                        .stream().filter(p -> p.isCreature(game) && permanent.canBlock(p.getId(), game))
                        .map(Permanent::getName).sorted().collect(Collectors.toList());
                trace.add("blockable_attackers", JSON.toJsonTree(eligible));
            }
        }
    }

    private void captureInitial(Game game, TestPlayer priorityPlayer) {
        Card hand = game.getPlayer(owner.getId()).getHand().getCards(game).stream()
                .filter(c -> c.getName().equals(BORROWER)).findFirst().orElseThrow(AssertionError::new);
        physical = hand.getId();
        handCounter = hand.getZoneChangeCounter(game);
        if (result.equals("resolve")) {
            oldExile = game.getExile().getCardsOwned(game, owner.getId()).stream()
                    .filter(c -> c.getName().equals(BORROWER)).findFirst().orElseThrow(AssertionError::new).getId();
        }
        if (input.get("target").getAsBoolean()) {
            Permanent piker = game.getBattlefield().getAllActivePermanents(opponent.getId()).stream()
                    .filter(p -> p.getName().equals(PIKER)).findFirst().orElseThrow(AssertionError::new);
            target = piker.getId();
            targetCounter = piker.getZoneChangeCounter(game);
        }
        Card option = ((AdventureCard) hand).getSpellCard();
        adventureFace = option.getId();
        SpellAbility ability = option.getSpellAbility().copy();
        ability.setControllerId(owner.getId());
        Set<UUID> candidates = ability.getTargets().get(0).possibleTargets(owner.getId(), ability, game);
        List<String> names = candidates.stream().map(game::getPermanent).map(Permanent::getName)
                .sorted().collect(Collectors.toList());
        JsonObject initial = new JsonObject();
        initial.add("hand", face(game, hand, null));
        initial.add("targets", JSON.toJsonTree(names));
        initial.add("payable", JSON.toJsonTree(choices(game, priorityPlayer)));
        trace.add("initial", initial);
    }

    private void captureDeparture(Game game, TestPlayer priorityPlayer) {
        boolean success = result.equals("resolve");
        Zone zone = success ? Zone.EXILED : Zone.GRAVEYARD;
        assertEquals(zone, game.getState().getZone(physical));
        Card departed = game.getCard(physical);
        assertNotNull(departed);
        assertNotEquals(handCounter, departed.getZoneChangeCounter(game));
        assertEquals(BORROWER, departed.getName());
        Zone targetZone = success ? Zone.HAND : (result.equals("fizzle") ? Zone.GRAVEYARD : Zone.BATTLEFIELD);
        assertEquals(targetZone, game.getState().getZone(target));
        Card finalTarget = game.getCard(target);
        assertEquals(opponent.getId(), finalTarget.getOwnerId());
        assertEquals(targetZone == Zone.BATTLEFIELD, targetCounter == finalTarget.getZoneChangeCounter(game));
        assertTrue(game.getBattlefield().getAllActivePermanents(opponent.getId()).stream()
                .anyMatch(p -> p.getName().equals(CRYPT)));
        if (success) {
            assertTrue(game.getPlayer(opponent.getId()).getHand().contains(target));
            assertFalse(priorityPlayer.getPlayable(game, true).stream()
                    .anyMatch(ability -> oldExile.equals(ability.getSourceId())));
        }
        JsonObject end = new JsonObject();
        end.add("face", face(game, departed, null));
        end.addProperty("zone", success ? "Exile" : "Graveyard");
        end.add("playable", JSON.toJsonTree(choices(game, priorityPlayer)));
        end.addProperty("target_zone", targetZone == Zone.HAND ? "Hand"
                : targetZone == Zone.GRAVEYARD ? "Graveyard" : "Battlefield");
        trace.add("departed", end);
    }

    private static List<Boolean> choices(Game game, TestPlayer actor) {
        List<ActivatedAbility> abilities = actor.getPlayable(game, true);
        return Arrays.asList(abilities.stream().anyMatch(a -> a.toString().startsWith("Cast " + BORROWER)),
                abilities.stream().anyMatch(a -> a.toString().startsWith("Cast " + THEFT)));
    }

    private static Spell spell(Game game, String name) {
        return game.getStack().stream().filter(Spell.class::isInstance).map(Spell.class::cast)
                .filter(spell -> name.equals(spell.getName())).findFirst().orElse(null);
    }

    private static JsonObject face(Game game, Card card, Spell spell) {
        JsonObject row = new JsonObject();
        row.addProperty("name", spell == null ? card.getName() : spell.getName());
        row.addProperty("mana_value", spell == null ? card.getManaValue() : spell.getManaValue());
        row.addProperty("blue", card.getColor(game).isBlue() && card.getColor(game).getColorCount() == 1);
        row.addProperty("creature", card.getCardType(game).contains(CardType.CREATURE));
        row.addProperty("instant", card.getCardType(game).contains(CardType.INSTANT));
        List<String> subtypes = new ArrayList<>();
        card.getSubtype(game).forEach(subtype -> subtypes.add(subtype.toString()));
        subtypes.sort(String::compareTo);
        row.add("subtypes", JSON.toJsonTree(subtypes));
        return row;
    }

    private static com.google.gson.JsonElement payment(Spell spell) {
        Mana mana = spell.getSpellAbility().getManaCostsToPay().getPayment();
        return JSON.toJsonTree(new int[]{
                mana.getWhite(), mana.getBlue(), mana.getBlack(), mana.getRed(), mana.getGreen(), mana.getColorless()
        });
    }
}
