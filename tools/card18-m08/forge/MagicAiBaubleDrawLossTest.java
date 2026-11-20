package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollectionView;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;

import static org.testng.Assert.*;

/** Scripts activations and ordering at native priority windows, then passes to the loss. */
public class MagicAiBaubleDrawLossTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String BAUBLE = "Mishra's Bauble";

    private JsonObject points;
    private JsonObject ordering;
    private JsonArray emptyLooks;
    private JsonArray upkeepPasses;
    private final List<Integer> sources = new ArrayList<>();
    private Game game;
    private Player caster;
    private Player opponent;
    private int announced;

    private String seat(Player player) {
        return game.getRegisteredPlayers().get(0) == player ? "One" : "Two";
    }

    private int source(SpellAbility ability) {
        assertEquals(ability.getHostCard().getName(), BAUBLE);
        assertSame(ability.getActivatingPlayer(), caster);
        int ordinal = sources.indexOf(ability.getHostCard().getId()) + 1;
        assertTrue(ordinal > 0);
        return ordinal;
    }

    private JsonObject entry(SpellAbility ability) {
        JsonObject entry = new JsonObject();
        entry.addProperty("source", source(ability));
        entry.addProperty("controller", seat(ability.getActivatingPlayer()));
        if (ability.isTrigger()) {
            assertEquals(ability.getApi(), ApiType.Draw);
            assertFalse(ability.usesTargeting());
            entry.addProperty("kind", "draw");
        } else {
            assertEquals(ability.getApi(), ApiType.PeekAndReveal);
            entry.addProperty("kind", "look");
            entry.addProperty("target", seat(ability.getTargets().getFirstTargetedPlayer()));
        }
        return entry;
    }

    private JsonObject point() {
        var phase = game.getPhaseHandler();
        JsonObject point = new JsonObject();
        point.addProperty("turn", phase.getTurn());
        point.addProperty("active", seat(phase.getPlayerTurn()));
        point.addProperty("step", switch (phase.getPhase()) {
            case MAIN1 -> "PrecombatMain";
            case UPKEEP -> "Upkeep";
            default -> throw new AssertionError(phase.getPhase());
        });
        if (phase.is(PhaseType.UPKEEP)) point.addProperty("upkeep", phase.getNumUpkeep());
        String progress = game.isGameOver()
                ? game.getRegisteredPlayers().stream().filter(Player::hasWon).findFirst()
                        .map(winner -> "Winner:" + seat(winner)).orElse("Draw")
                : "Active";
        point.addProperty("progress", progress);

        JsonObject players = new JsonObject();
        for (Player player : game.getRegisteredPlayers()) {
            JsonObject board = new JsonObject();
            board.addProperty("life", player.getLife());
            board.add("library", JSON.toJsonTree(player.getCardsIn(ZoneType.Library).stream()
                    .map(Card::getName).toList()));
            board.add("battlefield", JSON.toJsonTree(player.getCardsIn(ZoneType.Battlefield).stream()
                    .map(c -> c.getName() + "|" + c.isTapped()).sorted().toList()));
            board.add("hand", names(player, ZoneType.Hand));
            board.add("graveyard", names(player, ZoneType.Graveyard));
            board.add("exile", names(player, ZoneType.Exile));
            players.add(seat(player), board);
        }
        point.add("players", players);

        JsonArray stack = new JsonArray();
        game.getStack().reverseIterator().forEachRemaining(item -> stack.add(entry(item.getSpellAbility())));
        point.add("stack", stack);
        return point;
    }

    private JsonArray names(Player player, ZoneType zone) {
        return JSON.toJsonTree(player.getCardsIn(zone).stream().map(Card::getName).sorted().toList())
                .getAsJsonArray();
    }

    private final class ScriptedController extends PlayerControllerAi {
        private final Player actor;

        ScriptedController(Player actor) {
            super(actor.getGame(), actor, actor.getLobbyPlayer());
            this.actor = actor;
        }

        @Override
        public List<SpellAbility> chooseSpellAbilityToPlay() {
            var phase = game.getPhaseHandler();
            var stack = game.getStack();
            if (phase.getTurn() == 2) {
                assertTrue(phase.is(PhaseType.UPKEEP), "priority continued past the losing upkeep");
                assertTrue(stack.size() == 2 || stack.size() == 1);
                String key = stack.size() == 2 ? "upkeep_ordered" : "after_first_draw";
                if (!points.has(key)) points.add(key, point());
                JsonObject pass = new JsonObject();
                pass.addProperty("actor", seat(actor));
                pass.addProperty("top", source(stack.peekAbility()));
                upkeepPasses.add(pass);
                return null;
            }
            if (!phase.is(PhaseType.MAIN1)) return null;
            if (announced != 0 && !stack.isEmpty()) {
                String key = "activation_" + announced;
                if (!points.has(key)) points.add(key, point());
                return null;
            }
            if (actor != caster) return null;
            if (announced != 0) {
                String key = "look_resolved_" + announced;
                if (!points.has(key)) points.add(key, point());
            }
            if (announced == sources.size()) return null;
            Card card = caster.getCardsIn(ZoneType.Battlefield).stream()
                    .filter(c -> c.getId() == sources.get(announced)).findFirst().orElseThrow();
            SpellAbility ability = card.getSpellAbilities().stream()
                    .filter(a -> a.getApi() == ApiType.PeekAndReveal).findFirst().orElseThrow();
            announced++;
            ability.setActivatingPlayer(caster);
            return List.of(ability);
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
        public List<SpellAbility> orderSimultaneousSa(List<SpellAbility> abilities) {
            assertSame(actor, caster);
            assertEquals(abilities.size(), 2);
            assertFalse(ordering.has("actor"));
            ordering.addProperty("actor", seat(actor));
            ordering.add("offered", JSON.toJsonTree(abilities.stream()
                    .map(MagicAiBaubleDrawLossTest.this::source).toList()));
            return abilities.stream().sorted(Comparator.comparingInt(MagicAiBaubleDrawLossTest.this::source)).toList();
        }

        @Override
        public void reveal(CardCollectionView cards, ZoneType zone, Player owner, String prefix, boolean suffix) {
            assertSame(actor, caster);
            assertSame(owner, opponent);
            assertEquals(zone, ZoneType.Library);
            assertTrue(cards.isEmpty());
            emptyLooks.add(source(game.getStack().peekAbility()));
        }
    }

    @DataProvider
    public Object[][] seats() {
        return new Object[][] {{0}, {1}};
    }

    @Test(dataProvider = "seats")
    public void terminalUpkeep(int casterIndex) throws Exception {
        JsonObject fixture = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.bauble.input")))).getAsJsonObject();
        points = new JsonObject();
        ordering = new JsonObject();
        emptyLooks = new JsonArray();
        upkeepPasses = new JsonArray();
        sources.clear();
        announced = 0;
        game = initAndCreateGame();
        String first = fixture.get("active").getAsString();
        assertEquals(first, "One");
        caster = game.getRegisteredPlayers().get(casterIndex);
        opponent = game.getRegisteredPlayers().get(1 - casterIndex);
        for (var object : fixture.getAsJsonArray("objects")) {
            JsonObject item = object.getAsJsonObject();
            Player player = first.equals(item.get("owner").getAsString()) ? caster : opponent;
            ZoneType zone = ZoneType.valueOf(item.get("zone").getAsString());
            Card card = addCardToZone(item.get("card").getAsString(), player, zone);
            if (zone == ZoneType.Battlefield) sources.add(card.getId());
        }
        caster.setLife(fixture.getAsJsonArray("life").get(0).getAsInt(), null);
        opponent.setLife(fixture.getAsJsonArray("life").get(1).getAsInt(), null);
        game.getRegisteredPlayers().forEach(p -> p.dangerouslySetController(new ScriptedController(p)));
        var phase = game.getPhaseHandler();
        phase.devModeSet(PhaseType.MAIN1, caster);
        points.add("initial", point());

        JsonObject diagnostics = new JsonObject();
        for (int i = 0; i < 60 && !game.isGameOver(); i++) {
            phase.mainLoopStep();
            if (points.has("after_first_draw") && game.getStack().isEmpty() && !game.isGameOver()
                    && !diagnostics.has("before_loss")) {
                diagnostics.add("before_loss", point());
            }
        }
        assertTrue(game.isGameOver());
        assertTrue(caster.hasLost());
        assertTrue(opponent.hasWon());
        assertFalse(opponent.hasLost());
        assertTrue(diagnostics.has("before_loss"));
        assertEquals(caster.getNumDrawnThisTurn(), 1);
        points.add("terminal", point());
        diagnostics.add("empty_looks", emptyLooks);
        diagnostics.addProperty("loss_reason", caster.getOutcome().lossState.name());
        diagnostics.addProperty("end_reason", game.getOutcome().getWinCondition().name());

        JsonObject trace = new JsonObject();
        trace.addProperty("caster", seat(caster));
        trace.add("points", points);
        trace.add("ordering", ordering);
        trace.add("upkeep_passes", upkeepPasses);
        trace.add("diagnostics", diagnostics);
        Files.writeString(Path.of(System.getProperty("magicai.bauble.output"), seat(caster) + ".json"), trace + "\n");
    }
}
