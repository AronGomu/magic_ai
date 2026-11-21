package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.AiCostDecision;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.GameObject;
import forge.game.card.Card;
import forge.game.card.CounterEnumType;
import forge.game.cost.Cost;
import forge.game.cost.CostPayEnergy;
import forge.game.cost.CostPayment;
import forge.game.keyword.Keyword;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.ai.PlayerControllerAi;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import forge.util.collect.FCollectionView;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiVolatileStormdrakeTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String DRAKE = "Volatile Stormdrake";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty("magicai.volatile-stormdrake.input"))))
                .getAsJsonArray().forEach(entry -> {
                    for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {entry.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    private static String field(JsonObject window, String key) {
        return window.has(key) ? window.get(key).getAsString() : "";
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility cast(Game game, Player actor, Card card, GameObject target) {
        game.getPhaseHandler().setPriority(actor);
        SpellAbility spell = card.getFirstSpellAbility();
        spell.setActivatingPlayer(actor);
        assertTrue(spell.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, spell, playing -> {
            if (target != null) {
                assertTrue(playing.canTarget(target));
                playing.getTargets().add(target);
            }
            assertTrue(game.getStack().hasLegalTargeting(playing));
        }));
        settle(game);
        var stacked = game.getStack().peekAbility();
        assertEquals(stacked.getHostCard().getId(), card.getId());
        return stacked;
    }

    private static String role(Player player, Player caster) {
        return player == caster ? "caster" : "opponent";
    }

    private static JsonObject board(Game game, Player caster, Player opponent) {
        var players = List.of(caster, opponent);
        var state = new JsonObject();
        state.add("creatures", JSON.toJsonTree(game.getCardsIn(ZoneType.Battlefield).stream()
                .filter(Card::isCreature).map(c -> List.of(c.getName(), role(c.getOwner(), caster),
                        role(c.getController(), caster))).sorted(java.util.Comparator.comparing(Object::toString)).toList()));
        state.add("graveyards", JSON.toJsonTree(players.stream().map(p -> p.getCardsIn(ZoneType.Graveyard)
                .stream().map(Card::getName).sorted().toList()).toList()));
        state.add("exile", JSON.toJsonTree(players.stream().map(p -> game.getCardsIn(ZoneType.Exile)
                .stream().filter(c -> c.getOwner() == p).map(Card::getName).sorted().toList()).toList()));
        state.add("energy", JSON.toJsonTree(players.stream().map(p -> p.getCounters(CounterEnumType.ENERGY)).toList()));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    @Test(dataProvider = "windows")
    public void stormdrake(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        caster.setLife(20, null);
        opponent.setLife(20, null);
        var hand = addCardToZone(DRAKE, caster, ZoneType.Hand);
        addCard("Island", caster);
        addCard("Island", caster);
        addCard("Child of Night", caster);
        String targetName = field(window, "target");
        Card target = targetName.isEmpty() ? null : addCard(targetName, opponent);
        String support = field(window, "support");
        if (!support.isEmpty()) addCard(support, opponent);
        String response = field(window, "response");
        Player responder = response.equals("steal_target") ? caster : opponent;
        Card answer = switch (response) {
            case "source_bolt", "target_bolt" -> {
                addCard("Mountain", opponent);
                yield addCardToZone("Lightning Bolt", opponent, ZoneType.Hand);
            }
            case "stifle" -> {
                addCard("Island", opponent);
                yield addCardToZone("Stifle", opponent, ZoneType.Hand);
            }
            case "steal_source", "steal_target" -> {
                for (int i = 0; i < 4; i++) addCard("Island", responder);
                yield addCardToZone("Ray of Command", responder, ZoneType.Hand);
            }
            default -> null;
        };
        var result = new JsonObject();
        caster.dangerouslySetController(new PlayerControllerAi(game, caster, caster.getLobbyPlayer()) {
            @Override
            public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities) {
                for (SpellAbility ability : abilities) {
                    assertEquals(ability.getHostCard().getName(), DRAKE);
                    assertEquals(ability.getMinTargets(), 1);
                    assertEquals(ability.getMaxTargets(), 1);
                    if (target == null || !ability.canTarget(target)) continue;
                    ability.resetTargets();
                    ability.getTargets().add(target);
                    assertTrue(game.getStack().hasLegalTargeting(ability));
                    assertTrue(ComputerUtil.playStack(ability, caster, game));
                }
            }

            @Override
            public boolean payCostToPreventEffect(Cost cost, SpellAbility ability, boolean alreadyPaid,
                                                  FCollectionView<Player> payers) {
                assertEquals(ability.getHostCard().getName(), DRAKE);
                assertEquals(payers.size(), 1);
                assertTrue(payers.contains(caster));
                assertFalse(alreadyPaid);
                assertEquals(cost.getCostParts().size(), 1);
                var energy = (CostPayEnergy) cost.getCostParts().get(0);
                if (!energy.canPay(ability, caster, true)) return false;
                var decision = new JsonObject();
                var taken = game.getCardState(target);
                decision.addProperty("amount", Integer.parseInt(energy.getAmount()));
                decision.addProperty("available", caster.getCounters(CounterEnumType.ENERGY));
                decision.addProperty("target_controller", role(taken.getController(), caster));
                decision.addProperty("drake_controller", role(game.getCardState(hand).getController(), caster));
                result.add("payment", decision);
                boolean pay = window.has("pay") && window.get("pay").getAsBoolean();
                decision.addProperty("pay", pay);
                return pay && new CostPayment(cost, ability)
                        .payComputerCosts(new AiCostDecision(caster, ability, true));
            }
        });

        settle(game);
        var spell = cast(game, caster, hand, null);
        assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
        result.addProperty("mana_value", spell.getHostCard().getCMC());
        result.addProperty("mana_paid", spell.getPayingMana().size());
        resolve(game);
        var drake = game.getCardState(hand);
        assertTrue(drake.isInZone(ZoneType.Battlefield));
        assertEquals(drake.getNetPower(), 3);
        assertEquals(drake.getNetToughness(), 2);
        assertTrue(drake.hasKeyword(Keyword.FLYING));
        long drakeStamp = drake.getGameTimestamp();
        long targetStamp = target == null ? -1 : target.getGameTimestamp();
        if (!game.getStack().isEmpty()) {
            var trigger = game.getStack().peekAbility();
            assertSame(trigger.getActivatingPlayer(), caster);
            assertEquals(trigger.getHostCard().getId(), hand.getId());
            result.addProperty("trigger_target", trigger.getTargets().getTargetCards().getFirst().getName());
            if (answer != null) {
                GameObject responseTarget = switch (response) {
                    case "stifle" -> trigger;
                    case "source_bolt", "steal_source" -> drake;
                    default -> target;
                };
                cast(game, responder, answer, responseTarget);
                resolve(game);
                result.add("after_response", board(game, caster, opponent));
            }
            if (!game.getStack().isEmpty()) resolve(game);
        }
        if (game.getCardState(hand).isInZone(ZoneType.Battlefield))
            assertEquals(game.getCardState(hand).getGameTimestamp(), drakeStamp);
        if (target != null && game.getCardState(target).isInZone(ZoneType.Battlefield))
            assertEquals(game.getCardState(target).getGameTimestamp(), targetStamp);
        assertTrue(game.getStack().isEmpty());
        result.add("final", board(game, caster, opponent));
        Files.writeString(Path.of(System.getProperty("magicai.volatile-stormdrake.output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
