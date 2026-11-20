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
import mage.abilities.TriggeredAbility;
import mage.abilities.costs.AlternativeCost;
import mage.abilities.costs.AlternativeCostSourceAbility;
import mage.abilities.costs.Cost;
import mage.abilities.costs.mana.ManaCost;
import mage.cards.Card;
import mage.choices.Choice;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackObject;
import mage.players.Player;
import mage.target.Target;
import mage.target.TargetSpell;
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
import java.util.Set;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;
import static java.util.Arrays.asList;
import static java.util.Collections.singleton;
import static java.util.Collections.singletonList;

/** Runs the native casting and priority loop with authored decisions. */
@RunWith(Parameterized.class)
public class MagicAiNegationCostExileTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().serializeNulls().create();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String FORCE = "Force of Negation";
    private static final String BOLT = "Lightning Bolt";
    private static final String PONDER = "Ponder";
    private static final String FAMILIAR = "Stonebinder's Familiar";
    private static final String NORMAL = "Cast with no alternative cost: ";
    private static final String ALTERNATIVE = "Cast with alternative cost: ";

    private final JsonObject spec;
    private final String name;
    private final String answerName;
    private final boolean pitch;
    private final JsonObject trace = new JsonObject();
    private final JsonObject checkpoints = new JsonObject();
    private final JsonObject payments = new JsonObject();
    private final JsonObject probe = new JsonObject();
    private UUID boltId;
    private UUID boltCardId;
    private int boltStackVersion;
    private String pitchHandId;

    public MagicAiNegationCostExileTest(String name, JsonObject spec) {
        this.spec = spec;
        this.name = name;
        this.answerName = spec.get("answer").getAsString();
        this.pitch = spec.get("pitch").getAsBoolean();
    }

    @Parameterized.Parameters(name = "{0}")
    public static Collection<Object[]> windows() throws Exception {
        JsonElement specs = JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.card11.costexile.input"))), StandardCharsets.UTF_8));
        List<Object[]> rows = new ArrayList<>();
        for (JsonElement row : specs.getAsJsonArray()) {
            JsonObject spec = row.getAsJsonObject();
            rows.add(new Object[]{spec.get("name").getAsString(), spec});
        }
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
            capture(game);
            boolean result = super.priority(game);
            capture(game);
            return result;
        }

        @Override public boolean choose(Outcome outcome, Choice choice, Game game) {
            if (!"You may choose an alternative cost".equals(choice.getMessage())) {
                return super.choose(outcome, choice, game);
            }
            assertEquals(playerB.getId(), getId());
            assertEquals(FORCE, answerName);
            assertFalse(probe.has("cost_menu"));
            List<String> offered = choice.getKeyChoices().values().stream().sorted().collect(Collectors.toList());
            assertEquals(2, offered.size());
            assertTrue(offered.stream().anyMatch(option -> option.startsWith(NORMAL)));
            assertTrue(offered.stream().anyMatch(option -> option.startsWith(ALTERNATIVE)));
            probe.add("cost_menu", JSON.toJsonTree(offered));

            Spell spell = findSpell(game, FORCE);
            assertNotNull(spell);
            SpellAbility ability = spell.getSpellAbility();
            AlternativeCostSourceAbility nativeAlternative = spell.getCard().getAbilities(game).stream()
                    .filter(AlternativeCostSourceAbility.class::isInstance).map(AlternativeCostSourceAbility.class::cast)
                    .findFirst().orElseThrow(AssertionError::new);
            assertTrue(nativeAlternative.canActivateAlternativeCostsNow(ability, game));
            Cost exileCost = ((AlternativeCost) nativeAlternative.getCosts().get(0)).getCost();
            Target target = exileCost.getTargets().get(0);
            Set<UUID> candidates = target.possibleTargets(getId(), ability, game);
            assertEquals(1, candidates.size());
            Card ponder = game.getCard(candidates.iterator().next());
            assertEquals(PONDER, ponder.getName());
            pitchHandId = zoneId(ponder, game);
            probe.add("pitch_candidates", JSON.toJsonTree(singletonList(pitchHandId)));
            probe.addProperty("printed_total", adjusted(ability, false, game));
            probe.addProperty("pitch_total", adjusted(ability, true, game));

            assertTrue(super.choose(outcome, choice, game));
            String selected = choice.getKeyChoices().get(choice.getChoiceKey());
            assertTrue(selected.startsWith(pitch ? ALTERNATIVE : NORMAL));
            return true;
        }

        @Override public boolean addTargets(Ability source, Game game) {
            if (answerName.equals(source.getSourceObject(game).getName())) {
                assertEquals(playerB.getId(), getId());
                Target target = source.getTargets().get(0);
                assertTrue(target.getOriginalTarget() instanceof TargetSpell);
                Set<UUID> candidates = target.possibleTargets(getId(), source, game);
                assertEquals(singleton(boltId), candidates);
                probe.add("targets", JSON.toJsonTree(singletonList(boltId.toString())));
                if (!FORCE.equals(answerName)) probe.addProperty("printed_total", adjusted(source, false, game));
            }
            return super.addTargets(source, game);
        }

        @Override public boolean playMana(Ability ability, ManaCost unpaid, String prompt, Game game) {
            if (answerName.equals(ability.getSourceObject(game).getName()) && !probe.has("locked_mana")) {
                probe.addProperty("locked_mana", unpaid.getText());
            }
            return super.playMana(ability, unpaid, prompt, game);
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
        for (JsonElement item : spec.getAsJsonArray("objects")) {
            JsonArray row = item.getAsJsonArray();
            TestPlayer player = row.get(1).getAsString().equals("active") ? playerA : playerB;
            addCard(Zone.valueOf(row.get(2).getAsString().toUpperCase(java.util.Locale.ROOT)), player, row.get(0).getAsString());
        }
        if (pitch) {
            castSpell(1, MAIN, playerA, FAMILIAR);
            castSpell(1, MAIN, playerA, BOLT, "targetPlayer=" + playerB.getName(),
                    FAMILIAR, StackClause.WHILE_NOT_ON_STACK);
        } else {
            castSpell(1, MAIN, playerA, BOLT, playerB);
        }
        castSpell(1, MAIN, playerB, answerName, BOLT, null, BOLT);
        if (FORCE.equals(answerName)) {
            setChoice(playerB, pitch ? ALTERNATIVE : NORMAL);
            if (pitch) setChoice(playerB, PONDER);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue("main-phase checkpoints: " + checkpoints.keySet(), checkpoints.has("final"));
        assertTrue("mana payment probe: " + probe, probe.has("locked_mana"));
        trace.add("checkpoints", checkpoints);
        trace.add("payments", payments);
        trace.add("probe", probe);
        Files.write(Paths.get(System.getProperty("magicai.card11.costexile.output"),
                name + ".json"), JSON.toJson(trace).getBytes(StandardCharsets.UTF_8));
    }

    private String adjusted(Ability ability, boolean alternative, Game game) {
        Ability probe = ability.copy();
        if (alternative) probe.getManaCostsToPay().clear();
        game.getContinuousEffects().costModification(probe, game);
        return probe.getManaCostsToPay().isEmpty() ? "{0}" : probe.getManaCostsToPay().getText();
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getStep().getType() != MAIN) return;
        assertEquals(playerA.getId(), game.getActivePlayerId());
        if (!checkpoints.has("setup")) point(game, "setup");

        Spell familiarSpell = findSpell(game, FAMILIAR);
        if (familiarSpell != null) payment(game, "familiar", familiarSpell.getSpellAbility(), null);
        if (pitch && payments.has("familiar") && !checkpoints.has("familiar-resolved") && familiarSpell == null) {
            assertTrue(game.getStack().isEmpty());
            point(game, "familiar-resolved");
        }

        Spell bolt = findSpell(game, BOLT);
        Spell answer = findSpell(game, answerName);
        StackObject trigger = findFamiliarTrigger(game);
        if (bolt != null && !checkpoints.has("before-answer")) {
            assertNull(answer);
            boltId = bolt.getId();
            boltCardId = bolt.getCard().getId();
            boltStackVersion = bolt.getCard().getZoneChangeCounter(game);
            payment(game, "bolt", bolt.getSpellAbility(), null);
            point(game, "before-answer");
        }
        if (bolt != null && answer != null && !checkpoints.has("after-answer")
                && (!pitch || trigger != null)) {
            assertEquals(boltId, answer.getSpellAbility().getFirstTarget());
            payment(game, "answer", answer.getSpellAbility(), pitch ? pitchHandId : null);
            point(game, "after-answer");
        }
        if (pitch && answer != null && trigger == null && checkpoints.has("after-answer")
                && !checkpoints.has("after-pitch-trigger")) {
            point(game, "after-pitch-trigger");
        }
        if (checkpoints.has("after-answer") && bolt == null && answer == null
                && !checkpoints.has("after-counter") && (pitch || trigger != null)) {
            Card exiled = game.getExile().getCardsOwned(game, playerA.getId()).stream()
                    .filter(card -> BOLT.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
            assertEquals(boltCardId, exiled.getId());
            assertTrue(exiled.getZoneChangeCounter(game) > boltStackVersion);
            assertEquals(FORCE.equals(answerName) ? 0 : 1, exiled.getCounters(game).getCount(CounterType.VOID));
            point(game, "after-counter");
        }
        if (checkpoints.has("after-counter") && !checkpoints.has("final") && game.getStack().isEmpty()) {
            for (UUID owner : asList(playerA.getId(), playerB.getId())) {
                for (Permanent permanent : game.getBattlefield().getAllActivePermanents(owner)) {
                    if (FAMILIAR.equals(permanent.getName())) {
                        assertEquals(owner.equals(playerA.getId()) ? 1 : 0,
                                permanent.getCounters(game).getCount(CounterType.P1P1));
                    }
                }
            }
            point(game, "final");
        }
    }

    private void payment(Game game, String key, SpellAbility ability, String exile) {
        if (payments.has(key)) return;
        JsonObject payment = new JsonObject();
        payment.add("mana_spent", JSON.toJsonTree(mana(ability.getManaCostsToPay().getPayment())));
        payment.addProperty("life_paid", 20 - game.getPlayer(ability.getControllerId()).getLife());
        if (exile != null) payment.addProperty("pitch_card", exile);
        payments.add(key, payment);
    }

    private static Spell findSpell(Game game, String name) {
        return game.getStack().stream().filter(Spell.class::isInstance).map(Spell.class::cast)
                .filter(spell -> name.equals(spell.getName())).findFirst().orElse(null);
    }

    private StackObject findFamiliarTrigger(Game game) {
        return game.getStack().stream().filter(item -> !(item instanceof Spell))
                .filter(item -> FAMILIAR.equals(item.getStackAbility().getSourceObject(game).getName()))
                .peek(item -> assertEquals(playerA.getId(), item.getControllerId()))
                .findFirst().orElse(null);
    }

    private String role(UUID player) {
        if (player.equals(playerA.getId())) return "active";
        assertEquals(playerB.getId(), player);
        return "caster";
    }

    private static String zoneId(Card card, Game game) {
        return card.getId() + "@" + card.getZoneChangeCounter(game);
    }

    private static int[] mana(Mana mana) {
        return new int[]{mana.getWhite(), mana.getBlue(), mana.getBlack(), mana.getRed(),
                mana.getGreen(), mana.getColorless()};
    }

    private JsonObject zoneCard(Card card, Game game, String zone) {
        JsonObject data = new JsonObject();
        data.addProperty("id", zoneId(card, game));
        data.addProperty("physical_id", card.getId().toString());
        data.addProperty("card", card.getName());
        data.addProperty("owner", role(card.getOwnerId()));
        data.addProperty("zone", zone);
        data.addProperty("void", card.getCounters(game).getCount(CounterType.VOID));
        data.addProperty("plus_one", card.getCounters(game).getCount(CounterType.P1P1));
        if (card instanceof Permanent) {
            Permanent permanent = (Permanent) card;
            data.addProperty("controller", role(permanent.getControllerId()));
            data.addProperty("tapped", permanent.isTapped());
            if (permanent.isCreature(game)) {
                data.add("stats", JSON.toJsonTree(asList(permanent.getPower().getValue(), permanent.getToughness().getValue())));
            }
        }
        return data;
    }

    private void point(Game game, String label) {
        assertFalse(checkpoints.has(label));
        List<JsonObject> stack = new ArrayList<>();
        for (StackObject item : game.getStack()) {
            Ability ability = item.getStackAbility();
            Card card = item instanceof Spell ? ((Spell) item).getCard() : game.getPermanent(item.getSourceId());
            JsonObject data = new JsonObject();
            data.addProperty("id", item.getId().toString());
            data.addProperty("card_id", zoneId(card, game));
            data.addProperty("physical_id", item.getSourceId().toString());
            data.addProperty("card", card.getName());
            data.addProperty("owner", role(card.getOwnerId()));
            data.addProperty("controller", role(item.getControllerId()));
            data.addProperty("kind", ability instanceof TriggeredAbility ? "triggered" : "spell");
            JsonArray targets = new JsonArray();
            for (Target group : ability.getTargets()) {
                for (UUID id : group.getTargets()) {
                    JsonObject target = new JsonObject();
                    if (game.getPlayer(id) != null) target.addProperty("player", role(id));
                    else target.addProperty("stack", id.toString());
                    targets.add(target);
                }
            }
            data.add("targets", targets);
            stack.add(data);
        }
        Collections.reverse(stack);
        JsonArray zones = new JsonArray();
        JsonArray pools = new JsonArray();
        JsonArray life = new JsonArray();
        for (UUID owner : asList(playerA.getId(), playerB.getId())) {
            Player player = game.getPlayer(owner);
            player.getHand().getCards(game).forEach(card -> zones.add(zoneCard(card, game, "Hand")));
            player.getGraveyard().getCards(game).forEach(card -> zones.add(zoneCard(card, game, "Graveyard")));
            game.getExile().getCardsOwned(game, owner).forEach(card -> zones.add(zoneCard(card, game, "Exile")));
            game.getBattlefield().getAllActivePermanents(owner).forEach(card -> zones.add(zoneCard(card, game, "Battlefield")));
            pools.add(JSON.toJsonTree(mana(player.getManaPool().getMana())));
            life.add(player.getLife());
        }
        JsonObject sample = new JsonObject();
        sample.add("stack", JSON.toJsonTree(stack));
        sample.add("zones", zones);
        sample.add("mana", pools);
        sample.add("life", life);
        checkpoints.add(label, sample);
    }
}
