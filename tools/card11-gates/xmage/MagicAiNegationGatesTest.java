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
import mage.abilities.common.SimpleStaticAbility;
import mage.abilities.costs.AlternativeCost;
import mage.abilities.costs.AlternativeCostSourceAbility;
import mage.abilities.effects.ContinuousEffectImpl;
import mage.cards.Card;
import mage.choices.Choice;
import mage.constants.CardType;
import mage.constants.Duration;
import mage.constants.Layer;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubLayer;
import mage.constants.Zone;
import mage.game.Game;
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
import static org.junit.Assert.*;

/** Scripted choices through the pinned engine's test players and priority loop. */
@RunWith(Parameterized.class)
public class MagicAiNegationGatesTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().serializeNulls().create();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String NEGATION = "Force of Negation";
    private static final String DRAKE = "Gilded Drake";
    private static final String BAUBLE = "Mishra's Bauble";
    private static final String BOLT = "Lightning Bolt";
    private static final String CONSIGN = "Consign to Memory";
    private static final String CHANNELER = "Dragon's Rage Channeler";
    private static final String LENS = "Stack Lens";
    private static final String PITCH_OPTION = "Cast with alternative cost: ";

    private final JsonObject spec;
    private final String name;
    private final JsonObject trace = new JsonObject();
    private final JsonObject checkpoints = new JsonObject();
    private final JsonObject choices = new JsonObject();
    private UUID targetId;
    private UUID answerId;
    private UUID originalId;
    private String pitchedId;
    private int replicateRequests;

    public MagicAiNegationGatesTest(String name, JsonObject spec) {
        this.name = name;
        this.spec = spec;
        trace.add("checkpoints", checkpoints);
        trace.add("choices", choices);
    }

    @Parameterized.Parameters(name = "{0}")
    public static Collection<Object[]> gates() throws Exception {
        JsonElement specs = JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.card11.gates.input"))), StandardCharsets.UTF_8));
        List<Object[]> rows = new ArrayList<>();
        for (JsonElement row : specs.getAsJsonArray()) {
            JsonObject spec = row.getAsJsonObject();
            rows.add(new Object[]{spec.get("name").getAsString(), spec});
        }
        return rows;
    }

    @Test
    public void run() throws Exception {
        try {
            removeAllCardsFromLibrary(playerA);
            removeAllCardsFromLibrary(playerB);
            skipInitShuffling();
            for (JsonElement row : spec.getAsJsonArray("objects")) {
                JsonArray object = row.getAsJsonArray();
                String card = object.get(0).getAsString();
                TestPlayer owner = object.get(1).getAsString().equals("active") ? playerA : playerB;
                Zone zone = Zone.valueOf(object.get(2).getAsString().toUpperCase(java.util.Locale.ROOT));
                if (LENS.equals(card)) {
                    addCustomCardWithAbility(LENS, owner, new SimpleStaticAbility(zone, new LensEffect()),
                            null, CardType.ARTIFACT, "{0}", zone);
                } else {
                    addCard(zone, owner, card);
                }
            }
            switch (name) {
                case "copy-cessation":
                    castSpell(1, MAIN, playerA, BAUBLE);
                    castSpell(1, MAIN, playerB, CONSIGN, BAUBLE, BAUBLE);
                    castSpell(1, MAIN, playerB, NEGATION, TestPlayer.NO_TARGET, CONSIGN, StackClause.WHILE_COPY_ON_STACK);
                    setChoice(playerB, PITCH_OPTION);
                    setChoice(playerB, "Hydroblast");
                    break;
                case "excluded-targets":
                    // Reserve Mountain for Bolt while Drake is still on the stack.
                    activateManaAbility(1, MAIN, playerA, "{T}: Add {U}", 2);
                    castSpell(1, MAIN, playerA, DRAKE);
                    activateAbility(1, MAIN, playerA, "{T}, Sacrifice {this}: Look", playerB);
                    castSpell(1, MAIN, playerA, BOLT, playerB);
                    castSpell(1, MAIN, playerB, NEGATION, TestPlayer.NO_TARGET, BOLT);
                    setChoice(playerB, PITCH_OPTION);
                    setChoice(playerB, "Ponder");
                    break;
                case "live-stack-type":
                    castSpell(1, MAIN, playerA, DRAKE);
                    castSpell(1, MAIN, playerB, NEGATION, TestPlayer.NO_TARGET, DRAKE);
                    castSpell(1, MAIN, playerA, "Abrade", "mode=2" + LENS, NEGATION);
                    setModeChoice(playerA, "2");
                    break;
                default:
                    throw new IllegalArgumentException(name);
            }
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
            setStrictChooseMode(true);
            execute();
            assertTrue(checkpoints.has("before_cast"));
            if (!trace.has("blocked")) assertTrue(checkpoints.has("after_negation"));
            if (name.equals("copy-cessation")) {
                assertTrue(replicateRequests > 0);
                assertTrue(trace.has("payment"));
            }
        } finally {
            Files.write(Paths.get(System.getProperty("magicai.card11.gates.output"), name + ".json"),
                    JSON.toJson(trace).getBytes(StandardCharsets.UTF_8));
        }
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
            if (atMain(game) && !checkpoints.has("before_cast") && getId().equals(playerB.getId())) {
                Spell target;
                switch (name) {
                    case "copy-cessation":
                        target = findSpell(game, CONSIGN, true);
                        break;
                    case "excluded-targets":
                        target = findSpell(game, BOLT, false);
                        break;
                    default:
                        target = findSpell(game, DRAKE, false);
                        break;
                }
                if (target != null) {
                    targetId = target.getId();
                    checkpoint(game, "before_cast");
                    if (name.equals("copy-cessation")) originalId = findSpell(game, CONSIGN, false).getId();
                    Card force = cards(game.getPlayer(getId()), game, Zone.HAND).stream()
                            .filter(c -> NEGATION.equals(c.getName())).findFirst().orElseThrow(AssertionError::new);
                    SpellAbility printed = force.getSpellAbility().copy();
                    printed.setControllerId(getId());
                    choices.addProperty("printed_cost", printed.getManaCosts().getText());
                    Set<UUID> targets = printed.getTargets().get(0).possibleTargets(getId(), printed, game);
                    choices.add("targets", JSON.toJsonTree(targets.stream().map(UUID::toString).sorted()
                            .collect(Collectors.toList())));
                    choices.add("pitch_candidates", new JsonArray());
                    if (!targets.contains(targetId) && name.equals("live-stack-type")) {
                        trace.addProperty("blocked", "The native Negation target validator did not admit the stack spell with Stack Lens active.");
                        getActions().clear();
                        ((TestPlayer) game.getPlayer(playerA.getId())).getActions().clear();
                    }
                }
            }
            boolean played = super.priority(game);
            capture(game);
            return played;
        }

        @Override public boolean choose(Outcome outcome, Choice choice, Game game) {
            if (!"You may choose an alternative cost".equals(choice.getMessage())) {
                return super.choose(outcome, choice, game);
            }
            assertEquals(playerB.getId(), getId());
            assertFalse(choices.has("native_cost_menu"));
            choices.add("native_cost_menu", JSON.toJsonTree(choice.getKeyChoices().values()));
            Spell force = findSpell(game, NEGATION, false);
            SpellAbility source = force.getSpellAbility();
            AlternativeCostSourceAbility alternative = force.getCard().getAbilities(game).stream()
                    .filter(AlternativeCostSourceAbility.class::isInstance).map(AlternativeCostSourceAbility.class::cast)
                    .findFirst().orElseThrow(AssertionError::new);
            assertTrue(alternative.canActivateAlternativeCostsNow(source, game));
            Target pitch = ((AlternativeCost) alternative.getCosts().get(0)).getCost().getTargets().get(0);
            Set<UUID> cards = pitch.possibleTargets(getId(), source, game);
            assertEquals(1, cards.size());
            pitchedId = zoneId(game.getCard(cards.iterator().next()), game);
            choices.add("pitch_candidates", JSON.toJsonTree(Collections.singletonList(pitchedId)));
            assertTrue(super.choose(outcome, choice, game));
            assertTrue(choice.getKeyChoices().get(choice.getChoiceKey()).startsWith(PITCH_OPTION));
            return true;
        }

        @Override public boolean addTargets(Ability source, Game game) {
            if (NEGATION.equals(game.getObject(source).getName())) {
                assertEquals(playerB.getId(), getId());
                Target target = source.getTargets().get(0);
                assertTrue(target.getOriginalTarget() instanceof TargetSpell);
                Set<UUID> candidates = target.possibleTargets(getId(), source, game);
                choices.add("targets_at_announcement", JSON.toJsonTree(candidates.stream().map(UUID::toString)
                        .sorted().collect(Collectors.toList())));
                assertTrue(candidates.contains(targetId));
                target.addTarget(targetId, source, game);
                return true;
            }
            return super.addTargets(source, game);
        }

        @Override public boolean chooseUse(Outcome outcome, String message, Ability source, Game game) {
            if (source.getSourceObject(game) != null && CONSIGN.equals(source.getSourceObject(game).getName())) {
                if (message.startsWith("Pay ") && message.contains("Replicate")) return replicateRequests++ == 0;
                if (message.startsWith("Change this ")) return true;
            }
            return super.chooseUse(outcome, message, source, game);
        }

        @Override public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            if (source instanceof TriggeredAbility && source.getSourceObject(game) != null
                    && DRAKE.equals(source.getSourceObject(game).getName())
                    && target.getMinNumberOfTargets() == 0 && target.possibleTargets(getId(), source, game).isEmpty()) {
                return false;
            }
            if (source.getSourceObject(game) != null && CONSIGN.equals(source.getSourceObject(game).getName())) {
                UUID surveil = game.getStack().stream()
                        .filter(item -> !(item instanceof Spell) && CHANNELER.equals(cardName(game, item)))
                        .map(StackObject::getId).findFirst().orElseThrow(AssertionError::new);
                assertTrue(target.possibleTargets(getId(), source, game).contains(surveil));
                target.addTarget(surveil, source, game);
                return true;
            }
            return super.chooseTarget(outcome, target, source, game);
        }
    }

    private static class LensEffect extends ContinuousEffectImpl {
        LensEffect() {
            super(Duration.WhileOnBattlefield, Layer.TypeChangingEffects_4, SubLayer.NA, Outcome.Neutral);
            staticText = "Creature spells are artifact spells and lose the creature type.";
        }

        LensEffect(LensEffect other) {
            super(other);
        }

        @Override public LensEffect copy() {
            return new LensEffect(this);
        }

        @Override public boolean apply(Game game, Ability source) {
            for (StackObject object : game.getStack()) {
                if (object instanceof Spell && object.isCreature(game)) {
                    // Spell.getCardType(game) reads the backing card's derived attributes.
                    Card card = ((Spell) object).getCard();
                    card.removeCardType(game, CardType.CREATURE);
                    card.addCardType(game, CardType.ARTIFACT);
                }
            }
            return true;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Scripted(name, range);
    }

    private static boolean atMain(Game game) {
        return game.getTurnNum() == 1 && game.getStep().getType() == MAIN;
    }

    private void capture(Game game) {
        if (!atMain(game)) return;
        if (!checkpoints.has("initial")) checkpoint(game, "initial");
        if (!checkpoints.has("before_cast") || trace.has("blocked")) return;
        Spell answer = findSpell(game, NEGATION, false);
        if (answer != null && !checkpoints.has("after_cast")) {
            answerId = answer.getId();
            SpellAbility source = answer.getSpellAbility();
            assertEquals(targetId, source.getFirstTarget());
            JsonObject payment = new JsonObject();
            payment.addProperty("mode", pitchedId == null ? "mana" : "pitch");
            payment.add("mana_spent", JSON.toJsonTree(mana(source.getManaCostsToPay().getPayment())));
            payment.addProperty("life_paid", 20 - game.getPlayer(playerB.getId()).getLife());
            payment.addProperty("target", source.getFirstTarget().toString());
            payment.addProperty("pitched_card", pitchedId);
            trace.add("payment", payment);
            checkpoint(game, "after_cast");
        }
        if (name.equals("live-stack-type") && answer != null) {
            if (!checkpoints.has("after_reply") && findSpell(game, "Abrade", false) != null) {
                checkpoint(game, "after_reply");
            }
            if (checkpoints.has("after_reply") && !checkpoints.has("after_type_change")
                    && findSpell(game, "Abrade", false) == null) {
                checkpoint(game, "after_type_change");
                Ability source = answer.getSpellAbility();
                trace.addProperty("target_legal_after_type_change", source.getTargets().get(0).canTarget(targetId, source, game));
            }
        }
        if (!checkpoints.has("after_negation") && answerId != null && answer == null) {
            checkpoint(game, "after_negation");
        }
        if (name.equals("copy-cessation") && checkpoints.has("after_negation")) {
            if (!checkpoints.has("after_original") && game.getStack().getStackObject(originalId) == null) {
                checkpoint(game, "after_original");
            }
            if (!checkpoints.has("after_stack") && game.getStack().isEmpty()) checkpoint(game, "after_stack");
        }
    }

    private static Spell findSpell(Game game, String card, boolean copy) {
        return game.getStack().stream().filter(Spell.class::isInstance).map(Spell.class::cast)
                .filter(s -> card.equals(s.getName()) && s.isCopy() == copy).findFirst().orElse(null);
    }

    private static String cardName(Game game, StackObject item) {
        if (item instanceof Spell) return item.getName();
        Card source = game.getCard(item.getSourceId());
        return source == null ? item.getName() : source.getName();
    }

    private static int[] mana(Mana mana) {
        return new int[]{mana.getWhite(), mana.getBlue(), mana.getBlack(),
                mana.getRed(), mana.getGreen(), mana.getColorless()};
    }

    private String role(UUID id) {
        if (id.equals(playerA.getId())) return "active";
        assertEquals(playerB.getId(), id);
        return "caster";
    }

    private static String zoneId(Card card, Game game) {
        return card.getId() + "@" + card.getZoneChangeCounter(game);
    }

    private static List<Card> cards(Player player, Game game, Zone zone) {
        switch (zone) {
            case HAND: return new ArrayList<>(player.getHand().getCards(game));
            case GRAVEYARD: return new ArrayList<>(player.getGraveyard().getCards(game));
            case EXILED: return new ArrayList<>(game.getExile().getCardsOwned(game, player.getId()));
            default: throw new IllegalArgumentException(zone.toString());
        }
    }

    private JsonObject zoneCard(Card card, String zone, Game game) {
        JsonObject row = new JsonObject();
        row.addProperty("id", zoneId(card, game));
        row.addProperty("physical_id", card.getId().toString());
        row.addProperty("card", card.getName());
        row.addProperty("owner", role(card.getOwnerId()));
        row.addProperty("zone", zone);
        row.addProperty("copy", card.isCopy());
        return row;
    }

    private void checkpoint(Game game, String name) {
        assertEquals(playerA.getId(), game.getActivePlayerId());
        List<JsonObject> stack = new ArrayList<>();
        for (StackObject item : game.getStack()) {
            JsonObject row = new JsonObject();
            row.addProperty("id", item.getId().toString());
            row.addProperty("source_id", item.getSourceId().toString());
            row.addProperty("card", cardName(game, item));
            row.addProperty("controller", role(item.getControllerId()));
            Ability ability = item.getStackAbility();
            boolean spell = item instanceof Spell;
            row.addProperty("kind", spell ? (item.isCopy() ? "copy" : "spell")
                    : ability instanceof TriggeredAbility ? "triggered" : "activated");
            if (spell) {
                Spell cast = (Spell) item;
                row.addProperty("owner", role(cast.getCard().getOwnerId()));
                row.addProperty("card_id", cast.getSourceId() + "@" + cast.getZoneChangeCounter(game));
                row.addProperty("physical_id", cast.getSourceId().toString());
                row.add("types", JSON.toJsonTree(cast.getCardType(game).stream().map(Enum::name)
                        .collect(Collectors.toList())));
            }
            JsonArray targets = new JsonArray();
            for (Target group : ability.getTargets()) {
                for (UUID target : group.getTargets()) {
                    JsonObject t = new JsonObject();
                    if (game.getStack().getStackObject(target) != null) t.addProperty("stack", target.toString());
                    else if (game.getPlayer(target) != null) t.addProperty("player", role(target));
                    else if (game.getPermanent(target) != null) t.addProperty("zone", zoneId(game.getPermanent(target), game));
                    else t.addProperty("unresolved", target.toString());
                    targets.add(t);
                }
            }
            row.add("targets", targets);
            stack.add(row);
        }
        Collections.reverse(stack);
        JsonArray zones = new JsonArray(), life = new JsonArray(), pools = new JsonArray(), libraries = new JsonArray();
        for (UUID id : asList(playerA.getId(), playerB.getId())) {
            Player player = game.getPlayer(id);
            life.add(player.getLife());
            pools.add(JSON.toJsonTree(mana(player.getManaPool().getMana())));
            libraries.add(player.getLibrary().size());
            for (Zone zone : asList(Zone.HAND, Zone.GRAVEYARD, Zone.EXILED)) {
                String label = zone == Zone.HAND ? "Hand" : zone == Zone.GRAVEYARD ? "Graveyard" : "Exile";
                for (Card card : cards(player, game, zone)) zones.add(zoneCard(card, label, game));
            }
            game.getBattlefield().getAllActivePermanents(id).forEach(card -> {
                JsonObject permanent = zoneCard(card, "Battlefield", game);
                permanent.addProperty("controller", role(card.getControllerId()));
                permanent.addProperty("tapped", card.isTapped());
                zones.add(permanent);
            });
        }
        JsonObject row = new JsonObject();
        row.add("stack", JSON.toJsonTree(stack));
        row.add("zones", zones);
        row.add("life", life);
        row.add("mana", pools);
        row.add("library_sizes", libraries);
        checkpoints.add(name, row);
    }
}
