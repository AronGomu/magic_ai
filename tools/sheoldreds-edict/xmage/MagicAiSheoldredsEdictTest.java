package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.Mode;
import mage.abilities.Modes;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.permanent.token.FishToken;
import mage.game.permanent.token.SoldierToken;
import mage.game.permanent.token.Token;
import mage.game.stack.Spell;
import mage.game.stack.StackObject;
import mage.target.Target;
import mage.target.common.TargetSacrifice;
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
import java.util.List;
import java.util.Set;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

/** Records XMage's mode choice at announcement and the non-target choice during resolution. */
@RunWith(Parameterized.class)
public class MagicAiSheoldredsEdictTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String EDICT = "Sheoldred's Edict";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final JsonObject window;
    private final String name;
    private final boolean mirrored;
    private final int mode;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID handId;
    private int handStamp;
    private int stackStamp;
    private int modeChoices;
    private UUID sacrificed;
    private int sacrificeStamp;
    private boolean sacrificedToken;

    public MagicAiSheoldredsEdictTest(String name, JsonObject window, boolean mirrored) {
        this.name = name;
        this.window = window;
        this.mirrored = mirrored;
        this.mode = window.get("mode").getAsInt();
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(
                System.getProperty("magicai.edict.input"))), StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(input).getAsJsonArray().forEach(entry -> {
            JsonObject row = entry.getAsJsonObject();
            for (boolean mirrored : new boolean[] {false, true}) {
                rows.add(new Object[] {row.get("name").getAsString(), row, mirrored});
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

        @Override public Mode chooseMode(Modes modes, Ability source, Game game) {
            assertEquals(handId, source.getSourceId());
            assertEquals(caster.getId(), getId());
            assertEquals(caster.getId(), source.getControllerId());
            List<Mode> options = modes.getAvailableModes(source, game);
            List<Integer> allowed = new ArrayList<>();
            for (int i = 0; i < modes.size(); i++) {
                Mode option = modes.get(modes.getModeId(i + 1));
                if (options.contains(option) && option.getTargets().canChoose(getId(), source, game)) {
                    allowed.add(i);
                }
            }
            result.getAsJsonObject("initial").add("modes", JSON.toJsonTree(allowed));
            assertTrue(allowed.contains(mode));
            modeChoices++;
            return modes.get(modes.getModeId(mode + 1));
        }

        @Override public boolean choose(Outcome outcome, Target target, Ability source, Game game) {
            if (!(target instanceof TargetSacrifice) || !handId.equals(source.getSourceId())) {
                return super.choose(outcome, target, source, game);
            }
            assertEquals(Outcome.Sacrifice, outcome);
            assertEquals(opponent.getId(), getId());
            assertEquals(caster.getId(), source.getControllerId());
            assertTrue(target.isNotTarget());
            assertEquals(1, target.getMinNumberOfTargets());
            assertEquals(1, target.getMaxNumberOfTargets());
            assertNull(sacrificed);
            Set<UUID> choices = target.possibleTargets(getId(), source, game);
            List<Permanent> candidates = choices.stream().map(game::getPermanent).collect(Collectors.toList());
            assertTrue(candidates.stream().allMatch(card -> card.getControllerId().equals(getId())));
            List<String> names = candidates.stream().map(Card::getName).sorted().collect(Collectors.toList());
            assertEquals(window.get("candidates"), JSON.toJsonTree(names));
            String selected = window.get("sacrifice").getAsString();
            Permanent permanent = candidates.stream().filter(card -> card.getName().equals(selected))
                    .findFirst().orElseThrow(AssertionError::new);
            sacrificed = permanent.getId();
            sacrificeStamp = permanent.getZoneChangeCounter(game);
            sacrificedToken = permanent.isToken();
            JsonObject decision = new JsonObject();
            decision.addProperty("chooser", "opponent");
            decision.add("candidates", JSON.toJsonTree(names));
            decision.addProperty("selected", permanent.getName());
            result.add("decision", decision);
            target.addTarget(sacrificed, source, game);
            return true;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private JsonObject publicState(Game game) {
        List<List<String>> battlefield = new ArrayList<>();
        List<List<String>> graveyard = new ArrayList<>();
        List<List<String>> exile = new ArrayList<>();
        for (TestPlayer seat : Arrays.asList(caster, opponent)) {
            battlefield.add(game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getOwnerId().equals(seat.getId()))
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            graveyard.add(game.getPlayer(seat.getId()).getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            exile.add(game.getExile().getAllCards(game).stream()
                    .filter(card -> card.getOwnerId().equals(seat.getId()))
                    .map(Card::getName).sorted().collect(Collectors.toList()));
        }
        JsonObject state = new JsonObject();
        state.add("battlefield", JSON.toJsonTree(battlefield));
        state.add("graveyard", JSON.toJsonTree(graveyard));
        state.add("exile", JSON.toJsonTree(exile));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private void addPermanents(String key, TestPlayer player) {
        window.getAsJsonArray(key).forEach(card -> {
            if (!card.getAsString().endsWith(" Token")) addCard(Zone.BATTLEFIELD, player, card.getAsString());
        });
    }

    private void addTokens(String key, TestPlayer player, Game game) {
        window.getAsJsonArray(key).forEach(card -> {
            Token token;
            switch (card.getAsString()) {
                case "Fish Token": token = new FishToken(); break;
                case "Soldier Token": token = new SoldierToken(); break;
                default: return;
            }
            assertTrue(token.putOntoBattlefield(1, game, null, player.getId()));
        });
    }

    private void captureInitial(Game game) {
        addTokens("caster_battlefield", caster, game);
        addTokens("opponent_battlefield", opponent, game);
        game.applyEffects();
        Card hand = game.getPlayer(caster.getId()).getHand().getCards(game).stream()
                .filter(card -> EDICT.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
        handId = hand.getId();
        handStamp = hand.getZoneChangeCounter(game);
        assertTrue(hand.getCardType(game).contains(CardType.INSTANT));
        Modes modes = hand.getSpellAbility().getModes();
        assertEquals(1, modes.getMinModes());
        assertEquals(1, modes.getMaxModes(game, hand.getSpellAbility()));
        assertEquals(3, modes.size());
        List<List<Integer>> counts = new ArrayList<>();
        for (int i = 0; i < modes.size(); i++) {
            assertTrue(modes.get(modes.getModeId(i + 1)).getTargets().isEmpty());
            counts.add(Arrays.asList(0, 0));
        }
        JsonObject initial = new JsonObject();
        initial.add("public", publicState(game));
        initial.addProperty("mana_value", hand.getManaValue());
        initial.add("target_counts", JSON.toJsonTree(counts));
        result.add("initial", initial);
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        if (!result.has("initial")) captureInitial(game);
        if (result.has("cast")) return;
        StackObject top = game.getStack().getFirstOrNull();
        if (!(top instanceof Spell) || !EDICT.equals(top.getName())) return;
        Spell spell = (Spell) top;
        assertEquals(1, game.getStack().size());
        assertEquals(handId, spell.getSourceId());
        assertEquals(caster.getId(), spell.getControllerId());
        stackStamp = game.getState().getZoneChangeCounter(handId);
        assertNotEquals(handStamp, stackStamp);
        Modes modes = spell.getSpellAbility().getModes();
        assertEquals(Collections.singletonList(modes.getModeId(mode + 1)), modes.getSelectedModes());
        assertTrue(modes.getMode().getTargets().isEmpty());
        assertEquals(2, spell.getStackAbility().getManaCostsToPay().getPayment().count());
        List<String> tapped = game.getBattlefield().getAllActivePermanents().stream()
                .filter(card -> card.getControllerId().equals(caster.getId()) && card.isTapped())
                .map(Card::getName).sorted().collect(Collectors.toList());
        assertEquals(Arrays.asList("Island", "Swamp"), tapped);
        JsonObject cast = new JsonObject();
        cast.addProperty("mode", mode);
        cast.addProperty("mana_value", spell.getManaValue());
        cast.add("targets", JSON.toJsonTree(Collections.emptyList()));
        cast.add("tapped", JSON.toJsonTree(tapped));
        cast.add("public", publicState(game));
        result.add("cast", cast);
    }

    @Test public void sheoldredsEdict() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = window.has("off_turn") && window.get("off_turn").getAsBoolean() ? opponent : caster;
        result.add("decision", JsonNull.INSTANCE);
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, caster, "Plains");
        addCard(Zone.LIBRARY, opponent, "Forest");
        addCard(Zone.HAND, caster, EDICT);
        addCard(Zone.HAND, opponent, "Ponder");
        addCard(Zone.BATTLEFIELD, caster, "Swamp");
        addCard(Zone.BATTLEFIELD, caster, "Island");
        addPermanents("caster_battlefield", caster);
        addPermanents("opponent_battlefield", opponent);
        castSpell(1, MAIN, caster, EDICT);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        assertEquals(1, modeChoices);
        assertTrue(result.has("cast"));
        assertTrue(game.getStack().isEmpty());
        assertEquals(Zone.GRAVEYARD, game.getState().getZone(handId));
        assertNotEquals(stackStamp, game.getState().getZoneChangeCounter(handId));
        assertEquals(window.get("sacrifice").isJsonNull(), sacrificed == null);
        if (sacrificed != null) {
            assertNull(game.getPermanent(sacrificed));
            if (!sacrificedToken) {
                Zone destination = window.has("exile") && window.get("exile").getAsBoolean()
                        ? Zone.EXILED : Zone.GRAVEYARD;
                assertEquals(destination, game.getState().getZone(sacrificed));
                assertNotEquals(sacrificeStamp, game.getState().getZoneChangeCounter(sacrificed));
            }
        }
        result.add("final", publicState(game));
        Files.write(Paths.get(System.getProperty("magicai.edict.output"),
                name + (mirrored ? "-Two.json" : "-One.json")), JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
