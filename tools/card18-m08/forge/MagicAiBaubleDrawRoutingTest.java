package forge.ai.simulation;

import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollectionView;
import forge.game.card.CounterEnumType;
import forge.game.combat.Combat;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.replacement.ReplacementEffect;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import magicai.BaubleDrawRoutingTrace;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;

import static magicai.BaubleDrawRoutingTrace.*;
import static org.testng.Assert.*;

/** Scripted decisions in the pinned phase and stack loop. */
public class MagicAiBaubleDrawRoutingTest extends AITest {
    private Game game;
    private BaubleDrawRoutingTrace trace;
    private Player caster;
    private Player opponent;
    private final List<Integer> sources = new ArrayList<>();
    private JsonArray forcedReplacements;
    private int announced;

    private String seat(Player player) {
        return game.getRegisteredPlayers().get(0) == player ? "One" : "Two";
    }

    private String step() {
        return switch (game.getPhaseHandler().getPhase()) {
            case MAIN1 -> "PrecombatMain";
            case UPKEEP -> "Upkeep";
            case DRAW -> "Draw";
            default -> throw new AssertionError(game.getPhaseHandler().getPhase());
        };
    }

    private int source(SpellAbility ability) {
        assertEquals(ability.getHostCard().getName(), BAUBLE);
        assertSame(ability.getActivatingPlayer(), caster);
        int ordinal = sources.indexOf(ability.getHostCard().getId()) + 1;
        assertTrue(ordinal > 0);
        return ordinal;
    }

    private JsonObject entry(SpellAbility ability) {
        JsonObject value = new JsonObject();
        value.addProperty("controller", seat(ability.getActivatingPlayer()));
        if (BOWMASTERS.equals(ability.getHostCard().getName())) {
            assertTrue(ability.isTrigger());
            assertEquals(ability.getApi(), ApiType.DealDamage);
            value.addProperty("source", BOWMASTERS);
            value.addProperty("kind", "observer");
            value.addProperty("target", seat(ability.getTargets().getFirstTargetedPlayer()));
        } else {
            value.addProperty("source", source(ability));
            if (ability.isTrigger()) {
                assertEquals(ability.getApi(), ApiType.Draw);
                assertFalse(ability.usesTargeting());
                value.addProperty("kind", "draw");
            } else {
                assertEquals(ability.getApi(), ApiType.PeekAndReveal);
                value.addProperty("kind", "look");
                value.addProperty("target", seat(ability.getTargets().getFirstTargetedPlayer()));
            }
        }
        return value;
    }

    private JsonObject point() {
        JsonObject point = new JsonObject();
        point.addProperty("turn", game.getPhaseHandler().getTurn());
        point.addProperty("active", seat(game.getPhaseHandler().getPlayerTurn()));
        point.addProperty("step", step());
        JsonObject players = new JsonObject();
        for (Player player : game.getRegisteredPlayers()) {
            JsonObject board = new JsonObject();
            board.addProperty("life", player.getLife());
            for (ZoneType zone : List.of(ZoneType.Library, ZoneType.Hand, ZoneType.Graveyard, ZoneType.Exile)) {
                var names = player.getCardsIn(zone).stream().map(Card::getName);
                if (zone != ZoneType.Library) names = names.sorted();
                board.add(zone.name().toLowerCase(java.util.Locale.ROOT), JSON.toJsonTree(names.toList()));
            }
            var battlefield = player.getCardsIn(ZoneType.Battlefield);
            board.add("battlefield", JSON.toJsonTree(battlefield.stream()
                    .map(c -> c.getName() + "|" + c.isTapped()).sorted().toList()));
            board.add("armies", JSON.toJsonTree(battlefield.stream().filter(c -> c.getType().hasCreatureType("Army"))
                    .map(c -> c.getCounters(CounterEnumType.P1P1)).sorted().toList()));
            players.add(seat(player), board);
        }
        point.add("players", players);
        JsonArray stack = new JsonArray();
        game.getStack().reverseIterator().forEachRemaining(item -> stack.add(entry(item.getSpellAbility())));
        point.add("stack", stack);
        return point;
    }

