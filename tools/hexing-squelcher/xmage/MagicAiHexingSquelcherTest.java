package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.keyword.WardAbility;
import mage.cards.Card;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackAbility;
import mage.game.stack.StackObject;
import mage.players.Player;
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
public class MagicAiHexingSquelcherTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String SQUELCHER = "Hexing Squelcher";
    private static final String COUNTERSPELL = "Counterspell";
    private static final String TARGET_ALIAS = "@windowTarget";

    private final JsonObject input;
    private final boolean mirrored;
    private final String name;
    private final String spellName;
    private final String targetName;
    private final JsonArray decisions;
    private final JsonObject trace = new JsonObject();
    private final JsonArray payments = new JsonArray();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID permanentTarget;
    private UUID spellId;
    private boolean counterOnStack;
    private JsonObject payment;

    public MagicAiHexingSquelcherTest(String name, JsonObject input, boolean mirrored) {
        this.input = input;
        this.mirrored = mirrored;
        this.name = name;
        this.spellName = input.has("spell") ? input.get("spell").getAsString() : "Lightning Bolt";
        this.targetName = input.has("target") ? input.get("target").getAsString() : null;
        this.decisions = list("pay");
    }

    private JsonArray list(String key) {
        return input.has(key) ? input.getAsJsonArray(key) : new JsonArray();
    }

    private boolean flag(String key) {
        return input.has(key) && input.get(key).getAsBoolean();
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(
                System.getProperty("magicai.hexing-squelcher.input"))), StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(input).getAsJsonArray().forEach(entry -> {
            JsonObject row = entry.getAsJsonObject();
            for (boolean mirrored : new boolean[]{false, true}) {
                rows.add(new Object[]{row.get("name").getAsString(), row, mirrored});
            }
        });
        return rows;
    }

    private JsonObject publicState(Game game) {
        List<Integer> life = new ArrayList<>();
        List<List<String>> battlefield = new ArrayList<>();
        List<List<String>> graveyard = new ArrayList<>();
        for (TestPlayer seat : Arrays.asList(caster, opponent)) {
            Player player = game.getPlayer(seat.getId());
            life.add(player.getLife());
            battlefield.add(game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getOwnerId().equals(player.getId()))
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            graveyard.add(player.getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
        }
        JsonObject state = new JsonObject();
        state.add("life", JSON.toJsonTree(life));
        state.add("battlefield", JSON.toJsonTree(battlefield));
        state.add("graveyard", JSON.toJsonTree(graveyard));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private void capture(Game game) {
        if (caster == null || game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) {
            return;
        }
        if (!trace.has("initial_wards")) {
            long wards = 0;
            if (targetName != null) {
                UUID controller = flag("friendly") ? caster.getId() : opponent.getId();
                Permanent target = game.getBattlefield().getAllActivePermanents().stream()
                        .filter(p -> p.getName().equals(targetName) && p.getControllerId().equals(controller))
                        .findFirst().orElseThrow(AssertionError::new);
                permanentTarget = target.getId();
                wards = target.getAbilities(game).stream().filter(WardAbility.class::isInstance).count();
            }
            trace.addProperty("initial_wards", wards);
        }
        if (payment != null) {
            payment.addProperty("payer_life_after", game.getPlayer(caster.getId()).getLife());
            payment.addProperty("spell_on_stack", game.getStack().getSpell(spellId) != null);
            payment.addProperty("stack_size", game.getStack().size());
            payments.add(payment);
            payment = null;
        }
        Spell counter = game.getStack().stream()
                .filter(item -> item instanceof Spell && item.getName().equals(COUNTERSPELL))
                .map(Spell.class::cast).findFirst().orElse(null);
        if (counter != null) {
            assertEquals(spellId, counter.getSpellAbility().getFirstTarget());
            assertEquals(opponent.getId(), counter.getControllerId());
            assertEquals(2, game.getStack().size());
            counterOnStack = true;
        } else if (counterOnStack && !trace.has("after_counter")) {
            assertEquals(flag("resolves"), game.getStack().getSpell(spellId) != null);
            trace.add("after_counter", publicState(game));
        }
        if (trace.has("cast")) {
            return;
        }
        Spell original = game.getStack().stream()
                .filter(item -> item instanceof Spell && item.getName().equals(spellName))
                .map(Spell.class::cast).findFirst().orElse(null);
        if (original == null) {
            return;
        }
        assertEquals(caster.getId(), original.getControllerId());
        spellId = original.getId();
        UUID chosen = original.getSpellAbility().getFirstTarget();
        if (permanentTarget != null) {
            assertEquals(permanentTarget, chosen);
        }
        int wards = 0;
        for (StackObject item : game.getStack()) {
            if (!(item instanceof StackAbility)) continue;
            Ability trigger = ((StackAbility) item).getStackAbility();
            assertTrue(trigger instanceof WardAbility);
            assertEquals(opponent.getId(), item.getControllerId());
            assertEquals(permanentTarget, item.getSourceId());
            assertEquals(spellId, trigger.getEffects().get(0).getTargetPointer().getFirst(game, trigger));
            wards++;
        }
        assertEquals(decisions.size(), wards);
        JsonObject cast = new JsonObject();
        cast.addProperty("name", original.getName());
        cast.addProperty("mana_value", original.getManaValue());
        cast.addProperty("mana_paid", original.getStackAbility().getManaCostsToPay().getPayment().count());
        cast.addProperty("lands_tapped", game.getBattlefield().getAllActivePermanents().stream()
                .filter(p -> p.getControllerId().equals(caster.getId()) && p.isTapped()).count());
        if (permanentTarget != null) {
            cast.addProperty("target", game.getPermanent(permanentTarget).getName());
        } else if (spellName.equals(SQUELCHER)) {
            assertNull(chosen);
            cast.add("target", JsonNull.INSTANCE);
        } else {
            assertEquals(opponent.getId(), chosen);
            cast.addProperty("target", "opponent");
        }
        cast.addProperty("stack_size", game.getStack().size());
        cast.addProperty("ward_triggers", wards);
        trace.add("cast", cast);
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override public boolean priority(Game game) {
            // XMage stacks the waiting Ward triggers before the next priority callback.
            capture(game);
            return super.priority(game);
        }

        @Override public boolean chooseUse(Outcome outcome, String message, String second,
                                          String yes, String no, Ability source, Game game) {
            if (!(source instanceof WardAbility)) {
                return super.chooseUse(outcome, message, second, yes, no, source, game);
            }
            assertEquals("pay 2 life?", message);
            assertEquals(caster.getId(), getId());
            assertEquals(opponent.getId(), source.getControllerId());
            assertEquals(permanentTarget, source.getSourceId());
            assertEquals(spellId, source.getEffects().get(0).getTargetPointer().getFirst(game, source));
            assertNull(payment);
            assertTrue(payments.size() < decisions.size());
            payment = new JsonObject();
            payment.addProperty("amount", 2);
            payment.addProperty("payer_life_before", game.getPlayer(caster.getId()).getLife());
            return decisions.get(payments.size()).getAsBoolean();
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private void addPermanents(String key, TestPlayer owner) {
        TestPlayer targetOwner = flag("friendly") ? caster : opponent;
        list(key).forEach(entry -> {
            String card = entry.getAsString();
            addCard(Zone.BATTLEFIELD, owner, owner == targetOwner && card.equals(targetName)
                    ? card + TARGET_ALIAS : card);
        });
    }

    @Test public void hexingSquelcher() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = caster;
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, caster, "Swamp");
        addCard(Zone.LIBRARY, opponent, "Plains");
        addCard(Zone.HAND, caster, spellName);
        addCard(Zone.HAND, opponent, flag("counter") ? COUNTERSPELL : "Ponder");
        addCard(Zone.BATTLEFIELD, caster, "Mountain");
        addCard(Zone.BATTLEFIELD, caster, "Island");
        addCard(Zone.BATTLEFIELD, opponent, "Island", 2);
        addPermanents("caster_board", caster);
        addPermanents("opponent_board", opponent);

        if (targetName != null) {
            castSpell(1, MAIN, caster, spellName, TARGET_ALIAS);
        } else if (spellName.equals(SQUELCHER)) {
            castSpell(1, MAIN, caster, spellName);
        } else {
            castSpell(1, MAIN, caster, spellName, opponent);
        }
        if (flag("counter")) {
            castSpell(1, MAIN, opponent, COUNTERSPELL, spellName, spellName);
        }
        if (decisions.size() > 1) {
            setChoice(opponent, targetName);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(trace.has("cast"));
        assertEquals(flag("counter"), trace.has("after_counter"));
        assertEquals(decisions.size(), payments.size());
        assertTrue(currentGame.getStack().isEmpty());
        trace.add("payments", payments);
        trace.add("final", publicState(currentGame));
        Files.write(Paths.get(System.getProperty("magicai.hexing-squelcher.output"),
                name + (mirrored ? "-Two.json" : "-One.json")), trace.toString().getBytes(StandardCharsets.UTF_8));
    }
}
