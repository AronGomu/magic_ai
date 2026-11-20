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
import mage.abilities.keyword.ClassLevelAbility;
import mage.abilities.keyword.ProwessAbility;
import mage.cards.Card;
import mage.choices.Choice;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackObject;
import mage.players.Player;
import mage.target.Target;
import mage.watchers.common.SpellsCastWatcher;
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
import java.util.Collection;
import java.util.Collections;
import java.util.List;
import java.util.Set;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

/** Runs the unmodified cards through XMage's scripted test players and priority loop. */
@RunWith(Parameterized.class)
public class MagicAiNegationAbilitiesTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().serializeNulls().create();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String FORCE = "Force of Negation";
    private static final String CUTTER = "Cori-Steel Cutter";
    private static final String TALENT = "Stormchaser's Talent";
    private static final String BAUBLE = "Mishra's Bauble";
    private static final String BOLT = "Lightning Bolt";
    private static final String DAZE = "Daze";
    private static final String OTTER = "Otter Token";
    private static final String ALTERNATIVE = "Cast with alternative cost: ";

    private final String name;
    private final JsonObject spec;
    private final JsonObject trace = new JsonObject();
    private final JsonObject checkpoints = new JsonObject();
    private final JsonObject probes = new JsonObject();
    private final JsonObject payments = new JsonObject();
    private UUID forceTarget;
    private String pitchCard;
    private String returnedLand;

    public MagicAiNegationAbilitiesTest(String name, JsonObject spec) {
        this.name = name;
        this.spec = spec;
        trace.add("checkpoints", checkpoints);
        trace.add("force_probes", probes);
        trace.add("payments", payments);
    }

    @Parameterized.Parameters(name = "{0}")
    public static Collection<Object[]> windows() throws Exception {
        JsonArray rows = JsonParser.parseString(new String(Files.readAllBytes(Paths.get(
                System.getProperty("magicai.card11.abilities.input"))), StandardCharsets.UTF_8)).getAsJsonArray();
        List<Object[]> result = new ArrayList<>();
        for (JsonElement row : rows) {
            JsonObject spec = row.getAsJsonObject();
            result.add(new Object[]{spec.get("name").getAsString(), spec});
        }
        return result;
    }

    @Test
    public void run() throws Exception {
        try {
            removeAllCardsFromLibrary(playerA);
            removeAllCardsFromLibrary(playerB);
            skipInitShuffling();
            int id = 0;
            for (JsonElement item : spec.getAsJsonArray("objects")) {
                JsonArray row = item.getAsJsonArray();
                TestPlayer owner = row.get(1).getAsString().equals("active") ? playerA : playerB;
                Zone zone = Zone.valueOf(row.get(2).getAsString().toUpperCase(java.util.Locale.ROOT));
                addCard(zone, owner, row.get(0).getAsString() + alias(++id));
            }
            String finished;
            switch (name) {
                case "cutter-flurry":
                    castSpell(1, MAIN, playerA, BAUBLE, true);
                    tap(playerA, 4, "U");
                    tap(playerA, 5, "R");
                    castSpell(1, MAIN, playerA, CUTTER);
                    answer(CUTTER, true);
                    finished = "flurry-resolved";
                    break;
                case "talent-spell":
                    tap(playerA, 2, "U");
                    castSpell(1, MAIN, playerA, TALENT);
                    for (int land : new int[]{5, 6, 7}) tap(playerB, land, "U");
                    answer(TALENT, false);
                    finished = "force-resolved";
                    break;
                case "cutter-equip":
                    tap(playerA, 3, "U");
                    tap(playerA, 4, "R");
                    activateAbility(1, MAIN, playerA, "Equip {1}{R}", alias(2));
                    finished = "equip-resolved";
                    break;
                case "talent-levels":
                    tap(playerA, 2, "U");
                    castSpell(1, MAIN, playerA, TALENT, true);
                    tap(playerA, 8, "U");
                    tap(playerA, 9, "R");
                    tap(playerA, 10, "C");
                    tap(playerA, 11, "C");
                    activateAbility(1, MAIN, playerA, "{3}{U}: Level 2");
                    waitStackResolved(1, MAIN);
                    for (int land : new int[]{12, 13, 14, 15}) tap(playerA, land, "U");
                    tap(playerA, 16, "C");
                    tap(playerA, 17, "C");
                    activateAbility(1, MAIN, playerA, "{5}{U}: Level 3");
                    waitStackResolved(1, MAIN);
                    castSpell(1, MAIN, playerA, DAZE, BOLT, BOLT);
                    setChoice(playerA, ALTERNATIVE);
                    setChoice(playerA, "Island");
                    tap(playerB, 19, "R");
                    castSpell(1, MAIN, playerB, BOLT, playerA);
                    answer(DAZE, true);
                    finished = "bolt-resolved";
                    break;
                default:
                    throw new IllegalArgumentException(name);
            }
            setStrictChooseMode(true);
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
            execute();
            assertTrue("missing " + finished, checkpoints.has(finished));
        } finally {
            Files.write(Paths.get(System.getProperty("magicai.card11.abilities.output"), name + ".json"),
                    (JSON.toJson(trace) + "\n").getBytes(StandardCharsets.UTF_8));
        }
    }

    private static String alias(int id) {
        return "@c" + id + "x";
    }

    private void tap(TestPlayer player, int id, String color) {
        activateManaAbility(1, MAIN, player, alias(id) + " {T}: Add {" + color + "}");
    }

    private void answer(String spell, boolean pitch) {
        castSpell(1, MAIN, playerB, FORCE, TestPlayer.NO_TARGET, spell);
        if (pitch) {
            setChoice(playerB, ALTERNATIVE);
            setChoice(playerB, "Ponder");
        } else {
            setChoice(playerB, "Cast with no alternative cost:");
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Scripted(name, range);
    }

    private final class Scripted extends TestPlayer {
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
            capture(game, getId().equals(playerB.getId()));
            if (atMain(game) && name.equals("talent-levels") && getId().equals(playerB.getId())
                    && !checkpoints.has("level-three-resolved")) {
                pass(game);
                return false;
            }
            boolean played = super.priority(game);
            capture(game, false);
            return played;
        }

        @Override public boolean choose(Outcome outcome, Choice choice, Game game) {
            String message = choice.getMessage();
            if ("You may choose an alternative cost".equals(message)) {
                Spell force = findSpell(game, FORCE);
                if (force != null && force.getControllerId().equals(getId())) {
                    trace.add("force_cost_menu", JSON.toJsonTree(choice.getKeyChoices().values()));
                    List<String> candidates = pitchCandidates(force.getCard(), force.getSpellAbility(), game);
                    trace.add("force_pitch_at_payment", JSON.toJsonTree(candidates));
                    if (!name.equals("talent-spell")) {
                        assertEquals(1, candidates.size());
                        pitchCard = candidates.get(0);
                    }
                }
                Spell daze = findSpell(game, DAZE);
                if (daze != null && daze.getControllerId().equals(getId())) {
                    Permanent island = game.getPermanent(getAliasByName(alias(2)));
                    assertTrue(island.isTapped());
                    returnedLand = zoneId(island, game);
                }
            }
            return super.choose(outcome, choice, game);
        }

        @Override public boolean addTargets(Ability source, Game game) {
            if (FORCE.equals(game.getObject(source).getName())) {
                Target target = source.getTargets().get(0);
                Set<UUID> candidates = target.possibleTargets(getId(), source, game);
                trace.add("force_targets_at_announcement", JSON.toJsonTree(candidates.stream()
                        .map(UUID::toString).sorted().collect(Collectors.toList())));
                assertTrue(candidates.contains(forceTarget));
                target.addTarget(forceTarget, source, game);
                return true;
            }
            return super.addTargets(source, game);
        }

        @Override public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            if (source instanceof TriggeredAbility && TALENT.equals(sourceName(game, source))
                    && target.getZone() == Zone.GRAVEYARD) {
                Set<UUID> choices = target.possibleTargets(getId(), source, game);
                trace.add("return_targets", JSON.toJsonTree(choices.stream().map(game::getCard)
                        .map(card -> zoneId(card, game)).sorted().collect(Collectors.toList())));
                UUID daze = choices.stream().filter(id -> DAZE.equals(game.getCard(id).getName()))
                        .findFirst().orElseThrow(AssertionError::new);
                target.addTarget(daze, source, game);
                return true;
            }
            return super.chooseTarget(outcome, target, source, game);
        }

        @Override public TriggeredAbility chooseTriggeredAbility(List<TriggeredAbility> abilities, Game game) {
            assertEquals(2, abilities.size());
            assertTrue(abilities.stream().anyMatch(ability -> TALENT.equals(sourceName(game, ability))));
            return abilities.stream().filter(ability -> OTTER.equals(sourceName(game, ability)))
                    .findFirst().orElseThrow(AssertionError::new);
        }

        @Override public boolean chooseUse(Outcome outcome, String message, Ability source, Game game) {
            if (message.startsWith("Attach ") && CUTTER.equals(sourceName(game, source))) {
                assertEquals(playerA.getId(), getId());
                assertFalse(trace.has("attach"));
                JsonObject choice = new JsonObject();
                choice.addProperty("actor", "active");
                choice.addProperty("accept", true);
                trace.add("attach", choice);
                return true;
            }
            return super.chooseUse(outcome, message, source, game);
        }
    }

    private static boolean atMain(Game game) {
        return game.getTurnNum() == 1 && game.getStep().getType() == MAIN;
    }

    private void capture(Game game, boolean casterPriority) {
        if (!atMain(game)) return;
        if (!checkpoints.has("setup")) {
            JsonArray setupIds = new JsonArray();
            int id = 0;
            for (JsonElement item : spec.getAsJsonArray("objects")) {
                String owner = item.getAsJsonArray().get(1).getAsString();
                UUID seat = owner.equals("active") ? playerA.getId() : playerB.getId();
                setupIds.add(((TestPlayer) game.getPlayer(seat)).getAliasByName(alias(++id)).toString());
            }
            trace.add("setup_ids", setupIds);
            point(game, "setup");
        }
        Spell force = findSpell(game, FORCE);
        if (force != null && !checkpoints.has("force-cast")) {
            payment(game, "force", force.getSpellAbility(), pitchCard, null);
            point(game, "force-cast");
        }
        if (force == null && checkpoints.has("force-cast")) point(game, "force-resolved");
        switch (name) {
            case "cutter-flurry":
                Spell bauble = findSpell(game, BAUBLE);
                if (bauble != null) payment(game, "bauble", bauble.getSpellAbility(), null, null);
                Spell cutter = findSpell(game, CUTTER);
                if (cutter != null) {
                    payment(game, "cutter", cutter.getSpellAbility(), null, null);
                    if (casterPriority && stackAbility(game, CUTTER) != null) probe(game, "cutter-and-flurry", cutter);
                }
                if (checkpoints.has("force-resolved") && game.getStack().isEmpty()) point(game, "flurry-resolved");
                break;
            case "talent-spell":
                Spell talent = findSpell(game, TALENT);
                if (talent != null) {
                    payment(game, "talent", talent.getSpellAbility(), null, null);
                    if (casterPriority) probe(game, "talent-spell", talent);
                }
                break;
            case "cutter-equip":
                StackObject equip = stackAbility(game, CUTTER);
                if (equip != null) {
                    payment(game, "equip", equip.getStackAbility(), null, null);
                    if (casterPriority) probe(game, "equip", null);
                }
                if (checkpoints.has("equip") && game.getStack().isEmpty()) point(game, "equip-resolved");
                break;
            case "talent-levels":
                captureLevels(game, casterPriority);
                break;
            default:
                throw new IllegalArgumentException(name);
        }
    }

    private void captureLevels(Game game, boolean casterPriority) {
        Spell talent = findSpell(game, TALENT);
        if (talent != null) {
            payment(game, "talent", talent.getSpellAbility(), null, null);
            point(game, "talent-spell");
        }
        Permanent permanent = game.getBattlefield().getAllActivePermanents(playerA.getId()).stream()
                .filter(p -> TALENT.equals(p.getName())).findFirst().orElse(null);
        if (permanent == null) return;

        int level = permanent.getClassLevel();
        StackObject classAbility = stackAbility(game, TALENT);
        if (classAbility != null && casterPriority) {
            Ability ability = classAbility.getStackAbility();
            if (ability instanceof ClassLevelAbility) {
                String label = level == 1 ? "level-two" : "level-three";
                payment(game, label, ability, null, null);
                probe(game, label, null);
            } else if (level == 1) {
                probe(game, "entry-trigger", null);
            } else if (level == 2) {
                probe(game, "return-trigger", null);
            }
        }
        if (game.getStack().isEmpty()) {
            if (level == 1 && checkpoints.has("entry-trigger")) point(game, "entry-resolved");
            if (level == 2 && checkpoints.has("return-trigger")) point(game, "return-resolved");
            if (level == 3) point(game, "level-three-resolved");
            if (checkpoints.has("prowess-resolved")) point(game, "bolt-resolved");
        }
        Spell bolt = findSpell(game, BOLT);
        if (bolt != null) {
            payment(game, "bolt", bolt.getSpellAbility(), null, null);
            point(game, "bolt-cast");
        }
        Spell daze = findSpell(game, DAZE);
        if (daze != null) {
            payment(game, "daze", daze.getSpellAbility(), null, returnedLand);
            if (casterPriority && classAbility != null && stackAbility(game, OTTER) != null) {
                probe(game, "daze-and-triggers", daze);
            }
        }
        if (checkpoints.has("force-resolved") && classAbility == null) {
            if (stackAbility(game, OTTER) != null) point(game, "cast-trigger-resolved");
            if (bolt != null && checkpoints.has("cast-trigger-resolved")) pointIfOnlyBolt(game);
        }
    }

    private void pointIfOnlyBolt(Game game) {
        if (game.getStack().size() == 1) point(game, "prowess-resolved");
    }

    private void probe(Game game, String label, Spell selected) {
        if (probes.has(label)) return;
        assertEquals(playerB.getId(), game.getPriorityPlayerId());
        point(game, label);
        Card force = game.getPlayer(playerB.getId()).getHand().getCards(game).stream()
                .filter(card -> FORCE.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
        SpellAbility source = force.getSpellAbility().copy();
        source.setControllerId(playerB.getId());
        Set<UUID> targets = source.getTargets().get(0).possibleTargets(playerB.getId(), source, game);
        JsonObject result = new JsonObject();
        result.addProperty("printed_cost", source.getManaCosts().getText());
        result.add("targets", JSON.toJsonTree(targets.stream().map(UUID::toString).sorted()
                .collect(Collectors.toList())));
        result.add("pitch_candidates", JSON.toJsonTree(pitchCandidates(force, source, game)));
        probes.add(label, result);
        if (selected != null) forceTarget = selected.getId();
    }

    private List<String> pitchCandidates(Card force, SpellAbility source, Game game) {
        AlternativeCostSourceAbility alternative = force.getAbilities(game).stream()
                .filter(AlternativeCostSourceAbility.class::isInstance).map(AlternativeCostSourceAbility.class::cast)
                .findFirst().orElseThrow(AssertionError::new);
        assertTrue(alternative.canActivateAlternativeCostsNow(source, game));
        Target pitch = ((AlternativeCost) alternative.getCosts().get(0)).getCost().getTargets().get(0);
        return pitch.possibleTargets(playerB.getId(), source, game).stream().map(game::getCard)
                .map(card -> zoneId(card, game)).sorted().collect(Collectors.toList());
    }

    private void payment(Game game, String label, Ability ability, String exiled, String returned) {
        if (payments.has(label)) return;
        JsonObject data = new JsonObject();
        data.add("mana_spent", JSON.toJsonTree(mana(ability.getManaCostsToPay().getPayment())));
        data.addProperty("life_paid", 20 - game.getPlayer(ability.getControllerId()).getLife());
        if (exiled != null) data.addProperty("exile_card", exiled);
        if (returned != null) data.addProperty("returned_land", returned);
        payments.add(label, data);
    }

    private static Spell findSpell(Game game, String card) {
        return game.getStack().stream().filter(Spell.class::isInstance).map(Spell.class::cast)
                .filter(item -> card.equals(item.getName())).findFirst().orElse(null);
    }

    private static StackObject stackAbility(Game game, String name) {
        return game.getStack().stream().filter(item -> !(item instanceof Spell)
                && name.equals(sourceName(game, item.getStackAbility()))).findFirst().orElse(null);
    }

    private static String sourceName(Game game, Ability ability) {
        return ability.getSourceObject(game).getName();
    }

    private String role(UUID owner) {
        if (owner.equals(playerA.getId())) return "active";
        assertEquals(playerB.getId(), owner);
        return "caster";
    }

    private static String zoneId(Card card, Game game) {
        return card.getId() + "@" + card.getZoneChangeCounter(game);
    }

    private static int[] mana(Mana mana) {
        return new int[]{mana.getWhite(), mana.getBlue(), mana.getBlack(), mana.getRed(), mana.getGreen(), mana.getColorless()};
    }

    private JsonObject zoneCard(Card card, String zone, Game game) {
        JsonObject row = new JsonObject();
        row.addProperty("id", zoneId(card, game));
        row.addProperty("physical_id", card.getId().toString());
        row.addProperty("card", card.getName());
        row.addProperty("owner", role(card.getOwnerId()));
        row.addProperty("zone", zone);
        if (card instanceof Permanent) {
            Permanent p = (Permanent) card;
            row.addProperty("controller", role(p.getControllerId()));
            row.addProperty("tapped", p.isTapped());
            if (TALENT.equals(p.getName())) row.addProperty("level", p.getClassLevel());
            if (p.getAttachedTo() != null) row.addProperty("attached_to", zoneId(game.getPermanent(p.getAttachedTo()), game));
            if (p.isCreature(game)) row.add("stats", JSON.toJsonTree(Arrays.asList(p.getPower().getValue(), p.getToughness().getValue())));
            if (p.isToken()) {
                row.addProperty("token", true);
                row.addProperty("prowess", p.getAbilities(game).stream().anyMatch(ProwessAbility.class::isInstance));
                JsonArray colors = new JsonArray();
                if (p.getColor(game).isWhite()) colors.add("white");
                if (p.getColor(game).isBlue()) colors.add("blue");
                if (p.getColor(game).isRed()) colors.add("red");
                row.add("colors", colors);
                row.addProperty("token_subtype", p.hasSubtype(SubType.MONK, game) ? "Monk" : "Otter");
            }
        }
        return row;
    }

    private void point(Game game, String label) {
        if (checkpoints.has(label)) return;
        assertEquals(playerA.getId(), game.getActivePlayerId());
        List<JsonObject> stack = new ArrayList<>();
        for (StackObject item : game.getStack()) {
            Ability ability = item.getStackAbility();
            boolean spell = item instanceof Spell;
            Card source = spell ? ((Spell) item).getCard() : game.getPermanent(item.getSourceId());
            JsonObject row = new JsonObject();
            row.addProperty("id", item.getId().toString());
            row.addProperty("card_id", zoneId(source, game));
            row.addProperty("physical_id", item.getSourceId().toString());
            row.addProperty("card", source.getName());
            row.addProperty("controller", role(item.getControllerId()));
            row.addProperty("kind", spell ? "spell" : ability instanceof TriggeredAbility ? "triggered" : "activated");
            row.addProperty("description", ability.getRule());
            if (spell) {
                row.addProperty("owner", role(source.getOwnerId()));
                row.add("types", JSON.toJsonTree(item.getCardType(game).stream().map(Enum::name)
                        .collect(Collectors.toList())));
            }
            JsonArray targets = new JsonArray();
            for (Target group : ability.getTargets()) {
                for (UUID id : group.getTargets()) {
                    JsonObject target = new JsonObject();
                    if (game.getStack().getStackObject(id) != null) target.addProperty("stack", id.toString());
                    else if (game.getPlayer(id) != null) target.addProperty("player", role(id));
                    else target.addProperty("zone", zoneId(game.getCard(id), game));
                    targets.add(target);
                }
            }
            row.add("targets", targets);
            stack.add(row);
        }
        Collections.reverse(stack);
        JsonArray zones = new JsonArray();
        JsonArray life = new JsonArray();
        JsonArray pools = new JsonArray();
        JsonArray casts = new JsonArray();
        SpellsCastWatcher watcher = game.getState().getWatcher(SpellsCastWatcher.class);
        for (UUID id : Arrays.asList(playerA.getId(), playerB.getId())) {
            Player player = game.getPlayer(id);
            life.add(player.getLife());
            pools.add(JSON.toJsonTree(mana(player.getManaPool().getMana())));
            casts.add(watcher.getSpellsCastThisTurn(id).size());
            player.getHand().getCards(game).forEach(card -> zones.add(zoneCard(card, "Hand", game)));
            player.getGraveyard().getCards(game).forEach(card -> zones.add(zoneCard(card, "Graveyard", game)));
            game.getExile().getCardsOwned(game, id).forEach(card -> zones.add(zoneCard(card, "Exile", game)));
            game.getBattlefield().getAllActivePermanents(id).forEach(card -> zones.add(zoneCard(card, "Battlefield", game)));
        }
        JsonObject row = new JsonObject();
        row.add("stack", JSON.toJsonTree(stack));
        row.add("zones", zones);
        row.add("mana", pools);
        row.add("life", life);
        row.add("spells_cast", casts);
        checkpoints.add(label, row);
    }
}
