package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.SpellAbility;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.permanent.token.FishToken;
import mage.game.stack.Spell;
import mage.target.Target;
import mage.target.TargetPermanent;
import mage.target.common.TargetOpponent;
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
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

/** Drives the pinned printed spell and observes the native non-target choice. */
@RunWith(Parameterized.class)
public class MagicAiEndOfTheHuntTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.hunt.";
    private static final String CARD = "End of the Hunt";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final JsonObject window;
    private final int seat;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID handId;
    private int handStamp;
    private int stackStamp;
    private UUID chosen;
    private int chosenStamp;
    private boolean chosenToken;
    private boolean sawResponse;

    public MagicAiEndOfTheHuntTest(String name, JsonObject window, int seat) {
        this.window = window;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{0}, seat={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))),
                StandardCharsets.UTF_8);
        JsonParser.parseString(input).getAsJsonArray().forEach(entry -> {
            JsonObject row = entry.getAsJsonObject();
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {row.get("name").getAsString(), row, seat});
        });
        return rows;
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override public boolean priority(Game game) {
            observeResponse(game);
            boolean acted = super.priority(game);
            observeResponse(game);
            return acted;
        }

        @Override public boolean choose(Outcome outcome, Target target, Ability source, Game game) {
            if (!(target instanceof TargetPermanent) || !source.getSourceId().equals(handId)) {
                return super.choose(outcome, target, source, game);
            }
            assertEquals(opponent.getId(), getId());
            assertEquals(caster.getId(), source.getControllerId());
            assertTrue(target.isNotTarget());
            assertEquals(1, target.getMinNumberOfTargets());
            assertEquals(1, target.getMaxNumberOfTargets());
            assertNull(chosen);
            List<Permanent> candidates = target.possibleTargets(getId(), source, game).stream()
                    .map(game::getPermanent).collect(Collectors.toList());
            assertTrue(candidates.stream().allMatch(card -> card.getControllerId().equals(getId())
                    && (card.getCardType(game).contains(CardType.CREATURE)
                        || card.getCardType(game).contains(CardType.PLANESWALKER))));
            List<String> names = candidates.stream().map(Card::getName).sorted().collect(Collectors.toList());
            assertEquals(window.get("candidates"), JSON.toJsonTree(names));
            Permanent permanent = candidates.stream().filter(card -> card.getName().equals(field("selected")))
                    .findFirst().orElseThrow(AssertionError::new);
            chosen = permanent.getId();
            chosenStamp = permanent.getZoneChangeCounter(game);
            chosenToken = permanent.isToken();
            JsonObject decision = new JsonObject();
            decision.addProperty("chooser", "opponent");
            decision.add("candidates", JSON.toJsonTree(names));
            decision.addProperty("selected", permanent.getName());
            JsonObject before = window.has("response") ? result.getAsJsonObject("after_response")
                    : result.getAsJsonObject("cast").getAsJsonObject("public");
            JsonObject duringChoice = publicState(game);
            // Count the resolving spell as in the last observable stack frame.
            duringChoice.add("stack_size", before.get("stack_size"));
            assertEquals(before, duringChoice);
            decision.add("public", duringChoice);
            result.add("decision", decision);
            target.addTarget(chosen, source, game);
            return true;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private String field(String name) {
        return window.get(name).getAsString();
    }

    private JsonObject publicState(Game game) {
        List<TestPlayer> seats = Arrays.asList(caster, opponent);
        JsonObject state = new JsonObject();
        state.add("battlefield", JSON.toJsonTree(seats.stream().map(player ->
                game.getBattlefield().getAllActivePermanents().stream()
                        .filter(card -> card.getOwnerId().equals(player.getId()))
                        .map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        state.add("graveyard", JSON.toJsonTree(seats.stream().map(player ->
                game.getPlayer(player.getId()).getGraveyard().getCards(game).stream()
                        .map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        state.add("exile", JSON.toJsonTree(seats.stream().map(player ->
                game.getExile().getCardsOwned(game, player.getId()).stream()
                        .map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        state.add("life", JSON.toJsonTree(seats.stream().map(player -> game.getPlayer(player.getId()).getLife())
                .collect(Collectors.toList())));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private boolean hexproofResponse() {
        return window.has("response") && "Veil of Summer".equals(field("response"));
    }

    private void observeResponse(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN
                || !window.has("response") || !result.has("cast") || result.has("after_response")) return;
        if (!(game.getStack().getFirstOrNull() instanceof Spell)) return;
        Spell spell = (Spell) game.getStack().getFirstOrNull();
        if (game.getStack().size() == 2 && field("response").equals(spell.getName())) {
            assertEquals(opponent.getId(), spell.getControllerId());
            sawResponse = true;
        }
        if (sawResponse && game.getStack().size() == 1 && handId.equals(spell.getSourceId())) {
            SpellAbility ability = spell.getSpellAbility();
            assertEquals(!hexproofResponse(), ability.getTargets().get(0).isLegal(ability, game));
            result.add("after_response", publicState(game));
        }
    }

    @Test public void endOfTheHunt() throws Exception {
        caster = seat == 0 ? playerA : playerB;
        opponent = seat == 0 ? playerB : playerA;
        activePlayer = caster;
        result.add("decision", JsonNull.INSTANCE);
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, caster, "Plains", 2);
        addCard(Zone.LIBRARY, opponent, "Forest", 2);
        addCard(Zone.HAND, caster, CARD);
        addCard(Zone.BATTLEFIELD, caster, "Swamp");
        addCard(Zone.BATTLEFIELD, caster, "Island");
        addCard(Zone.BATTLEFIELD, caster, "Goblin Piker");
        addCard(Zone.GRAVEYARD, caster, "Ponder");
        addCard(Zone.HAND, opponent, "Brainstorm");
        addCard(Zone.GRAVEYARD, opponent, "Preordain");
        addCard(Zone.EXILED, opponent, "Spell Pierce");
        window.getAsJsonArray("battlefield").forEach(card -> {
            if (!"Fish Token".equals(card.getAsString())) addCard(Zone.BATTLEFIELD, opponent, card.getAsString());
        });
        if (window.has("response")) {
            addCard(Zone.HAND, opponent, field("response"));
            addCard(Zone.BATTLEFIELD, opponent, hexproofResponse() ? "Forest" : "Mountain");
        }
        Map<UUID, Integer> preserved = new LinkedHashMap<>();
        runCode("observe printed targeting and starting state", 1, MAIN, caster, (info, player, game) -> {
            if (window.getAsJsonArray("battlefield").contains(JSON.toJsonTree("Fish Token"))) {
                assertTrue(new FishToken().putOntoBattlefield(1, game, null, opponent.getId()));
                game.applyEffects();
            }
            for (Card card : player.getGraveyard().getCards(game)) {
                preserved.put(card.getId(), card.getZoneChangeCounter(game));
            }
            for (Card card : game.getPlayer(opponent.getId()).getGraveyard().getCards(game)) {
                preserved.put(card.getId(), card.getZoneChangeCounter(game));
            }
            for (Card card : game.getExile().getCardsOwned(game, opponent.getId())) {
                preserved.put(card.getId(), card.getZoneChangeCounter(game));
            }
            Card hand = player.getHand().getCards(game).stream().filter(card -> CARD.equals(card.getName()))
                    .findFirst().orElseThrow(AssertionError::new);
            handId = hand.getId();
            handStamp = hand.getZoneChangeCounter(game);
            assertTrue(hand.getCardType(game).contains(CardType.SORCERY));
            SpellAbility ability = hand.getSpellAbility();
            ability.setControllerId(caster.getId());
            assertEquals(1, ability.getTargets().size());
            Target target = ability.getTargets().get(0);
            assertTrue(target instanceof TargetOpponent);
            assertFalse(target.isNotTarget());
            assertEquals(1, target.getMinNumberOfTargets());
            assertEquals(1, target.getMaxNumberOfTargets());
            assertEquals(Collections.singleton(opponent.getId()), target.possibleTargets(caster.getId(), ability, game));
            JsonObject initial = new JsonObject();
            initial.add("public", publicState(game));
            initial.addProperty("mana_value", hand.getManaValue());
            initial.add("target_options", JSON.toJsonTree(Collections.singletonList("opponent")));
            initial.add("target_count", JSON.toJsonTree(Arrays.asList(target.getMinNumberOfTargets(), target.getMaxNumberOfTargets())));
            result.add("initial", initial);
        });
        castSpell(1, MAIN, caster, CARD, opponent);
        runCode("observe the announced target and payment", 1, MAIN, caster, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            Spell spell = (Spell) game.getStack().peek();
            assertEquals(caster.getId(), spell.getControllerId());
            assertEquals(handId, spell.getSourceId());
            stackStamp = game.getState().getZoneChangeCounter(handId);
            assertNotEquals(handStamp, stackStamp);
            assertTrue(spell.getCardType(game).contains(CardType.SORCERY));
            assertTrue(spell.getColor(game).isBlack() && spell.getColor(game).getColorCount() == 1);
            SpellAbility ability = spell.getSpellAbility();
            assertEquals(1, ability.getTargets().size());
            Target target = ability.getTargets().get(0);
            assertEquals(Collections.singletonList(opponent.getId()), target.getTargets());
            assertTrue(target.isLegal(ability, game));
            assertTrue(game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getControllerId().equals(caster.getId()) && card.isLand(game))
                    .allMatch(Permanent::isTapped));
            JsonObject cast = new JsonObject();
            cast.addProperty("target", "opponent");
            cast.addProperty("mana_value", spell.getManaValue());
            cast.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
            cast.addProperty("black_paid", spell.getStackAbility().getManaCostsToPay().getPayment().getBlack());
            cast.add("public", publicState(game));
            result.add("cast", cast);
        });
        if (window.has("response")) {
            castSpell(1, MAIN, opponent, field("response"),
                    hexproofResponse() ? TestPlayer.NO_TARGET : "Murktide Regent", CARD);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        assertTrue(result.has("cast"));
        assertEquals(window.has("response"), result.has("after_response"));
        if (!result.has("after_response")) result.add("after_response", JsonNull.INSTANCE);
        assertTrue(game.getStack().isEmpty());
        boolean replaced = window.getAsJsonArray("battlefield").contains(JSON.toJsonTree("Leyline of the Void"));
        assertEquals(replaced ? Zone.EXILED : Zone.GRAVEYARD, game.getState().getZone(handId));
        assertNotEquals(stackStamp, game.getState().getZoneChangeCounter(handId));
        assertEquals(window.get("selected").isJsonNull(), chosen == null);
        if (chosen != null) {
            assertNull(game.getPermanent(chosen));
            if (chosenToken) {
                assertFalse(game.getExile().getAllCards(game).stream().anyMatch(card -> card.getId().equals(chosen)));
            } else {
                assertEquals(Zone.EXILED, game.getState().getZone(chosen));
                assertNotEquals(chosenStamp, game.getState().getZoneChangeCounter(chosen));
            }
        }
        preserved.forEach((id, stamp) -> assertEquals(stamp.intValue(), game.getState().getZoneChangeCounter(id)));
        result.add("final", publicState(game));
        Files.write(Paths.get(System.getProperty(IO + "output"),
                field("name") + (seat == 0 ? "-One.json" : "-Two.json")),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