    private final class Controller extends PlayerControllerAi {
        private final Player actor;

        Controller(Player actor) {
            super(actor.getGame(), actor, actor.getLobbyPlayer());
            this.actor = actor;
        }

        @Override
        public List<SpellAbility> chooseSpellAbilityToPlay() {
            var phase = game.getPhaseHandler();
            if (trace.expectUpkeepDrawLoss && phase.getTurn() >= 2) {
                assertTrue(phase.getTurn() == 2 && phase.is(PhaseType.UPKEEP) && !game.getStack().isEmpty(),
                        "unexpected priority in the losing upkeep or afterward");
            }
            if (phase.getTurn() == 1 && phase.is(PhaseType.MAIN1)) {
                trace.priority(point(), announced);
                if (actor == caster && game.getStack().isEmpty() && announced < sources.size()) {
                    int id = sources.get(announced++);
                    Card card = actor.getCardsIn(ZoneType.Battlefield).stream()
                            .filter(c -> c.getId() == id).findFirst().orElseThrow();
                    SpellAbility ability = card.getSpellAbilities().stream()
                            .filter(a -> a.getApi() == ApiType.PeekAndReveal).findFirst().orElseThrow();
                    ability.setActivatingPlayer(actor);
                    return List.of(ability);
                }
            } else if ((phase.getTurn() == 2 && (phase.is(PhaseType.UPKEEP) || phase.is(PhaseType.DRAW)))
                    || (phase.getTurn() == 3 && phase.is(PhaseType.DRAW))) {
                trace.priority(point(), announced);
            }
            return null;
        }

        @Override
        public boolean playChosenSpellAbility(SpellAbility ability) {
            boolean played = ComputerUtil.handlePlayingSpellAbility(actor, ability, playing -> {
                assertTrue(playing.canTarget(opponent));
                playing.getTargets().add(opponent);
            });
            assertTrue(played);
            return played;
        }

        @Override
        public void declareAttackers(Player p, Combat combat) {
            assertSame(p, actor);
        }

        @Override
        public void declareBlockers(Player p, Combat combat) {
            assertSame(p, actor);
        }

        @Override
        public List<SpellAbility> orderSimultaneousSa(List<SpellAbility> abilities) {
            if (abilities.isEmpty()) return abilities;
            assertSame(actor, caster);
            if (abilities.size() == 2) {
                trace.orderedDraws(seat(actor), abilities.stream()
                        .map(MagicAiBaubleDrawRoutingTest.this::source).toList());
            }
            return abilities.stream().sorted(Comparator.comparingInt(MagicAiBaubleDrawRoutingTest.this::source)).toList();
        }

        @Override
        public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities) {
            if (abilities.stream().noneMatch(a -> BOWMASTERS.equals(a.getHostCard().getName()))) {
                super.orderAndPlaySimultaneousSa(abilities);
                return;
            }
            assertEquals(abilities.size(), 1);
            SpellAbility ability = abilities.get(0);
            assertSame(ability.getActivatingPlayer(), actor);
            Player selected = actor == caster ? opponent : caster;
            List<String> offered = game.getRegisteredPlayers().stream().filter(ability::canTarget)
                    .map(MagicAiBaubleDrawRoutingTest.this::seat).toList();
            assertTrue(ability.canTarget(selected));
            trace.target(seat(actor), offered, seat(selected));
            ability.resetTargets();
            ability.getTargets().add(selected);
            assertTrue(ComputerUtil.playStack(ability, actor, game));
        }

        @Override
        public void reveal(CardCollectionView cards, ZoneType zone, Player owner, String prefix, boolean suffix) {
            assertSame(actor, caster);
            assertSame(owner, opponent);
            assertEquals(zone, ZoneType.Library);
            assertEquals(cards.size(), 1);
            trace.look(seat(actor), seat(owner), source(game.getStack().peekAbility()), cards.get(0).getName());
        }

