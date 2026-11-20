package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.MagicColor;
import forge.card.mana.ManaAtom;
import forge.game.Game;
import forge.game.GameActionUtil;
import forge.game.GameEntity;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.cost.CostExile;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.player.PlayerActionConfirmMode;
import forge.game.spellability.SpellAbility;
import forge.game.trigger.WrappedAbility;
import forge.game.zone.ZoneType;
import forge.util.collect.FCollectionView;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.function.Consumer;

import static org.testng.Assert.*;

/** Prepared main-phase windows using unmodified Forge card scripts and rules. */
public class MagicAiNegationAbilitiesTest extends AITest {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().serializeNulls().create();
    private static final String TALENT = "Stormchaser's Talent";
    private static final String CUTTER = "Cori-Steel Cutter";
    private static final byte[] MANA_COLORS = {
            MagicColor.WHITE, MagicColor.BLUE, MagicColor.BLACK, MagicColor.RED, MagicColor.GREEN,
            (byte) ManaAtom.COLORLESS
    };

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.card11.abilities.input")))).getAsJsonArray();
        var result = new ArrayList<Object[]>();
        for (var row : rows) result.add(new Object[]{row.getAsJsonObject()});
        return result.toArray(Object[][]::new);
    }

    @Test(dataProvider = "windows")
    public void compareWindow(JsonObject spec) throws Exception {
        String name = spec.get("name").getAsString();
        Run run = new Run(initAndCreateGame(), spec.getAsJsonArray("objects"));
        try {
            run.checkpoint("setup");
            switch (name) {
                case "cutter-flurry" -> run.cutterFlurry();
                case "talent-spell" -> run.talentSpell();
                case "cutter-equip" -> run.equip();
                case "talent-levels" -> run.levels();
                default -> throw new IllegalArgumentException(name);
            }
        } finally {
            Path out = Path.of(System.getProperty("magicai.card11.abilities.output"), name + ".json");
            Files.writeString(out, JSON.toJson(run.trace) + "\n");
        }
    }

    private final class Run {
        final Game game;
        final Player active;
        final Player caster;
        final List<Card> cards = new ArrayList<>();
        final Map<Integer, String> stackIds = new HashMap<>();
        final JsonObject trace = new JsonObject();
        final JsonObject checkpoints = new JsonObject();
        final JsonObject probes = new JsonObject();
        final JsonObject payments = new JsonObject();

        Run(Game game, JsonArray setup) {
            this.game = game;
            active = game.getPlayers().get(0);
            caster = game.getPlayers().get(1);
            game.getPhaseHandler().devModeSet(PhaseType.MAIN1, active);
            trace.add("checkpoints", checkpoints);
            trace.add("force_probes", probes);
            trace.add("payments", payments);
            active.setLife(20, null);
            caster.setLife(20, null);
            for (var item : setup) {
                var row = item.getAsJsonArray();
                Player owner = row.get(1).getAsString().equals("active") ? active : caster;
                cards.add(addCardToZone(row.get(0).getAsString(), owner, ZoneType.valueOf(row.get(2).getAsString())));
            }
            trace.add("setup_ids", JSON.toJsonTree(cards.stream().map(card -> Integer.toString(card.getId())).toList()));
            active.dangerouslySetController(new PlayerControllerAi(game, active, active.getLobbyPlayer()) {
                @Override
                public List<SpellAbility> orderSimultaneousSa(List<SpellAbility> abilities) {
                    if (abilities.size() == 2 && abilities.stream().anyMatch(sa -> TALENT.equals(sa.getHostCard().getName()))) {
                        return abilities.stream().sorted(Comparator.comparing(sa -> TALENT.equals(sa.getHostCard().getName())))
                                .toList();
                    }
                    return super.orderSimultaneousSa(abilities);
                }

                @Override
                public <T extends GameEntity> T chooseSingleEntityForEffect(
                        FCollectionView<T> options, DelayedReveal reveal, SpellAbility ability,
                        String title, boolean optional, Player related, Map<String, Object> params) {
                    if (CUTTER.equals(ability.getHostCard().getName())) {
                        assertEquals(options.size(), 1);
                        return options.get(0);
                    }
                    return super.chooseSingleEntityForEffect(options, reveal, ability, title, optional, related, params);
                }

                @Override
                public boolean confirmAction(SpellAbility ability, PlayerActionConfirmMode mode, String message,
                                             List<String> options, Card shown, Map<String, Object> params) {
                    if (CUTTER.equals(ability.getHostCard().getName()) && ability.hasParam("Optional")) {
                        assertFalse(trace.has("attach"));
                        trace.add("attach", JSON.toJsonTree(Map.of("actor", "active", "accept", true)));
                        return true;
                    }
                    return super.confirmAction(ability, mode, message, options, shown, params);
                }
            });
            update();
        }

        void cutterFlurry() {
            play("bauble", printed(2), null);
            resolve();
            tap(4, MagicColor.BLUE);
            tap(5, MagicColor.RED);
            SpellAbility cutter = play("cutter", printed(3), null);
            assertTrue(game.getStack().peekAbility().isTrigger());
            probe("cutter-and-flurry", 6);
            force(6, cutter, true);
            resolve();
            checkpoint("force-resolved");
            resolve();
            checkpoint("flurry-resolved");
            assertTrue(trace.has("attach"));
        }

        void talentSpell() {
            tap(2, MagicColor.BLUE);
            SpellAbility talent = play("talent", printed(1), null);
            probe("talent-spell", 3);
            for (int id : new int[]{5, 6, 7}) tap(id, MagicColor.BLUE);
            force(3, talent, false);
            resolve();
            checkpoint("force-resolved");
        }

        void equip() {
            SpellAbility ability = card(1).getSpellAbilities().stream()
                    .filter(sa -> sa.isActivatedAbility() && sa.getApi() == ApiType.Attach).findFirst().orElseThrow();
            ability.setActivatingPlayer(active);
            assertTrue(ability.canPlay());
            tap(3, MagicColor.BLUE);
            tap(4, MagicColor.RED);
            play("equip", ability, sa -> {
                assertTrue(sa.canTarget(card(2)));
                sa.getTargets().add(card(2));
            });
            probe("equip", 5);
            resolve();
            checkpoint("equip-resolved");
        }

        void levels() {
            tap(2, MagicColor.BLUE);
            play("talent", printed(1), null);
            checkpoint("talent-spell");
            resolve();
            probe("entry-trigger", 6);
            resolve();
            checkpoint("entry-resolved");

            tap(8, MagicColor.BLUE);
            tap(9, MagicColor.RED);
            tap(10, MagicColor.COLORLESS);
            tap(11, MagicColor.COLORLESS);
            play("level-two", level(1), null);
            probe("level-two", 6);
            resolve();
            probe("return-trigger", 6);
            SpellAbility trigger = ((WrappedAbility) game.getStack().peekAbility()).getWrappedAbility();
            trace.add("return_targets", JSON.toJsonTree(trigger.getTargetRestrictions().getAllCandidates(trigger)
                    .stream().map(Card.class::cast).map(this::zoneId).toList()));
            resolve();
            checkpoint("return-resolved");

            for (int id : new int[]{12, 13, 14, 15}) tap(id, MagicColor.BLUE);
            tap(16, MagicColor.COLORLESS);
            tap(17, MagicColor.COLORLESS);
            play("level-three", level(2), null);
            probe("level-three", 6);
            resolve();
            checkpoint("level-three-resolved");

            tap(19, MagicColor.RED);
            SpellAbility bolt = play("bolt", printed(18), sa -> {
                assertTrue(sa.canTarget(active));
                sa.getTargets().add(active);
            });
            checkpoint("bolt-cast");
            Card returned = active.getCardsIn(ZoneType.Hand).stream()
                    .filter(c -> c.getName().equals("Daze")).findFirst().orElseThrow();
            SpellAbility daze = returned.getFirstSpellAbility();
            daze.setActivatingPlayer(active);
            var alternative = GameActionUtil.getAlternativeCosts(daze, active, true).get(0);
            SpellAbility committed = play("daze", alternative, sa -> target(sa, bolt));
            probe("daze-and-triggers", 6);
            force(6, committed, true);
            for (String label : List.of("force-resolved", "cast-trigger-resolved", "prowess-resolved", "bolt-resolved")) {
                resolve();
                checkpoint(label);
            }
        }

        Card card(int id) {
            return cards.get(id - 1);
        }

        SpellAbility printed(int id) {
            Card card = card(id);
            SpellAbility ability = card.getFirstSpellAbility();
            ability.setActivatingPlayer(card.getOwner());
            return ability;
        }

        SpellAbility level(int current) {
            Card talent = active.getCardsIn(ZoneType.Battlefield).stream()
                    .filter(card -> TALENT.equals(card.getName())).findFirst().orElseThrow();
            SpellAbility ability = talent.getSpellAbilities().stream()
                    .filter(sa -> sa.getApi() == ApiType.ClassLevelUp && sa.isClassLevelNAbility(current))
                    .findFirst().orElseThrow();
            ability.setActivatingPlayer(active);
            assertTrue(ability.canPlay());
            return ability;
        }

        void tap(int id, byte color) {
            Card land = card(id);
            SpellAbility mana = land.getManaAbilities().stream()
                    .filter(sa -> sa.getManaPart().canProduce(MagicColor.toShortString(color), sa))
                    .findFirst().orElseThrow();
            assertFalse(land.isTapped());
            mana.setActivatingPlayer(land.getController());
            assertTrue(ComputerUtil.playNoStack(land.getController(), mana, game, false));
        }

        void target(SpellAbility spell, SpellAbility selected) {
            assertTrue(spell.canTargetSpellAbility(selected));
            spell.getTargets().add(selected);
        }

        void probe(String label, int id) {
            checkpoint(label);
            SpellAbility printed = printed(id);
            var result = new JsonObject();
            result.addProperty("printed_cost", printed.getPayCosts().getCostMana().getMana().toString());
            var targets = new ArrayList<String>();
            for (var item : game.getStack()) {
                SpellAbility candidate = item.getSpellAbility();
                if (printed.canTargetSpellAbility(candidate)) targets.add(stackId(candidate));
            }
            result.add("targets", JSON.toJsonTree(targets));
            var candidates = new ArrayList<String>();
            for (var alternative : GameActionUtil.getAlternativeCosts(printed, caster, true)) {
                for (var part : alternative.getPayCosts().getCostParts()) {
                    if (part instanceof CostExile exile) {
                        var offered = ComputerUtil.chooseExileFrom(caster, exile, card(id), 1, alternative, false);
                        if (offered != null) offered.forEach(c -> candidates.add(zoneId(c)));
                    }
                }
            }
            result.add("pitch_candidates", JSON.toJsonTree(candidates));
            probes.add(label, result);
        }

        void force(int id, SpellAbility selected, boolean pitch) {
            SpellAbility printed = printed(id);
            SpellAbility choice = pitch ? GameActionUtil.getAlternativeCosts(printed, caster, true).get(0) : printed;
            play("force", choice, sa -> target(sa, selected));
            checkpoint("force-cast");
        }

        SpellAbility play(String label, SpellAbility ability, Consumer<SpellAbility> targets) {
            Player player = ability.getActivatingPlayer();
            int life = player.getLife();
            assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability, targets), ability.toString());
            update();
            SpellAbility committed = null;
            for (var item : game.getStack()) {
                SpellAbility candidate = item.getSpellAbility();
                if (!candidate.isTrigger() && candidate.isSpell() == ability.isSpell()
                        && candidate.getHostCard().getId() == ability.getHostCard().getId()) {
                    committed = candidate;
                    break;
                }
            }
            assertNotNull(committed, label);
            var payment = new JsonObject();
            var mana = new JsonArray();
            for (byte color : MANA_COLORS) {
                mana.add(committed.getPayingMana().stream().filter(paid -> paid.getColor() == color).count());
            }
            payment.add("mana_spent", mana);
            payment.addProperty("life_paid", life - player.getLife());
            for (Card paid : committed.getPaidList(CostExile.HashLKIListKey)) {
                payment.addProperty("exile_card", zoneId(paid));
            }
            for (Card paid : committed.getPaidList("Returned")) {
                payment.addProperty("returned_land", zoneId(paid));
            }
            payments.add(label, payment);
            return committed;
        }

        void resolve() {
            game.getStack().resolveStack();
            update();
        }

        void update() {
            game.getAction().checkStateEffects(false, new HashSet<>());
            game.getStack().addAllTriggeredAbilitiesToStack();
        }

        String role(Player player) {
            if (player == active) return "active";
            assertSame(player, caster);
            return "caster";
        }

        String zoneId(Card card) {
            return card.getId() + "@" + card.getGameTimestamp();
        }

        String stackId(SpellAbility ability) {
            String id = stackIds.get(ability.getId());
            assertNotNull(id, ability.toString());
            return id;
        }

        JsonObject zoneCard(Card card, ZoneType zone) {
            var row = new JsonObject();
            row.addProperty("id", zoneId(card));
            row.addProperty("physical_id", Integer.toString(card.getId()));
            row.addProperty("card", card.getName());
            row.addProperty("owner", role(card.getOwner()));
            row.addProperty("zone", zone.name());
            if (zone == ZoneType.Battlefield) {
                row.addProperty("controller", role(card.getController()));
                row.addProperty("tapped", card.isTapped());
                if (TALENT.equals(card.getName())) row.addProperty("level", card.getClassLevel());
                if (card.getAttachedTo() != null) row.addProperty("attached_to", zoneId(card.getAttachedTo()));
                if (card.isCreature()) row.add("stats", JSON.toJsonTree(List.of(card.getNetPower(), card.getNetToughness())));
                if (card.isToken()) {
                    row.addProperty("token", true);
                    row.addProperty("prowess", card.hasKeyword(forge.game.keyword.Keyword.PROWESS));
                    var colors = new JsonArray();
                    for (byte color : MagicColor.WUBRG) {
                        if (card.getColor().hasAnyColor(color)) colors.add(MagicColor.toLongString(color));
                    }
                    row.add("colors", colors);
                    row.addProperty("token_subtype", card.getType().hasSubtype("Monk") ? "Monk" : "Otter");
                }
            }
            return row;
        }

        void checkpoint(String label) {
            assertFalse(checkpoints.has(label), label);
            var stack = new ArrayList<JsonObject>();
            for (var item : game.getStack()) {
                stackIds.put(item.getSpellAbility().getId(), Integer.toString(item.getId()));
            }
            for (var item : game.getStack()) {
                SpellAbility ability = item.getSpellAbility();
                Card host = ability.getHostCard();
                var row = new JsonObject();
                row.addProperty("id", stackId(ability));
                row.addProperty("ability_id", ability.getId());
                row.addProperty("card_id", zoneId(host));
                row.addProperty("physical_id", Integer.toString(host.getId()));
                row.addProperty("card", host.getName());
                row.addProperty("controller", role(ability.getActivatingPlayer()));
                row.addProperty("kind", ability.isSpell() ? "spell" : ability.isTrigger() ? "triggered" : "activated");
                row.addProperty("description", ability.getStackDescription());
                if (ability.isSpell()) {
                    row.addProperty("owner", role(host.getOwner()));
                    row.add("types", JSON.toJsonTree(host.getType().getCoreTypes().stream().map(Enum::name).toList()));
                }
                var targets = new JsonArray();
                for (SpellAbility part = ability; part != null; part = part.getSubAbility()) {
                    for (var target : part.getTargets()) {
                        var choice = new JsonObject();
                        if (target instanceof SpellAbility sa) choice.addProperty("stack", stackId(sa));
                        else if (target instanceof Card card) choice.addProperty("zone", zoneId(card));
                        else if (target instanceof Player player) choice.addProperty("player", role(player));
                        else throw new AssertionError(target);
                        targets.add(choice);
                    }
                }
                row.add("targets", targets);
                stack.add(row);
            }
            Collections.reverse(stack);
            var zones = new JsonArray();
            var mana = new JsonArray();
            for (Player player : List.of(active, caster)) {
                for (ZoneType zone : List.of(ZoneType.Hand, ZoneType.Battlefield, ZoneType.Graveyard, ZoneType.Exile)) {
                    for (Card card : player.getCardsIn(zone)) zones.add(zoneCard(card, zone));
                }
                var pool = new JsonArray();
                for (byte color : MANA_COLORS) pool.add(player.getManaPool().getAmountOfColor(color));
                mana.add(pool);
            }
            var row = new JsonObject();
            row.add("stack", JSON.toJsonTree(stack));
            row.add("zones", zones);
            row.add("mana", mana);
            row.add("life", JSON.toJsonTree(List.of(active.getLife(), caster.getLife())));
            row.add("spells_cast", JSON.toJsonTree(List.of(active.getSpellsCastThisTurn(), caster.getSpellsCastThisTurn())));
            checkpoints.add(label, row);
        }
    }
}
