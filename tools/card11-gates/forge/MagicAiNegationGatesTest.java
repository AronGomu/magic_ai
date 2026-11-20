package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.ComputerUtilCost;
import forge.ai.PlayerControllerAi;
import forge.card.CardType;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.GameActionUtil;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.cost.Cost;
import forge.game.cost.CostExile;
import forge.game.keyword.Keyword;
import forge.game.keyword.KeywordInterface;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.AbilitySub;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.function.Consumer;

import static org.testng.Assert.*;

/** Uses native casting, layer application, payment, stack resolution and SBAs. */
public class MagicAiNegationGatesTest extends AITest {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().serializeNulls().create();

    @DataProvider
    public Object[][] gates() throws Exception {
        var specs = JsonParser.parseString(Files.readString(Path.of(System.getProperty("magicai.card11.gates.input"))));
        var rows = new ArrayList<Object[]>();
        for (var row : specs.getAsJsonArray()) rows.add(new Object[]{row.getAsJsonObject()});
        return rows.toArray(Object[][]::new);
    }

    @Test(dataProvider = "gates")
    public void runGate(JsonObject spec) throws Exception {
        String name = spec.get("name").getAsString();
        Run run = new Run(initAndCreateGame());
        try {
            run.setup(spec.getAsJsonArray("objects"));
            switch (name) {
                case "copy-cessation" -> run.copyCessation();
                case "excluded-targets" -> run.excludedTargets();
                case "live-stack-type" -> run.liveStackType();
                default -> throw new IllegalArgumentException(name);
            }
        } finally {
            Path out = Path.of(System.getProperty("magicai.card11.gates.output"), name + ".json");
            Files.writeString(out, JSON.toJson(run.trace));
        }
    }

    private final class Run {
        private final Game game;
        private final Player active;
        private final Player caster;
        private final List<Card> cards = new ArrayList<>();
        private final Map<Integer, String> stackIds = new LinkedHashMap<>();
        private final JsonObject trace = new JsonObject();
        private final JsonObject checkpoints = new JsonObject();
        private final JsonObject choices = new JsonObject();
        private SpellAbility surveil;

        Run(Game game) {
            this.game = game;
            active = game.getPlayers().get(0);
            caster = game.getPlayers().get(1);
            trace.add("checkpoints", checkpoints);
            trace.add("choices", choices);
        }

        void setup(JsonArray objects) {
            active.setLife(20, null);
            caster.setLife(20, null);
            game.getPhaseHandler().devModeSet(PhaseType.MAIN1, active);
            active.dangerouslySetController(new PlayerControllerAi(game, active, active.getLobbyPlayer()) {
                @Override
                public List<AbilitySub> chooseModeForAbility(
                        SpellAbility spell, List<AbilitySub> modes, int min, int max, boolean repeat) {
                    if ("Abrade".equals(spell.getHostCard().getName())) {
                        var destroy = modes.stream().filter(mode -> mode.getApi() == ApiType.Destroy)
                                .findFirst().orElseThrow();
                        return new ArrayList<>(List.of(destroy));
                    }
                    return super.chooseModeForAbility(spell, modes, min, max, repeat);
                }
            });
            caster.dangerouslySetController(new PlayerControllerAi(game, caster, caster.getLobbyPlayer()) {
                @Override
                public int chooseNumberForKeywordCost(
                        SpellAbility spell, Cost cost, KeywordInterface keyword, String prompt, int maximum) {
                    assertEquals(keyword.getKeyword(), Keyword.REPLICATE);
                    assertTrue(maximum >= 1);
                    return 1;
                }

                @Override
                public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities) {
                    for (SpellAbility copy : abilities) {
                        if (copy.isCopied() && "Consign to Memory".equals(copy.getHostCard().getName())) {
                            assertTrue(copy.isMayChooseNewTargets());
                            assertTrue(copy.canTargetSpellAbility(surveil));
                            copy.resetTargets();
                            copy.getTargets().add(surveil);
                            copy.setMayChooseNewTargets(false);
                        }
                    }
                    super.orderAndPlaySimultaneousSa(abilities);
                }
            });
            for (var row : objects) {
                var object = row.getAsJsonArray();
                String name = object.get(0).getAsString();
                Player owner = object.get(1).getAsString().equals("active") ? active : caster;
                ZoneType zone = ZoneType.valueOf(object.get(2).getAsString());
                cards.add("Stack Lens".equals(name) ? stackLens(owner, zone) : addCardToZone(name, owner, zone));
            }
            checkpoint("initial");
        }

        Card stackLens(Player owner, ZoneType zone) {
            Card lens = new Card(game.nextCardId(), game);
            lens.setName("Stack Lens");
            lens.setType(CardType.parse("Artifact", false));
            lens.setOwner(owner);
            lens.setGameTimestamp(game.getNextTimestamp());
            lens.addStaticAbility("Mode$ Continuous | EffectZone$ Battlefield | AffectedZone$ Stack"
                    + " | Affected$ Creature | RemoveType$ Creature | AddType$ Artifact");
            owner.getZone(zone).add(lens);
            return lens;
        }

