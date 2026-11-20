package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.Mana;
import mage.abilities.Ability;
import mage.abilities.SpellAbility;
import mage.abilities.costs.AlternativeCost;
import mage.abilities.costs.AlternativeCostSourceAbility;
import mage.abilities.costs.Cost;
import mage.abilities.costs.mana.ManaCost;
import mage.abilities.mana.ActivatedManaAbilityImpl;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.events.GameEvent;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackObject;
import mage.players.Player;
import mage.target.Target;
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
import java.util.Collection;
import java.util.Collections;
import java.util.List;
import java.util.Set;
import java.util.UUID;
import java.util.stream.Collectors;

import static java.util.Arrays.asList;
import static java.util.Collections.singleton;
import static java.util.Collections.singletonList;
import static org.junit.Assert.*;

/** Authored choices through XMage's card-test players and native spell resolution. */
@RunWith(Parameterized.class)
public class MagicAiDazeWindowsTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().create();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String BOLT = "Lightning Bolt";
    private static final String DAZE = "Daze";
    private static final String VEIL = "Veil of Summer";
    private static final String COUNTER = "Counterspell";
    private static final String CONSIGN = "Consign to Memory";
    private static final String ORB = "Torpor Orb";
    private static final String BLUE = "{T}: Add {U}";

    private final String name;
    private final String dual;
    private final String response;
    private final Boolean pay;
    private final boolean printed;
    private final boolean consign;
    private final JsonObject trace = new JsonObject();
    private UUID landId;
    private int landZoneChange;
    private boolean preparedMain;
    private boolean fundedResponse;

    public MagicAiDazeWindowsTest(String name, JsonObject spec) {
        this.name = name;
        this.dual = spec.get("land").getAsString();
        this.response = spec.get("response").isJsonNull() ? "" : spec.get("response").getAsString();
        this.pay = spec.get("pay").isJsonNull() ? null : spec.get("pay").getAsBoolean();
        this.printed = name.equals("printed-mana");
        this.consign = response.equals("consign");
    }

    @Parameterized.Parameters(name = "{0}")
    public static Collection<Object[]> windows() throws Exception {
        JsonElement specs = JsonParser.parseString(new String(
                Files.readAllBytes(Paths.get(System.getProperty("magicai.card07.input"))), StandardCharsets.UTF_8));
        List<Object[]> result = new ArrayList<>();
        for (JsonElement row : specs.getAsJsonArray()) {
            JsonObject spec = row.getAsJsonObject();
            result.add(new Object[]{spec.get("name").getAsString(), spec});
        }
        return result;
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
            if (!preparedMain && game.getTurnNum() == 1 && game.getStep().getType() == MAIN) {
                // The common fixture starts with an already-established, untapped dual.
                // XMage's battlefield setup still applies the Falls entry tap.
                land(game, playerB.getId(), dual).setTapped(false);
                preparedMain = true;
            }
            capture(game);
            if (!consign && !trace.has("before_cast") && getId().equals(playerB.getId())
                    && stack(game).equals(singletonList(BOLT))) {
                Permanent source = land(game, getId(), dual);
                if (!printed) tapBlue(source, game);
                captureReturnCandidates(game, game.getPlayer(getId()), source);
            }
            if (!fundedResponse && response.startsWith("counter-")
                    && getId().equals(playerA.getId()) && stack(game).equals(asList(BOLT, DAZE))) {
                fundedResponse = true;
                List<Permanent> producers = game.getBattlefield().getAllActivePermanents(getId()).stream()
                        .filter(p -> p.getName().equals("Volcanic Island")).collect(Collectors.toList());
                assertEquals(2, producers.size());
                for (Permanent producer : producers) tapBlue(producer, game);
            }
            boolean result = super.priority(game);
            capture(game);
            return result;
        }

        @Override public boolean chooseUse(Outcome outcome, String message, String second,
                                           String trueText, String falseText, Ability source, Game game) {
            if (consign && source != null && CONSIGN.equals(game.getObject(source).getName())
                    && message.startsWith("Pay ") && message.contains("Replicate")) {
                return false;
            }
            if (source != null && DAZE.equals(game.getObject(source).getName()) && message.equals("Pay {1}?")) {
                if (consign) {
                    trace.addProperty("tax_offered", true);
                    return false;
                }
                return chooseTax(game, source, getId());
            }
            return super.chooseUse(outcome, message, second, trueText, falseText, source, game);
        }

        @Override public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            if (consign && CONSIGN.equals(game.getObject(source).getName())) {
                assertEquals(playerA.getId(), getId());
                trace.add("consign_targets", JSON.toJsonTree(target.possibleTargets(getId(), source, game).stream()
                        .map(id -> game.getStack().getStackObject(id).getName()).sorted().collect(Collectors.toList())));
                trace.addProperty("daze_legal", target.canTarget(getId(), stackSpell(game, DAZE).getId(), source, game));
            }
            return super.chooseTarget(outcome, target, source, game);
        }

        @Override public boolean playMana(Ability ability, ManaCost unpaid, String prompt, Game game) {
            if (printed && !trace.has("locked_cost") && DAZE.equals(game.getObject(ability).getName())) {
                assertEquals(playerB.getId(), getId());
                trace.addProperty("locked_cost", unpaid.getText());
            }
            return super.playMana(ability, unpaid, prompt, game);
        }

        private void tapBlue(Permanent source, Game game) {
            assertFalse(source.isTapped());
            ActivatedManaAbilityImpl mana = source.getAbilities()
                    .getAvailableActivatedManaAbilities(Zone.BATTLEFIELD, getId(), game)
                    .stream().filter(a -> a.getRule().startsWith(BLUE)).findFirst().orElseThrow(AssertionError::new);
            assertTrue(activateAbility(mana.copy(), game));
            assertTrue(source.isTapped());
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
        if (consign) {
            addCard(Zone.BATTLEFIELD, playerA, "Island", 3);
            addCard(Zone.HAND, playerA, ORB);
            addCard(Zone.HAND, playerA, CONSIGN);
            trace.addProperty("tax_offered", false);
        } else {
            addCard(Zone.BATTLEFIELD, playerA, "Mountain");
            addCard(Zone.BATTLEFIELD, playerA, "Island");
            addCard(Zone.HAND, playerA, BOLT);
            addCard(Zone.BATTLEFIELD, playerB, "Mountain");
        }
        addCard(Zone.BATTLEFIELD, playerB, dual);
        addCard(Zone.HAND, playerB, DAZE);
        if (response.equals("veil")) {
            addCard(Zone.BATTLEFIELD, playerA, "Forest");
            addCard(Zone.HAND, playerA, VEIL);
            addCard(Zone.LIBRARY, playerA, "Ponder");
        } else if (response.startsWith("counter-")) {
            addCard(Zone.BATTLEFIELD, playerA, "Volcanic Island", 2);
            addCard(Zone.HAND, playerA, COUNTER);
        }

        String dazeTarget = consign ? ORB : BOLT;
        if (consign) castSpell(1, MAIN, playerA, ORB);
        else castSpell(1, MAIN, playerA, BOLT, playerB);
        castSpell(1, MAIN, playerB, DAZE, dazeTarget, dazeTarget);
        if (printed) {
            setChoice(playerB, "Cast with no alternative cost:");
        } else {
            setChoice(playerB, "Cast with alternative cost:");
            setChoice(playerB, dual);
        }
        if (consign) {
            castSpell(1, MAIN, playerA, CONSIGN, TestPlayer.NO_TARGET, DAZE);
            addTarget(playerA, ORB);
        } else if (response.equals("veil")) {
            castSpell(1, MAIN, playerA, VEIL, TestPlayer.NO_TARGET, DAZE);
        } else if (response.startsWith("counter-")) {
            castSpell(1, MAIN, playerA, COUNTER, response.equals("counter-target") ? BOLT : DAZE, DAZE);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertTrue(trace.has("final"));
        if (consign) {
            assertTrue(trace.has("consign_targets"));
            assertTrue(trace.has("after_consign_cast"));
        } else {
            assertWindowCaptured();
        }
        Files.write(Paths.get(System.getProperty("magicai.card07.output"), name + ".json"),
                JSON.toJson(trace).getBytes(StandardCharsets.UTF_8));
    }

    private void assertWindowCaptured() {
        assertTrue(trace.has("before_cast"));
        assertTrue(trace.has("after_cast"));
        assertEquals(!response.isEmpty(), trace.has("response"));
        assertEquals(!response.isEmpty(), trace.has("after_response"));
        assertEquals(pay != null, trace.has("tax"));
        assertTrue(trace.has("after_daze"));
        assertEquals(Boolean.TRUE.equals(pay), land(currentGame, playerA.getId(), "Island").isTapped());
        if (printed) assertTrue(trace.has("locked_cost"));
    }

    private boolean chooseTax(Game game, Ability source, UUID actor) {
        assertNotNull("Daze must have a live target to ask for payment", pay);
        assertFalse(trace.has("tax"));
        assertEquals(playerA.getId(), actor);
        assertEquals(playerB.getId(), source.getControllerId());
        Spell target = game.getStack().getSpell(source.getFirstTarget());
        assertEquals(actor, target.getControllerId());
        assertEquals(BOLT, target.getName());
        assertFalse(land(game, actor, "Island").isTapped());
        assertEquals(0, game.getPlayer(actor).getManaPool().getMana().count());
        GameEvent event = GameEvent.getEvent(GameEvent.EventType.COUNTER, target.getId(), source, actor);
        boolean protectedTarget = game.getContinuousEffects().preventedByRuleModification(event, source, game, true);
        assertEquals(response.equals("veil"), protectedTarget);

        JsonObject tax = new JsonObject();
        tax.addProperty("actor", "payer");
        tax.addProperty("target", target.getName());
        tax.addProperty("generic", 1); // Recorded only for the engine's exact "Pay {1}?" prompt.
        tax.addProperty("protected", protectedTarget);
        tax.addProperty("paid", pay);
        trace.add("tax", tax);
        return pay;
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getStep().getType() != MAIN) return;
        List<String> spells = stack(game);
        Player payer = game.getPlayer(playerA.getId()), caster = game.getPlayer(playerB.getId());
        if (consign) {
            captureConsign(game, spells);
            return;
        }
        if (!trace.has("after_cast") && spells.equals(asList(BOLT, DAZE))) {
            if (printed) {
                SpellAbility daze = stackSpell(game, DAZE).getSpellAbility();
                Mana mana = daze.getManaCostsToPay().getPayment();
                trace.add("spent", JSON.toJsonTree(new int[]{mana.getWhite(), mana.getBlue(), mana.getBlack(),
                        mana.getRed(), mana.getGreen(), mana.getColorless()}));
                trace.addProperty("daze_target", game.getStack().getSpell(daze.getFirstTarget()).getName());
            } else {
                Card returned = caster.getHand().getCards(game).stream()
                        .filter(c -> c.getName().equals(dual)).findFirst().orElseThrow(AssertionError::new);
                assertEquals(caster.getId(), returned.getOwnerId());
                assertEquals(landId, returned.getId());
                assertTrue(returned.getZoneChangeCounter(game) > landZoneChange);
                trace.addProperty("new_hand_identity", true);
            }
            trace.add("after_cast", checkpoint(game));
        }
        if (!response.isEmpty() && !trace.has("response")
                && spells.equals(asList(BOLT, DAZE, response.equals("veil") ? VEIL : COUNTER))) {
            trace.add("response", checkpoint(game));
        }
        if (trace.has("response") && !trace.has("after_response")) {
            List<String> remaining;
            switch (response) {
                case "veil": remaining = asList(BOLT, DAZE); break;
                case "counter-target": remaining = singletonList(DAZE); break;
                case "counter-daze": remaining = singletonList(BOLT); break;
                default: throw new AssertionError(response);
            }
            if (spells.equals(remaining)) trace.add("after_response", checkpoint(game));
        }
        if (!trace.has("after_daze") && trace.has("after_cast")
                && names(caster, game, Zone.GRAVEYARD).contains(DAZE)) {
            trace.add("after_daze", checkpoint(game));
        }
        if (!trace.has("final") && trace.has("after_daze") && spells.isEmpty()
                && names(payer, game, Zone.GRAVEYARD).contains(BOLT)) {
            trace.add("final", checkpoint(game));
        }
    }

    private void captureConsign(Game game, List<String> spells) {
        if (!trace.has("before_consign") && spells.equals(asList(ORB, DAZE))) {
            trace.add("before_consign", checkpoint(game));
            JsonObject colors = new JsonObject();
            game.getStack().forEach(spell -> colors.addProperty(spell.getName(), spell.getColor(game).toString()));
            trace.add("stack_colors", colors);
            UUID target = stackSpell(game, DAZE).getSpellAbility().getFirstTarget();
            trace.addProperty("daze_target", game.getStack().getSpell(target).getName());
        }
        if (!trace.has("after_consign_cast") && spells.equals(asList(ORB, DAZE, CONSIGN))) {
            UUID target = stackSpell(game, CONSIGN).getSpellAbility().getFirstTarget();
            trace.addProperty("consign_target", game.getStack().getSpell(target).getName());
            trace.add("after_consign_cast", checkpoint(game));
        }
        if (trace.has("after_consign_cast") && !trace.has("after_consign") && !spells.contains(CONSIGN)) {
            trace.add("after_consign", checkpoint(game));
        }
        if (trace.has("after_consign") && !trace.has("final") && spells.isEmpty()) {
            trace.add("final", checkpoint(game));
        }
    }

    private void captureReturnCandidates(Game game, Player caster, Permanent land) {
        Card daze = caster.getHand().getCards(game).stream().filter(c -> c.getName().equals(DAZE))
                .findFirst().orElseThrow(AssertionError::new);
        SpellAbility spell = daze.getSpellAbility().copy();
        spell.setControllerId(caster.getId());
        AlternativeCostSourceAbility alternative = daze.getAbilities(game).stream()
                .filter(AlternativeCostSourceAbility.class::isInstance).map(AlternativeCostSourceAbility.class::cast)
                .findFirst().orElseThrow(AssertionError::new);
        Cost cost = ((AlternativeCost) alternative.getCosts().get(0)).getCost();
        Target target = cost.getTargets().get(0);
        JsonObject before = checkpoint(game);
        assertTrue(cost.canPay(spell, spell, caster.getId(), game));
        Set<UUID> candidates = target.possibleTargets(caster.getId(), spell, game);
        assertEquals(singleton(land.getId()), candidates);
        assertFalse(target.canTarget(caster.getId(), land(game, caster.getId(), "Mountain").getId(), spell, game));
        assertFalse(target.canTarget(caster.getId(), land(game, playerA.getId(), "Island").getId(), spell, game));
        assertEquals(before, checkpoint(game));
        landId = land.getId();
        landZoneChange = land.getZoneChangeCounter(game);
        trace.add("eligible_return", JSON.toJsonTree(singletonList(land.getName())));
        trace.add("before_cast", before);
    }

    private static Permanent land(Game game, UUID controller, String name) {
        return game.getBattlefield().getAllActivePermanents(controller).stream().filter(p -> p.getName().equals(name))
                .findFirst().orElseThrow(AssertionError::new);
    }

    private static List<String> stack(Game game) {
        List<String> result = game.getStack().stream().map(StackObject::getName).collect(Collectors.toList());
        Collections.reverse(result);
        return result;
    }

    private static Spell stackSpell(Game game, String name) {
        return game.getStack().stream().filter(s -> s.getName().equals(name)).map(Spell.class::cast)
                .findFirst().orElseThrow(AssertionError::new);
    }

    private JsonObject checkpoint(Game game) {
        JsonArray life = new JsonArray();
        JsonArray mana = new JsonArray();
        JsonArray hand = new JsonArray();
        JsonArray graveyard = new JsonArray();
        JsonArray battlefield = new JsonArray();
        for (UUID id : asList(playerA.getId(), playerB.getId())) {
            Player player = game.getPlayer(id);
            life.add(player.getLife());
            mana.add(player.getManaPool().getBlue());
            hand.add(JSON.toJsonTree(names(player, game, Zone.HAND)));
            graveyard.add(JSON.toJsonTree(names(player, game, Zone.GRAVEYARD)));
            battlefield.add(JSON.toJsonTree(game.getBattlefield().getAllActivePermanents(id).stream()
                    .map(p -> p.getName() + "|" + p.isTapped()).sorted().collect(Collectors.toList())));
        }
        JsonObject row = new JsonObject();
        row.add("stack", JSON.toJsonTree(stack(game)));
        row.add("life", life);
        row.add("blue_mana", mana);
        row.add("hand", hand);
        row.add("graveyard", graveyard);
        row.add("battlefield", battlefield);
        return row;
    }

    private static List<String> names(Player player, Game game, Zone zone) {
        Cards cards = zone == Zone.HAND ? player.getHand() : player.getGraveyard();
        return cards.getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList());
    }
}
