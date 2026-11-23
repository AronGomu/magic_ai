package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.combat.Combat;
import forge.game.combat.CombatUtil;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.trigger.WrappedAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

import static org.testng.Assert.*;

/** Drive native combat and the printed Barrowgoyf ability in both seats. */
public class MagicAiBarrowgoyfTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String BARROW = "Barrowgoyf";
    private static final String IO = "magicai.barrowgoyf.";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(window -> {
                    for (int seat = 0; seat < 2; seat++) rows.add(new Object[]{window.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static List<String> cards(Player p, ZoneType zone) {
        return p.getCardsIn(zone).stream().map(Card::getName).sorted().toList();
    }

    private static JsonObject state(Player a, Player b, Card barrow) {
        var game = a.getGame();
        var seats = List.of(a, b);
        var row = new JsonObject();
        row.add("stats", JSON.toJsonTree(barrow.isInPlay()
                ? List.of(barrow.getNetPower(), barrow.getNetToughness()) : null));
        row.add("life", JSON.toJsonTree(seats.stream().map(Player::getLife).toList()));
        row.add("library_sizes", JSON.toJsonTree(seats.stream()
                .map(p -> p.getCardsIn(ZoneType.Library).size()).toList()));
        row.add("graveyards", JSON.toJsonTree(seats.stream().map(p -> cards(p, ZoneType.Graveyard)).toList()));
        row.add("exile", JSON.toJsonTree(seats.stream().map(p -> game.getCardsIn(ZoneType.Exile).stream()
                .filter(c -> c.getOwner() == p).map(Card::getName).sorted().toList()).toList()));
        row.add("own_hand", JSON.toJsonTree(cards(a, ZoneType.Hand)));
        row.addProperty("stack", game.getStack().size());
        return row;
    }

    @Test(dataProvider = "windows")
    public void barrowgoyf(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        var barrow = addCard(BARROW, a);
        var oldExile = addCardToZone("Delver of Secrets", a, ZoneType.Exile);
        addCardToZone("Lotus Petal", a, ZoneType.Graveyard);
        addCardToZone("Lightning Bolt", b, ZoneType.Hand);
        addCardToZone("Island", b, ZoneType.Library);
        window.getAsJsonArray("opponent_graveyard").forEach(c ->
                addCardToZone(c.getAsString(), b, ZoneType.Graveyard));
        var other = window.has("opponent_permanent")
                ? addCard(window.get("opponent_permanent").getAsString(), b) : null;
        var library = new ArrayList<Card>();
        window.getAsJsonArray("library").forEach(c ->
                library.add(addCardToZone(c.getAsString(), a, ZoneType.Library)));
        boolean blocked = window.has("block") && window.get("block").getAsBoolean();
        var options = new ArrayList<List<String>>();
        var millDecisions = new ArrayList<Boolean>();
        a.dangerouslySetController(new PlayerControllerAi(game, a, a.getLobbyPlayer()) {
            @Override
            public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities) {
                for (var ability : abilities) {
                    assertTrue(ability.isTrigger() && ability.getHostCard().getId() == barrow.getId());
                    assertFalse(ability.usesTargeting());
                    assertTrue(ComputerUtil.playStack(ability, a, game));
                }
            }

            @Override
            public boolean confirmTrigger(WrappedAbility ability) {
                assertEquals(ability.getHostCard().getId(), barrow.getId());
                boolean accept = window.get("mill").getAsBoolean();
                millDecisions.add(accept);
                return accept;
            }

            @Override
            public Card chooseSingleCardForZoneChange(ZoneType destination, List<ZoneType> origin,
                    SpellAbility ability, CardCollection valid, DelayedReveal reveal,
                    String title, boolean optional, Player decider) {
                assertEquals(ability.getHostCard().getId(), barrow.getId());
                assertSame(decider, a);
                assertSame(destination, ZoneType.Hand);
                assertTrue(optional);
                assertTrue(valid.stream().allMatch(c -> c.isCreature()
                        && (c.isInZone(ZoneType.Graveyard) || c.isInZone(ZoneType.Exile))
                        && c.getId() != oldExile.getId()
                        && library.stream().anyMatch(original -> original.getId() == c.getId())));
                options.add(valid.stream().map(Card::getName).sorted().toList());
                return window.has("recovery") ? valid.stream()
                        .filter(e -> e.getName().equals(window.get("recovery").getAsString()))
                        .findFirst().orElseThrow() : null;
            }
        });
        game.getPhaseHandler().devModeSet(PhaseType.COMBAT_DECLARE_ATTACKERS, a, 1);
        var combat = new Combat(a);
        game.getPhaseHandler().setCombat(combat);
        barrow.setSickness(false); // The fixture starts with an established attacker.
        settle(game);
        assertTrue(barrow.hasKeyword("Deathtouch") && barrow.hasKeyword("Lifelink"));
        assertTrue(CombatUtil.canAttack(barrow, b));
        var trace = new JsonObject();
        trace.add("before", state(a, b, barrow));

        combat.addAttacker(barrow, b);
        barrow.tap(true, null, null);
        game.getTriggerHandler().resetActiveTriggers();
        CombatUtil.checkDeclaredAttacker(game, barrow, combat, true);
        if (blocked) {
            assertTrue(CombatUtil.canBlock(barrow, other));
            combat.addBlocker(barrow, other);
        }
        combat.orderBlockersForDamageAssignment();
        combat.orderAttackersForDamageAssignment();
        combat.fireTriggersForUnblockedAttackers(game);
        assertTrue(combat.assignCombatDamage(false));
        combat.dealAssignedDamage();
        settle(game);
        trace.add("dealt", state(a, b, game.getCardState(barrow)));

        assertEquals(game.getStack().size(), blocked ? 0 : 1);
        if (!blocked) {
            var ability = game.getStack().peekAbility();
            assertSame(ability.getActivatingPlayer(), a);
            assertTrue(ability.isTrigger());
            assertTrue(ability.getTargets().isEmpty());
            game.getStack().resolveStack();
            settle(game);
            if (!window.get("name").getAsString().equals("short-library")) {
                assertEquals(millDecisions, List.of(window.get("mill").getAsBoolean()));
            } else if ("corrected".equals(System.getProperty(IO + "mode"))) {
                assertTrue(millDecisions.isEmpty());
            }
        }
        if (window.has("recovery")) {
            assertEquals(options, List.of(List.of(window.get("recovery").getAsString())));
        } else if (window.get("name").getAsString().equals("decline-recovery")) {
            assertEquals(options, List.of(List.of("Delver of Secrets", "Grizzly Bears")));
        }
        trace.add("after", state(a, b, game.getCardState(barrow)));
        String name = window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty(IO + "output"), name), JSON.toJson(trace));
        System.out.printf("%s optional mill: %s; recovery candidates: %s%n", name, millDecisions, options);
    }
}
