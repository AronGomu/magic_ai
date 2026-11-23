package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.combat.Combat;
import forge.game.combat.CombatUtil;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiBalefulStrixTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.strix.";
    private static final String STRIX = "Baleful Strix";
    private static final String GROUNDER = "Grizzly Bears";
    private static final String FLIER = "Gilded Drake";

    @DataProvider
    public Object[][] windows() throws Exception {
        var path = Path.of(System.getProperty(IO + "input"));
        var cases = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(path)).getAsJsonArray().forEach(caseName -> {
            for (int seat : new int[] {0, 1}) cases.add(new Object[] {caseName.getAsString(), seat});
        });
        return cases.toArray(Object[][]::new);
    }

    private static JsonObject body(Card card) {
        assertTrue(card.isCreature() && card.isArtifact());
        assertTrue(card.isBlue() && card.isBlack() && card.getColor().countColors() == 2);
        assertTrue(card.getType().hasSubtype("Bird"));
        assertTrue(card.hasKeyword("Deathtouch") && card.hasKeyword("Flying"));
        var result = new JsonObject();
        result.add("types", JSON.toJsonTree(List.of("Artifact", "Creature")));
        result.add("subtypes", JSON.toJsonTree(List.of("Bird")));
        result.add("stats", JSON.toJsonTree(List.of(card.getNetPower(), card.getNetToughness())));
        result.add("keywords", JSON.toJsonTree(List.of("Deathtouch", "Flying")));
        result.addProperty("mana_value", card.getCMC());
        return result;
    }

    private static JsonObject state(Game game, Player caster, Player opponent, Card strix) {
        var result = new JsonObject();
        List<Player> players = List.of(caster, opponent);
        result.add("hands", JSON.toJsonTree(players.stream().map(p -> p.getCardsIn(ZoneType.Hand)
                .stream().map(Card::getName).sorted().toList()).toList()));
        result.add("graveyards", JSON.toJsonTree(players.stream().map(p -> p.getCardsIn(ZoneType.Graveyard)
                .stream().map(Card::getName).sorted().toList()).toList()));
        result.add("library_sizes", JSON.toJsonTree(players.stream().map(p -> p.getCardsIn(ZoneType.Library)
                .size()).toList()));
        result.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).toList()));
        result.addProperty("strix_zone", game.getCardState(strix).getZone().getZoneType().name());
        result.addProperty("stack_size", game.getStack().size());
        return result;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility play(Game game, Player player, Card source, Object target) {
        game.getPhaseHandler().setPriority(player);
        var ability = source.getFirstSpellAbility();
        ability.setActivatingPlayer(player);
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability, choice -> {
            if (target instanceof Card card) {
                assertTrue(choice.canTarget(card));
                choice.getTargets().add(card);
            } else if (target instanceof SpellAbility spell) {
                assertTrue(choice.canTargetSpellAbility(spell));
                choice.getTargets().add(spell);
            }
        }));
        return game.getStack().peekAbility();
    }

    private JsonObject combat(Game game, Player caster, Player opponent, Card strix) {
        var ground = addCard(GROUNDER, opponent);
        var flier = addCard(FLIER, opponent);
        var phase = game.getPhaseHandler();
        phase.devModeSet(PhaseType.COMBAT_DECLARE_ATTACKERS, caster, 1);
        var combat = new Combat(caster);
        phase.setCombat(combat);
        strix.setSickness(false); // The fixture opens with an established attacker.
        settle(game);
        assertTrue(game.getStack().isEmpty());
        var result = new JsonObject();
        result.add("body", body(strix));
        assertTrue(CombatUtil.canAttack(strix, opponent));
        combat.addAttacker(strix, opponent);
        strix.tap(true, null, null);
        CombatUtil.checkDeclaredAttacker(game, strix, combat, true);
        phase.devModeSet(PhaseType.COMBAT_DECLARE_BLOCKERS, caster, false, 1);
        var legal = List.of(ground, flier).stream().filter(card -> CombatUtil.canBlock(strix, card))
                .map(Card::getName).toList();
        assertEquals(legal, List.of(FLIER));
        result.add("legal_blockers", JSON.toJsonTree(legal));
        combat.addBlocker(strix, flier);
        combat.orderBlockersForDamageAssignment();
        combat.orderAttackersForDamageAssignment();
        assertTrue(combat.assignCombatDamage(false));
        combat.dealAssignedDamage();
        settle(game);
        assertTrue(game.getCardState(ground).isInZone(ZoneType.Battlefield));
        assertTrue(game.getCardState(flier).isInZone(ZoneType.Graveyard));
        assertTrue(game.getCardState(strix).isInZone(ZoneType.Graveyard));
        assertNotEquals(game.getCardState(flier).getGameTimestamp(), flier.getGameTimestamp());
        assertNotEquals(game.getCardState(strix).getGameTimestamp(), strix.getGameTimestamp());
        return result;
    }

    @Test(dataProvider = "windows")
    public void strix(String window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        caster.setLife(20, null);
        opponent.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster, 1);
        addCardToZone("Ponder", caster, ZoneType.Library);
        addCardToZone("Mountain", opponent, ZoneType.Library);
        var result = new JsonObject();
        for (String key : List.of("paid_stack", "entry", "after_response", "combat")) {
            result.add(key, JsonNull.INSTANCE);
        }
        Card strix;
        if (window.equals("combat")) {
            strix = addCard(STRIX, caster);
            result.add("combat", combat(game, caster, opponent, strix));
        } else {
            strix = addCardToZone(STRIX, caster, ZoneType.Hand);
            body(strix);
            var island = addCard("Island", caster);
            var swamp = addCard("Swamp", caster);
            addCardToZone("Brainstorm", opponent, ZoneType.Hand);
            Card response = switch (window) {
                case "countered" -> {
                    addCard("Island", opponent);
                    addCard("Island", opponent);
                    yield addCardToZone("Counterspell", opponent, ZoneType.Hand);
                }
                case "stifled" -> {
                    addCard("Island", opponent);
                    yield addCardToZone("Stifle", opponent, ZoneType.Hand);
                }
                case "source-removed" -> {
                    addCard("Plains", opponent);
                    addCard("Forest", opponent);
                    yield addCardToZone("Disenchant", opponent, ZoneType.Hand);
                }
                case "torpor-orb", "notion-thief" -> {
                    addCard(window.equals("torpor-orb") ? "Torpor Orb" : "Notion Thief", opponent);
                    yield null;
                }
                default -> null;
            };
            settle(game);
            var spell = play(game, caster, strix, null);
            long stackStamp = spell.getHostCard().getGameTimestamp();
            // Forge copies the card for the stack while preserving its timestamp.
            assertNotSame(spell.getHostCard(), strix);
            assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
            assertEquals(spell.getHostCard().getId(), strix.getId());
            assertSame(spell.getActivatingPlayer(), caster);
            assertTrue(spell.getTargets().isEmpty());
            body(spell.getHostCard());
            assertEquals(spell.getPayingMana().size(), 2);
            assertTrue(island.isTapped() && swamp.isTapped());
            var paid = new JsonObject();
            paid.add("funding", JSON.toJsonTree(List.of(island.getName(), swamp.getName())));
            paid.addProperty("mana_value", spell.getHostCard().getCMC());
            paid.add("state", state(game, caster, opponent, strix));
            result.add("paid_stack", paid);
            if (window.equals("countered")) {
                play(game, opponent, response, spell);
                resolve(game);
                var grave = game.getCardState(strix);
                assertTrue(grave.isInZone(ZoneType.Graveyard));
                assertNotEquals(grave.getGameTimestamp(), stackStamp);
            } else {
                resolve(game);
                var permanent = game.getCardState(strix);
                assertTrue(permanent.isInZone(ZoneType.Battlefield));
                assertNotEquals(permanent.getGameTimestamp(), stackStamp);
                boolean triggers = !window.equals("torpor-orb");
                assertEquals(game.getStack().size(), triggers ? 1 : 0);
                var entry = new JsonObject();
                entry.add("body", body(permanent));
                entry.addProperty("draw_trigger", triggers);
                entry.add("state", state(game, caster, opponent, strix));
                result.add("entry", entry);
                if (triggers) {
                    var trigger = game.getStack().peekAbility();
                    assertTrue(trigger.isTrigger() && trigger.getTargets().isEmpty());
                    assertSame(trigger.getActivatingPlayer(), caster);
                    assertEquals(trigger.getHostCard().getId(), permanent.getId());
                    if (response != null) {
                        boolean removal = window.equals("source-removed");
                        play(game, opponent, response, removal ? permanent : trigger);
                        resolve(game);
                        if (removal) {
                            assertSame(game.getStack().peekAbility(), trigger);
                            assertTrue(game.getCardState(strix).isInZone(ZoneType.Graveyard));
                            assertNotEquals(game.getCardState(strix).getGameTimestamp(), permanent.getGameTimestamp());
                        }
                        result.add("after_response", state(game, caster, opponent, strix));
                    }
                    if (!game.getStack().isEmpty()) resolve(game);
                }
            }
        }
        assertTrue(game.getStack().isEmpty());
        result.add("final", state(game, caster, opponent, strix));
        String filename = window + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty(IO + "output"), filename), result.toString());
    }
}