        void copyCessation() {
            SpellAbility bauble = cast(active, cards.get(0).getFirstSpellAbility(), spell -> {});
            surveil = game.getStack().peekAbility();
            assertTrue(surveil.isTrigger());
            assertEquals(surveil.getHostCard().getName(), "Dragon's Rage Channeler");
            SpellAbility original = cast(caster, cards.get(2).getFirstSpellAbility(), spell -> {
                stackTarget(spell, bauble);
            });
            assertEquals(original.getOptionalKeywordAmount(Keyword.REPLICATE), 1);
            assertTrue(game.getStack().peekAbility().isTrigger());
            resolve();
            SpellAbility copy = game.getStack().peekAbility();
            assertTrue(copy.isCopied());
            assertNotEquals(copy.getId(), original.getId());
            assertEquals(copy.getTargets().getTargetSpells().iterator().next(), surveil);
            checkpoint("before_cast");
            negation(cards.get(5), copy, true);
            checkpoint("after_cast");
            resolve();
            checkpoint("after_negation");
            if (game.getStack().peekAbility() == original) {
                resolve();
                checkpoint("after_original");
                if (game.getStack().peekAbility() == surveil) {
                    resolve();
                    checkpoint("after_stack");
                }
            }
        }

        void excludedTargets() {
            cast(active, cards.get(0).getFirstSpellAbility(), spell -> {});
            SpellAbility bauble = cards.get(3).getSpellAbilities().stream()
                    .filter(SpellAbility::isActivatedAbility).findFirst().orElseThrow();
            cast(active, bauble, spell -> {
                assertTrue(spell.canTarget(caster));
                spell.getTargets().add(caster);
            });
            SpellAbility bolt = cast(active, cards.get(5).getFirstSpellAbility(), spell -> {
                assertTrue(spell.canTarget(caster));
                spell.getTargets().add(caster);
            });
            checkpoint("before_cast");
            negation(cards.get(6), bolt, true);
            checkpoint("after_cast");
            resolve();
            checkpoint("after_negation");
        }

        void liveStackType() {
            SpellAbility drake = cast(active, cards.get(0).getFirstSpellAbility(), spell -> {});
            checkpoint("before_cast");
            SpellAbility force = negation(cards.get(7), drake, false);
            if (force == null) return;
            checkpoint("after_cast");
            cast(active, cards.get(1).getFirstSpellAbility(), spell -> {
                SpellAbility destroy = spell.getSubAbility();
                assertEquals(destroy.getApi(), ApiType.Destroy);
                assertTrue(destroy.canTarget(cards.get(6)));
                destroy.getTargets().add(cards.get(6));
            });
            checkpoint("after_reply");
            resolve();
            checkpoint("after_type_change");
            trace.addProperty("target_legal_after_type_change", force.canTargetSpellAbility(drake));
            resolve();
            checkpoint("after_negation");
        }

        SpellAbility negation(Card force, SpellAbility selected, boolean pitch) {
            SpellAbility printed = force.getFirstSpellAbility();
            printed.setActivatingPlayer(caster);
            var alternatives = GameActionUtil.getAlternativeCosts(printed, caster, true);
            var candidates = new ArrayList<String>();
            Card paid = null;
            SpellAbility selectedCost = printed;
            for (var alternative : alternatives) {
                alternative.setActivatingPlayer(caster);
                for (var part : alternative.getPayCosts().getCostParts()) {
                    if (part instanceof CostExile exile) {
                        assertEquals(exile.getFrom(), List.of(ZoneType.Hand));
                        var chosen = ComputerUtil.chooseExileFrom(caster, exile, force, 1, alternative, false);
                        if (chosen != null) {
                            for (var card : chosen) candidates.add(zoneId(card));
                            if (pitch && !chosen.isEmpty()) {
                                selectedCost = alternative;
                                paid = chosen.getFirst();
                            }
                        }
                    }
                }
            }
            choices.addProperty("printed_cost", printed.getPayCosts().getCostMana().getMana().toString());
            choices.add("pitch_candidates", JSON.toJsonTree(candidates));
            choices.addProperty("printed_playable", printed.canPlay());
            choices.addProperty("printed_cost_payable", ComputerUtilCost.canPayCost(printed, caster, false));
            var targets = new ArrayList<String>();
            for (var item : game.getStack()) {
                var spell = item.getSpellAbility();
                if (selectedCost.canTargetSpellAbility(spell)) targets.add(nativeStackId(spell));
            }
            choices.add("targets", JSON.toJsonTree(targets));
            if (!targets.contains(nativeStackId(selected)) && !pitch) {
                trace.addProperty("blocked", "The native Negation target validator did not admit the stack spell with Stack Lens active.");
                return null;
            }
            assertTrue(targets.contains(nativeStackId(selected)));
            if (pitch) assertNotNull(paid);
            final String paidId = paid == null ? null : zoneId(paid);
            final int life = caster.getLife();
            SpellAbility answer = cast(caster, selectedCost, spell -> stackTarget(spell, selected));
            var payment = new JsonObject();
            payment.addProperty("mode", pitch ? "pitch" : "mana");
            var spent = new JsonArray();
            for (byte color : MagicColor.WUBRGC) {
                spent.add(answer.getPayingMana().stream().filter(mana -> mana.getColor() == color).count());
            }
            payment.add("mana_spent", spent);
            payment.addProperty("life_paid", life - caster.getLife());
            payment.addProperty("target", nativeStackId(answer.getTargets().getTargetSpells().iterator().next()));
            payment.addProperty("pitched_card", paidId);
            trace.add("payment", payment);
            return answer;
        }

