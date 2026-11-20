package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.Mana;
import mage.ObjectColor;
import mage.abilities.Ability;
import mage.abilities.SpellAbility;
import mage.abilities.costs.AlternativeCost;
import mage.abilities.costs.AlternativeCostSourceAbility;
import mage.abilities.costs.Cost;
import mage.abilities.costs.mana.ManaCost;
import mage.cards.Card;
import mage.choices.Choice;
import mage.choices.ChoiceColor;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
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
import java.util.Locale;
import java.util.Set;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;
import static java.util.Arrays.asList;
import static java.util.Collections.singleton;
import static java.util.Collections.singletonList;

/** Native priority, Painter's choice and Force of Negation's payment callbacks. */
@RunWith(Parameterized.class)
public class MagicAiNegationPitchColorTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().create();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String FORCE = "Force of Negation";
    private static final String BOLT = "Lightning Bolt";
    private static final String PAINTER = "Painter's Servant";
    private static final String DISENCHANT = "Disenchant";
    private static final String ALTERNATIVE = "Cast with alternative cost: ";

    private final JsonObject spec;
    private final String name;
    private final String pitch;
    private final boolean painter;
    private final boolean removePainter;
    private final JsonObject trace = new JsonObject();
    private final JsonObject points = new JsonObject();
    private final JsonObject probes = new JsonObject();
    private final JsonObject payments = new JsonObject();
    private UUID boltId;
    private String pitchHandId;

    public MagicAiNegationPitchColorTest(String name, JsonObject spec) {
        this.spec = spec;
        this.name = name;
        this.pitch = spec.get("pitch").isJsonNull() ? null : spec.get("pitch").getAsString();
        this.painter = spec.getAsJsonArray("objects").asList().stream()
                .anyMatch(item -> PAINTER.equals(item.getAsJsonArray().get(0).getAsString()));
        this.removePainter = spec.has("remove_painter") && spec.get("remove_painter").getAsBoolean();
    }

    @Parameterized.Parameters(name = "{0}")
    public static Collection<Object[]> windows() throws Exception {
        JsonElement specs = JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.card11.pitchcolor.input"))), StandardCharsets.UTF_8));
        List<Object[]> rows = new ArrayList<>();
        for (JsonElement item : specs.getAsJsonArray()) {
            JsonObject spec = item.getAsJsonObject();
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
            if (choice instanceof ChoiceColor && getId().equals(playerA.getId()) && painter) {
                assertTrue(super.choose(outcome, choice, game));
                assertEquals(ObjectColor.BLUE, ((ChoiceColor) choice).getColor());
                trace.addProperty("painter_choice", "Blue");
                return true;
            }
            if (!"You may choose an alternative cost".equals(choice.getMessage())) {
                return super.choose(outcome, choice, game);
            }
            assertEquals(playerB.getId(), getId());
            assertNotNull("normal-only cast opened a pitch menu", pitch);
            assertFalse(probes.has("before-answer"));
            Spell spell = findSpell(game, FORCE);
            assertNotNull(spell);
            JsonObject row = probe(game, spell.getCard(), spell.getSpellAbility(), boltId, singletonList(pitch));
            String pitchId = row.getAsJsonArray("candidates").get(0).getAsString();
            pitchHandId = pitchId;
            List<String> menu = choice.getKeyChoices().values().stream().sorted().collect(Collectors.toList());
            assertEquals(2, menu.size());
            assertTrue(menu.stream().anyMatch(option -> option.startsWith(ALTERNATIVE)));
            assertTrue(menu.stream().anyMatch(option -> option.startsWith("Cast with no alternative cost: ")));
            row.add("cost_menu", JSON.toJsonTree(menu));
            probes.add("before-answer", row);
            assertTrue(super.choose(outcome, choice, game));
            assertTrue(choice.getKeyChoices().get(choice.getChoiceKey()).startsWith(ALTERNATIVE));
            return true;
        }

        @Override public boolean addTargets(Ability source, Game game) {
            if (FORCE.equals(source.getSourceObject(game).getName())) {
                assertEquals(playerB.getId(), getId());
                assertTrue(source.getTargets().get(0).getOriginalTarget() instanceof TargetSpell);
                assertEquals(singleton(boltId), source.getTargets().get(0).possibleTargets(getId(), source, game));
                if (pitch == null) {
                    Card card = game.getCard(source.getSourceId());
                    probes.add("before-answer", probe(game, card, source, boltId, Collections.emptyList()));
                }
            }
            return super.addTargets(source, game);
        }

        @Override public boolean playMana(Ability source, ManaCost unpaid, String prompt, Game game) {
            if (FORCE.equals(source.getSourceObject(game).getName()) && !trace.has("locked_answer_mana")) {
                trace.addProperty("locked_answer_mana", unpaid.getText());
            }
            return super.playMana(source, unpaid, prompt, game);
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
            addCard(Zone.valueOf(row.get(2).getAsString().toUpperCase(Locale.ROOT)), player, row.get(0).getAsString());
        }
        if (painter) {
            if (removePainter) activateManaAbility(1, MAIN, playerA, "{T}: Add {R}", 2);
            castSpell(1, MAIN, playerA, PAINTER, true);
            setChoice(playerA, "Blue");
        }
        if (removePainter) {
            activateManaAbility(1, MAIN, playerA, "{T}: Add {W}", 2);
            castSpell(1, MAIN, playerA, DISENCHANT, PAINTER, true);
        }
        castSpell(1, MAIN, playerA, BOLT, playerB);
        castSpell(1, MAIN, playerB, FORCE, BOLT, null, BOLT);
        if (pitch != null) {
            setChoice(playerB, ALTERNATIVE);
            setChoice(playerB, pitch);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue("checkpoints: " + points.keySet(), points.has("final"));
        assertEquals(painter, trace.has("painter_choice"));
        assertEquals(pitch == null, trace.has("locked_answer_mana"));
        assertTrue(probes.has("before-answer"));
        trace.add("points", points);
        trace.add("probes", probes);
        trace.add("payments", payments);
        Files.write(Paths.get(System.getProperty("magicai.card11.pitchcolor.output"),
                name + ".json"), JSON.toJson(trace).getBytes(StandardCharsets.UTF_8));
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getStep().getType() != MAIN) return;
        assertEquals(playerA.getId(), game.getActivePlayerId());
        if (!points.has("setup")) point(game, "setup");

        Spell painterSpell = findSpell(game, PAINTER);
        if (painterSpell != null) payment(game, "painter", painterSpell, null);
        if (payments.has("painter") && painterSpell == null && !points.has("painter-resolved")) {
            assertTrue(game.getStack().isEmpty());
            assertTrue(trace.has("painter_choice"));
            point(game, "painter-resolved");
        }
        Spell removal = findSpell(game, DISENCHANT);
        if (removal != null && !points.has("removal-on-stack")) {
            payment(game, "removal", removal, null);
            point(game, "removal-on-stack");
            Card force = findInHand(game, playerB.getId(), FORCE);
            probes.add("removal-on-stack", probe(game, force, force.getSpellAbility(), removal.getId(),
                    asList("Mist Intruder", "Unholy Heat")));
        }
        if (removePainter && points.has("removal-on-stack") && removal == null && !points.has("painter-left")) {
            assertTrue(game.getStack().isEmpty());
            point(game, "painter-left");
        }

        Spell bolt = findSpell(game, BOLT);
        Spell answer = findSpell(game, FORCE);
        if (bolt != null && !points.has("before-answer")) {
            assertNull(answer);
            boltId = bolt.getId();
            payment(game, "bolt", bolt, null);
            point(game, "before-answer");
        }
        if (answer != null && !points.has("after-answer")) {
            assertEquals(boltId, answer.getSpellAbility().getFirstTarget());
            payment(game, "answer", answer, pitchHandId);
            if (pitch != null) {
                Card exile = game.getExile().getCardsOwned(game, playerB.getId()).stream()
                        .filter(card -> pitch.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
                assertTrue(pitchHandId.startsWith(exile.getId().toString() + "@"));
                assertNotEquals(pitchHandId, zoneId(exile, game));
            }
            point(game, "after-answer");
        }
        if (points.has("after-answer") && game.getStack().isEmpty() && !points.has("final")) {
            point(game, "final");
        }
    }

    private JsonObject probe(Game game, Card force, Ability source, UUID spell, List<String> expected) {
        AlternativeCostSourceAbility alternative = force.getAbilities(game).stream()
                .filter(AlternativeCostSourceAbility.class::isInstance).map(AlternativeCostSourceAbility.class::cast)
                .findFirst().orElseThrow(AssertionError::new);
        assertTrue(alternative.isAvailable(source, game));
        Cost exileCost = ((AlternativeCost) alternative.getCosts().get(0)).getCost();
        Set<UUID> candidates = exileCost.getTargets().get(0).possibleTargets(playerB.getId(), source, game);
        // The pitching spell will already be on the stack during the cost dialog (CR 601.2a).
        List<Card> payable = candidates.stream().filter(id -> !id.equals(force.getId()))
                .map(game::getCard).collect(Collectors.toList());
        assertEquals(expected, payable.stream().map(Card::getName).sorted().collect(Collectors.toList()));
        assertEquals(!expected.isEmpty(), alternative.canActivateAlternativeCostsNow(source, game));
        Set<UUID> targets = source.getTargets().get(0).possibleTargets(playerB.getId(), source, game);
        assertEquals(singleton(spell), targets);
        JsonObject row = new JsonObject();
        row.add("targets", JSON.toJsonTree(singletonList(spell.toString())));
        row.add("candidates", JSON.toJsonTree(payable.stream().map(card -> zoneId(card, game)).collect(Collectors.toList())));
        row.add("native_candidate_ids", JSON.toJsonTree(candidates.stream().map(UUID::toString).sorted().collect(Collectors.toList())));
        row.addProperty("printed_total", adjusted(force.getSpellAbility(), false, game));
        row.addProperty("defined_pitch_total", adjusted(source, true, game));
        row.addProperty("pitch_payable", !expected.isEmpty());
        return row;
    }

    private static String adjusted(Ability source, boolean alternative, Game game) {
        Ability copy = source.copy();
        if (alternative) copy.getManaCostsToPay().clear();
        game.getContinuousEffects().costModification(copy, game);
        return copy.getManaCostsToPay().isEmpty() ? "{0}" : copy.getManaCostsToPay().getText();
    }

    private void payment(Game game, String label, Spell spell, String exile) {
        if (payments.has(label)) return;
        JsonObject row = new JsonObject();
        row.add("mana_spent", JSON.toJsonTree(mana(spell.getSpellAbility().getManaCostsToPay().getPayment())));
        row.addProperty("life_paid", 20 - game.getPlayer(spell.getControllerId()).getLife());
        if (exile != null) row.addProperty("pitch_card", exile);
        payments.add(label, row);
    }

    private static Spell findSpell(Game game, String name) {
        return game.getStack().stream().filter(Spell.class::isInstance).map(Spell.class::cast)
                .filter(spell -> name.equals(spell.getName())).findFirst().orElse(null);
    }

    private static Card findInHand(Game game, UUID owner, String name) {
        return game.getPlayer(owner).getHand().getCards(game).stream().filter(card -> name.equals(card.getName()))
                .findFirst().orElseThrow(AssertionError::new);
    }

    private String role(UUID player) {
        if (player.equals(playerA.getId())) return "active";
        assertEquals(playerB.getId(), player);
        return "caster";
    }

    private static String zoneId(Card card, Game game) {
        return card.getId() + "@" + card.getZoneChangeCounter(game);
    }

    private static List<String> colors(ObjectColor color) {
        List<String> list = new ArrayList<>();
        if (color.isWhite()) list.add("White");
        if (color.isBlue()) list.add("Blue");
        if (color.isBlack()) list.add("Black");
        if (color.isRed()) list.add("Red");
        if (color.isGreen()) list.add("Green");
        return list;
    }

    private static int[] mana(Mana mana) {
        return new int[]{mana.getWhite(), mana.getBlue(), mana.getBlack(), mana.getRed(),
                mana.getGreen(), mana.getColorless()};
    }

    private JsonObject zoneCard(Card card, Game game, String zone) {
        JsonObject row = new JsonObject();
        row.addProperty("id", zoneId(card, game));
        row.addProperty("physical_id", card.getId().toString());
        row.addProperty("card", card.getName());
        row.addProperty("owner", role(card.getOwnerId()));
        row.addProperty("zone", zone);
        row.add("colors", JSON.toJsonTree(colors(card.getColor(game))));
        if (card instanceof Permanent) {
            Permanent permanent = (Permanent) card;
            row.addProperty("controller", role(permanent.getControllerId()));
            row.addProperty("tapped", permanent.isTapped());
        }
        return row;
    }

    private void point(Game game, String label) {
        List<JsonObject> stack = new ArrayList<>();
        for (StackObject item : game.getStack()) {
            assertTrue(item instanceof Spell);
            Spell spell = (Spell) item;
            JsonObject row = zoneCard(spell.getCard(), game, "Stack");
            row.addProperty("card_id", zoneId(spell.getCard(), game));
            row.addProperty("id", spell.getId().toString());
            row.addProperty("controller", role(spell.getControllerId()));
            row.add("colors", JSON.toJsonTree(colors(spell.getColor(game))));
            JsonArray targets = new JsonArray();
            for (Target group : spell.getSpellAbility().getTargets()) {
                for (UUID id : group.getTargets()) {
                    JsonObject target = new JsonObject();
                    if (game.getPlayer(id) != null) target.addProperty("player", role(id));
                    else if (game.getStack().getSpell(id) != null) target.addProperty("stack", id.toString());
                    else target.addProperty("object", zoneId(game.getPermanent(id), game));
                    targets.add(target);
                }
            }
            row.add("targets", targets);
            stack.add(row);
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
        JsonObject row = new JsonObject();
        row.add("stack", JSON.toJsonTree(stack));
        row.add("zones", zones);
        row.add("mana", pools);
        row.add("life", life);
        points.add(label, row);
    }
}
