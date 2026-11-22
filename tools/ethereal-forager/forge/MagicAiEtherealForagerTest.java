package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardCollectionView;
import forge.game.combat.Combat;
import forge.game.combat.CombatUtil;
import forge.game.keyword.Keyword;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.player.PlayerActionConfirmMode;
import forge.game.spellability.SpellAbility;
import forge.game.trigger.WrappedAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;

import static org.testng.Assert.*;

public final class MagicAiEtherealForagerTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String FORAGER = "Ethereal Forager";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var path = Path.of(System.getProperty("magicai.forager.input"));
        JsonParser.parseString(Files.readString(path)).getAsJsonArray().forEach(entry -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {entry.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static List<String> names(JsonObject row, String key) {
        return row.getAsJsonArray(key).asList().stream().map(entry -> entry.getAsString()).toList();
    }

    private static JsonObject zones(Game game, Player actor, Player other) {
        var state = new JsonObject();
        for (var zone : List.of(ZoneType.Graveyard, ZoneType.Exile)) {
            var names = List.of(actor, other).stream().map(player -> game.getCardsIn(zone).stream()
                    .filter(card -> card.getOwner() == player).map(Card::getName).sorted().toList()).toList();
            state.add(zone == ZoneType.Graveyard ? "graveyard" : "exile", JSON.toJsonTree(names));
        }
        return state;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    @Test(dataProvider = "windows")
    public void forager(JsonObject row, int seat) throws Exception {
        var game = initAndCreateGame();
        var actor = game.getRegisteredPlayers().get(seat);
        var other = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, actor, 1);
        actor.setLife(20, null);
        other.setLife(20, null);
        var hand = addCardToZone(FORAGER, actor, ZoneType.Hand);
        addCardToZone("Grizzly Bears", other, ZoneType.Hand);
        var unrelated = addCardToZone("Ponder", actor, ZoneType.Exile);
        addCardToZone("Brainstorm", other, ZoneType.Exile);
        addCardToZone("Ponder", other, ZoneType.Graveyard);
        var graveyard = names(row, "graveyard");
        graveyard.forEach(name -> addCardToZone(name, actor, ZoneType.Graveyard));
        var delved = names(row, "delve");
        var islands = addCards("Island", 6 - delved.size(), actor);
        if (row.has("torpor_orb")) addCard("Torpor Orb", other);
        var removal = row.has("remove_source") ? addCardToZone("Lightning Bolt", other, ZoneType.Hand) : null;
        if (removal != null) addCard("Mountain", other);
        var trace = new JsonObject();
        var paidIds = new HashMap<String, Integer>();
        trace.add("offered", JSON.toJsonTree(List.of()));
        actor.dangerouslySetController(new PlayerControllerAi(game, actor, actor.getLobbyPlayer()) {
            @Override public CardCollectionView chooseCardsToDelve(int generic, CardCollection candidates) {
                assertEquals(generic, 4);
                assertEquals(candidates.stream().map(Card::getName).sorted().toList(),
                        graveyard.stream().sorted().toList());
                assertTrue(candidates.stream().allMatch(card -> card.getOwner() == actor));
                var paid = new CardCollection();
                delved.forEach(name -> paid.add(candidates.stream().filter(card -> card.getName().equals(name))
                        .findFirst().orElseThrow()));
                paid.forEach(card -> paidIds.put(card.getName(), card.getId()));
                return paid;
            }

            @Override public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities) {
                for (var ability : abilities) {
                    assertTrue(ability.isTrigger() && ability.getHostCard().getId() == hand.getId());
                    assertFalse(ability.usesTargeting());
                    assertTrue(ComputerUtil.playStack(ability, actor, game));
                }
            }

            @Override public boolean confirmTrigger(WrappedAbility ability) {
                assertEquals(ability.getHostCard().getId(), hand.getId());
                return true;
            }

            @Override public boolean confirmAction(SpellAbility ability, PlayerActionConfirmMode mode,
                    String message, List<String> options, Card shown, Map<String, Object> params) {
                return true;
            }

            @Override public Card chooseSingleCardForZoneChange(ZoneType destination, List<ZoneType> origin,
                    SpellAbility ability, CardCollection candidates, DelayedReveal reveal, String title,
                    boolean optional, Player chooser) {
                assertEquals(ability.getHostCard().getId(), hand.getId());
                assertEquals(destination, ZoneType.Hand);
                assertEquals(origin, List.of(ZoneType.Exile));
                assertEquals(chooser, actor);
                trace.add("offered", JSON.toJsonTree(candidates.stream().map(Card::getName).sorted().toList()));
                if (!row.has("return")) return null;
                int wanted = paidIds.get(row.get("return").getAsString());
                return candidates.stream().filter(card -> card.getId() == wanted)
                        .findFirst().orElse(null);
            }
        });
        settle(game);
        var printed = hand.getFirstSpellAbility();
        printed.setActivatingPlayer(actor);
        game.getPhaseHandler().setPriority(actor);
        assertTrue(printed.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, printed, playing -> {}));
        settle(game);
        var spell = game.getStack().peekAbility();
        assertTrue(spell.isSpell() && spell.getHostCard().getId() == hand.getId());
        assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
        assertTrue(islands.stream().allMatch(Card::isTapped));
        var cast = new JsonObject();
        cast.add("zones", zones(game, actor, other));
        cast.addProperty("mana_spent", spell.getPayingMana().size());
        cast.addProperty("mana_value", spell.getHostCard().getCMC());
        trace.add("cast", cast);
        resolve(game);
        var forager = game.getCardState(hand);
        assertTrue(forager.isInZone(ZoneType.Battlefield));
        var entry = new JsonObject();
        entry.addProperty("flying", forager.hasKeyword(Keyword.FLYING));
        entry.add("size", JSON.toJsonTree(List.of(forager.getNetPower(), forager.getNetToughness())));
        trace.add("entry", entry);

        // Skip the intervening empty turns. This window starts after summoning sickness.
        game.getPhaseHandler().devModeSet(PhaseType.COMBAT_DECLARE_ATTACKERS, actor, 3);
        forager.setSickness(false);
        var combat = new Combat(actor);
        game.getPhaseHandler().setCombat(combat);
        combat.addAttacker(forager, other);
        forager.tap(true, null, null);
        game.getTriggerHandler().resetActiveTriggers();
        CombatUtil.checkDeclaredAttacker(game, forager, combat, true);
        settle(game);
        trace.addProperty("attack_triggers", game.getStack().size());
        assertTrue(game.getStack().peekAbility().isTrigger());
        if (removal != null) {
            var bolt = removal.getFirstSpellAbility();
            bolt.setActivatingPlayer(other);
            game.getPhaseHandler().setPriority(other);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(other, bolt, playing -> {
                assertTrue(playing.canTarget(forager));
                playing.getTargets().add(forager);
            }));
            resolve(game);
            assertTrue(game.getCardState(forager).isInZone(ZoneType.Graveyard));
        }
        resolve(game);
        assertTrue(game.getStack().isEmpty());
        assertTrue(game.getCardState(unrelated).isInZone(ZoneType.Exile));
        var end = new JsonObject();
        end.add("zones", zones(game, actor, other));
        end.addProperty("forager_zone", game.getCardState(hand).getZone().getZoneType().name());
        end.add("returned", JSON.toJsonTree(actor.getCardsIn(ZoneType.Hand).stream()
                .map(Card::getName).filter(delved::contains).sorted().toList()));
        trace.add("final", end);
        Files.writeString(Path.of(System.getProperty("magicai.forager.output"),
                row.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(trace));
    }
}