        void stackTarget(SpellAbility source, SpellAbility target) {
            assertTrue(source.canTargetSpellAbility(target));
            source.getTargets().add(target);
        }

        SpellAbility cast(Player player, SpellAbility ability, Consumer<SpellAbility> targets) {
            ability.setActivatingPlayer(player);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability, targets));
            game.getStack().addAllTriggeredAbilitiesToStack();
            for (var item : game.getStack()) {
                var spell = item.getSpellAbility();
                if (spell.isSpell() == ability.isSpell() && !spell.isTrigger()
                        && spell.getHostCard().getId() == ability.getHostCard().getId()) {
                    return spell;
                }
            }
            throw new AssertionError("Announcement did not reach the stack: " + ability);
        }

        void resolve() {
            game.getStack().resolveStack();
            game.getAction().checkStateEffects(false, new java.util.HashSet<>());
            game.getStack().addAllTriggeredAbilitiesToStack();
        }

        String role(Player player) {
            if (player == active) return "active";
            assertSame(player, caster);
            return "caster";
        }

        String nativeStackId(SpellAbility spell) {
            String id = stackIds.get(spell.getId());
            assertNotNull(id, spell.toString());
            return id;
        }

        String zoneId(Card card) {
            return card.getId() + "@" + card.getGameTimestamp();
        }

        JsonObject zoneCard(Card card, ZoneType zone) {
            var row = new JsonObject();
            row.addProperty("id", zoneId(card));
            row.addProperty("physical_id", Integer.toString(card.getId()));
            row.addProperty("card", card.getName());
            row.addProperty("owner", role(card.getOwner()));
            row.addProperty("zone", zone.name());
            row.addProperty("copy", card.isCopiedSpell());
            if (zone == ZoneType.Battlefield) {
                row.addProperty("controller", role(card.getController()));
                row.addProperty("tapped", card.isTapped());
            }
            return row;
        }

        void checkpoint(String name) {
            var stack = new ArrayList<JsonObject>();
            for (var item : game.getStack()) {
                var spell = item.getSpellAbility();
                stackIds.put(spell.getId(), Integer.toString(item.getId()));
            }
            for (var item : game.getStack()) {
                var spell = item.getSpellAbility();
                Card card = spell.getHostCard();
                var row = new JsonObject();
                row.addProperty("id", nativeStackId(spell));
                row.addProperty("ability_id", spell.getId());
                row.addProperty("card", card.getName());
                row.addProperty("source_id", card.getId());
                row.addProperty("controller", role(spell.getActivatingPlayer()));
                row.addProperty("kind", spell.isSpell() ? (spell.isCopied() ? "copy" : "spell")
                        : spell.isTrigger() ? "triggered" : "activated");
                if (spell.isSpell()) {
                    row.addProperty("owner", role(card.getOwner()));
                    row.addProperty("card_id", zoneId(card));
                    row.addProperty("physical_id", Integer.toString(card.getId()));
                    row.add("types", JSON.toJsonTree(card.getType().getCoreTypes().stream().map(Enum::name).toList()));
                }
                var targets = new JsonArray();
                for (SpellAbility part = spell; part != null; part = part.getSubAbility()) {
                    for (var target : part.getTargets()) {
                        var t = new JsonObject();
                        if (target instanceof SpellAbility sa) t.addProperty("stack", nativeStackId(sa));
                        else if (target instanceof Card c) t.addProperty("zone", zoneId(c));
                        else if (target instanceof Player p) t.addProperty("player", role(p));
                        else throw new AssertionError(target);
                        targets.add(t);
                    }
                }
                row.add("targets", targets);
                stack.add(row);
            }
            Collections.reverse(stack);

            var zones = new JsonArray();
            var life = new JsonArray();
            var mana = new JsonArray();
            var libraries = new JsonArray();
            for (Player player : List.of(active, caster)) {
                life.add(player.getLife());
                var pool = new JsonArray();
                for (byte color : MagicColor.WUBRGC) pool.add(player.getManaPool().getAmountOfColor(color));
                mana.add(pool);
                libraries.add(player.getCardsIn(ZoneType.Library).size());
                for (ZoneType zone : List.of(ZoneType.Hand, ZoneType.Battlefield, ZoneType.Graveyard, ZoneType.Exile)) {
                    for (Card card : player.getCardsIn(zone)) zones.add(zoneCard(card, zone));
                }
            }

            var row = new JsonObject();
            row.add("stack", JSON.toJsonTree(stack));
            row.add("zones", zones);
            row.add("life", life);
            row.add("mana", mana);
            row.add("library_sizes", libraries);
            checkpoints.add(name, row);
        }
    }
}