        @Override
        public ReplacementEffect chooseSingleReplacementEffect(List<ReplacementEffect> offered) {
            List<String> names = offered.stream().map(effect -> effect.getHostCard().getName()).toList();
            if (offered.size() == 1) {
                // Forge delegates the automatic selection of a sole effect too.
                JsonObject forced = new JsonObject();
                forced.addProperty("turn", game.getPhaseHandler().getTurn());
                forced.addProperty("step", step());
                forced.addProperty("actor", seat(actor));
                forced.addProperty("source", names.get(0));
                if (trace.expectUpkeepDrawLoss) {
                    assertSame(actor, caster);
                    assertEquals(names.get(0), THIEF);
                    assertSame(offered.get(0).getHostCard().getController(), opponent);
                    forced.addProperty("bauble", source(game.getStack().peekAbility()));
                }
                forcedReplacements.add(forced);
                return offered.get(0);
            }
            return offered.get(trace.orderReplacement(game.getPhaseHandler().getTurn(), step(), seat(actor), names));
        }

        @Override
        public boolean confirmReplacementEffect(ReplacementEffect replacement, SpellAbility ability,
                GameEntity affected, String question) {
            assertEquals(replacement.getHostCard().getName(), FAMILIAR);
            assertSame(affected, actor);
            return trace.confirmSkip(game.getPhaseHandler().getTurn(), step(), seat(actor), question);
        }
    }

    @DataProvider
    public Object[][] scenarios() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        for (String name : fixture().getAsJsonObject("cases").keySet()) {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[]{name, seat});
        }
        return rows.toArray(Object[][]::new);
    }

    @Test(dataProvider = "scenarios")
    public void drawRouting(String scenario, int casterIndex) throws Exception {
        trace = new BaubleDrawRoutingTrace(fixture(), scenario);
        sources.clear();
        forcedReplacements = new JsonArray();
        announced = 0;
        game = initAndCreateGame();
        caster = game.getRegisteredPlayers().get(casterIndex);
        opponent = game.getRegisteredPlayers().get(1 - casterIndex);
        for (JsonObject row : trace.objects) {
            Player owner = "One".equals(row.get("owner").getAsString()) ? caster : opponent;
            ZoneType zone = ZoneType.valueOf(row.get("zone").getAsString());
            Card card = addCardToZone(row.get("card").getAsString(), owner, zone);
            if (BAUBLE.equals(card.getName())) sources.add(card.getId());
        }
        caster.setLife(trace.setup.getAsJsonArray("life").get(0).getAsInt(), null);
        opponent.setLife(trace.setup.getAsJsonArray("life").get(1).getAsInt(), null);
        game.getRegisteredPlayers().forEach(p -> p.dangerouslySetController(new Controller(p)));
        var phase = game.getPhaseHandler();
        phase.devModeSet(PhaseType.MAIN1, caster);
        for (int i = 0; i < 100 && !game.isGameOver() && !trace.points.has(trace.lastPoint()); i++) {
            phase.mainLoopStep();
            if (trace.expectUpkeepDrawLoss && trace.points.has("after_observer_1")
                    && game.getStack().isEmpty() && !game.isGameOver()) {
                // The next loop step checks state-based actions before offering priority.
                assertFalse(trace.diagnostics.has("before_loss"));
                trace.diagnostics.add("before_loss", point());
            }
        }
        assertEquals(game.isGameOver(), trace.expectUpkeepDrawLoss);
        if (trace.expectUpkeepDrawLoss) {
            assertTrue(opponent.hasLost());
            assertTrue(caster.hasWon());
            JsonObject terminal = point();
            terminal.addProperty("winner", seat(caster));
            trace.points.add("terminal", terminal);
            trace.diagnostics.addProperty("loss_reason", opponent.getOutcome().lossState.name());
            trace.diagnostics.addProperty("end_reason", game.getOutcome().getWinCondition().name());
            JsonObject draws = new JsonObject();
            game.getRegisteredPlayers().forEach(p -> draws.addProperty(seat(p), p.getNumDrawnThisTurn()));
            trace.diagnostics.add("draws_this_turn", draws);
        }
        trace.diagnostics.addProperty("game_over", game.isGameOver());
        trace.diagnostics.add("forced_replacement_callbacks", forcedReplacements);
        trace.write(seat(caster));
        assertTrue(trace.points.has(trace.lastPoint()), trace.points.toString());
    }
}
