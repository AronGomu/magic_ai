package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.ColorSet;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.GameObject;
import forge.game.ability.effects.CharmEffect;
import forge.game.card.Card;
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
import java.util.HashSet;
import java.util.List;
import java.util.function.Consumer;

import static org.testng.Assert.*;

public class MagicAiRedElementalBlastTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final boolean BLUE_BLAST = "blue".equals(System.getProperty("magicai.blast.element"));
    private static final String BLAST = BLUE_BLAST ? "Blue Elemental Blast" : "Red Elemental Blast";
    private static final String LAND = BLUE_BLAST ? "Island" : "Mountain";
    private static final String TARGET_COLOR = BLUE_BLAST ? "red" : "blue";
    private static final String TARGET_COLOR_FIELD = "target_" + TARGET_COLOR;
    private static final String PAINTER = "Painter's Servant";
    private static final String TALENT = "Stormchaser's Talent";
    private static final String CHANNELER = "Dragon's Rage Channeler";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var path = Path.of(System.getProperty("magicai.blast.input"));
        JsonParser.parseString(Files.readString(path)).getAsJsonArray().forEach(window -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {window.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static boolean flag(JsonObject window, String key) {
        return window.has(key) && window.get(key).getAsBoolean();
    }

    private static boolean hasTargetColor(Card card) {
        return BLUE_BLAST ? card.getColor().hasRed() : card.getColor().hasBlue();
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility cast(Game game, Player caster, Card card, Consumer<SpellAbility> select) {
        game.getPhaseHandler().setPriority(caster);
        var printed = card.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        assertTrue(printed.canPlay(), card.getName());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, printed, select), card.getName());
        settle(game);
        var stacked = game.getStack().peekAbility();
        assertEquals(stacked.getHostCard().getId(), card.getId());
        return stacked;
    }

    private static JsonObject board(Game game, Player caster, Player opponent) {
        var players = List.of(caster, opponent);
        var result = new JsonObject();
        for (var zone : List.of(ZoneType.Battlefield, ZoneType.Graveyard, ZoneType.Exile)) {
            var names = players.stream().map(p -> game.getCardsIn(zone).stream()
                    .filter(c -> c.getOwner() == p).map(Card::getName).sorted().toList()).toList();
            result.add(zone.name().toLowerCase(java.util.Locale.ROOT), JSON.toJsonTree(names));
        }
        result.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).toList()));
        result.addProperty("stack_size", game.getStack().size());
        return result;
    }

    @Test(dataProvider = "windows")
    public void blast(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        var owner = flag(window, "own_target") ? caster : opponent;
        var blastName = window.has("card") ? window.get("card").getAsString() : BLAST;
        var targetName = window.get("target").getAsString();
        var mode = window.get("mode").getAsInt();
        var counter = mode == 0;
        var blocked = flag(window, "blocked");
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, owner);
        caster.setLife(20, null);
        opponent.setLife(20, null);
        int[] chosenMode = {-1};
        for (var player : List.of(caster, opponent)) {
            player.dangerouslySetController(new PlayerControllerAi(game, player, player.getLobbyPlayer()) {
                @Override public ColorSet chooseColors(String message, SpellAbility source,
                        int min, int max, ColorSet options) {
                    assertEquals(source.getHostCard().getName(), PAINTER);
                    assertEquals(min, 1);
                    assertEquals(max, 1);
                    assertTrue(BLUE_BLAST ? options.hasRed() : options.hasBlue());
                    return ColorSet.fromNames(TARGET_COLOR);
                }
                @Override public List<AbilitySub> chooseModeForAbility(SpellAbility source,
                        List<AbilitySub> possible, int min, int max, boolean repeat) {
                    assertSame(player, caster);
                    assertEquals(source.getHostCard().getName(), blastName);
                    assertEquals(min, 1);
                    assertEquals(max, 1);
                    var printed = source.getAdditionalAbilityList("Choices");
                    var selected = printed.get(mode);
                    assertTrue(possible.contains(selected));
                    chosenMode[0] = printed.indexOf(selected);
                    return new ArrayList<>(List.of(selected));
                }
            });
        }
        var hand = addCardToZone(blastName, caster, ZoneType.Hand);
        var manaLand = addCard(LAND, caster);
        var target = addCardToZone(targetName, owner, counter ? ZoneType.Hand : ZoneType.Battlefield);
        if (counter && targetName.equals(TALENT)) addCard("Island", owner);
        if (counter && targetName.equals(CHANNELER)) addCard("Mountain", owner);
        if (window.has("alternate_target")) addCard(window.get("alternate_target").getAsString(), owner);
        addCardToZone("Plains", caster, ZoneType.Library);
        addCardToZone("Plains", opponent, ZoneType.Library);
        addCardToZone("Swamp", opponent, ZoneType.Hand);
        Card painter = null;
        if (flag(window, "painter")) {
            painter = addCardToZone(PAINTER, opponent, ZoneType.Hand);
            addCards("Plains", 2, opponent);
        }
        Card swords = null;
        if (window.has("exile")) {
            swords = addCardToZone("Swords to Plowshares", opponent, ZoneType.Hand);
            addCard("Plains", opponent);
        }
        Card counterspell = null;
        if (flag(window, "counterspell")) {
            counterspell = addCardToZone("Counterspell", opponent, ZoneType.Hand);
            addCards("Island", 2, opponent);
        }
        settle(game);
        if (painter != null) {
            cast(game, opponent, painter, spell -> {});
            resolve(game);
            painter = game.getCardState(painter);
            assertTrue(painter.isInZone(ZoneType.Battlefield));
            assertTrue(hasTargetColor(painter));
        }
        var stackTarget = counter ? cast(game, owner, target, spell -> {}) : null;
        var selectedCard = counter ? stackTarget.getHostCard() : target;
        GameObject selected = counter ? stackTarget : target;
        long targetStamp = selectedCard.getGameTimestamp();

        game.getPhaseHandler().setPriority(caster);
        var printed = hand.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        var choices = printed.getAdditionalAbilityList("Choices");
        choices.forEach(choice -> choice.setActivatingPlayer(caster));
        var available = CharmEffect.makePossibleOptions(printed).stream().map(choices::indexOf).toList();
        assertEquals(available.contains(mode), !blocked);
        var spells = new ArrayList<String>();
        for (var item : game.getStack()) {
            if (choices.get(0).canTargetSpellAbility(item.getSpellAbility())) {
                spells.add(item.getSourceCard().getName());
            }
        }
        spells.sort(String::compareTo);
        var destroy = choices.get(1);
        var permanents = destroy.getTargetRestrictions().getAllCandidates(destroy)
                .stream().map(GameEntity::getName).sorted().toList();
        var candidates = List.of(spells, permanents);
        assertEquals(candidates.get(mode).contains(targetName), !blocked);
        var result = new JsonObject();
        var initial = new JsonObject();
        initial.addProperty("mana_value", hand.getCMC());
        initial.add("modes", JSON.toJsonTree(available));
        initial.add("targets", JSON.toJsonTree(candidates));
        result.add("initial", initial);

        if (blocked) {
            assertTrue(available.isEmpty());
            assertEquals(chosenMode[0], -1);
            assertTrue(hand.isInZone(ZoneType.Hand));
        } else {
            var stackBlast = cast(game, caster, hand, playing -> {
                var ability = playing.getSubAbility();
                assertTrue(ability.canTarget(selected));
                ability.getTargets().add(selected);
            });
            assertEquals(chosenMode[0], mode);
            assertTrue(stackBlast.getHostCard().isInZone(ZoneType.Stack));
            assertFalse(caster.getCardsIn(ZoneType.Hand).contains(hand));
            assertTrue(stackBlast.getSubAbility().getTargets().contains(selected));
            var cast = new JsonObject();
            cast.addProperty("mode", chosenMode[0]);
            cast.addProperty("target", selectedCard.getName());
            cast.addProperty(TARGET_COLOR_FIELD, hasTargetColor(selectedCard));
            cast.addProperty("mana_paid", stackBlast.getPayingMana().size());
            cast.addProperty("stack_size", game.getStack().size());
            result.add("cast", cast);
            if (swords != null) {
                var exileTarget = window.get("exile").getAsString().equals(PAINTER) ? painter : selectedCard;
                cast(game, opponent, swords, ability -> {
                    assertTrue(ability.canTarget(exileTarget));
                    ability.getTargets().add(exileTarget);
                });
                resolve(game);
                assertTrue(game.getCardState(exileTarget).isInZone(ZoneType.Exile));
            }
            if (counterspell != null) {
                cast(game, opponent, counterspell, ability -> {
                    assertTrue(ability.canTarget(selected));
                    ability.getTargets().add(selected);
                });
                resolve(game);
                assertTrue(game.getCardState(selectedCard).isInZone(ZoneType.Graveyard));
            }
            assertSame(game.getStack().peekAbility(), stackBlast);
            var instance = counter ? game.getStack().getInstanceMatchingSpellAbilityID(stackTarget) : null;
            var current = instance != null
                    ? instance.getSpellAbility().getHostCard() : game.getCardState(selectedCard);
            boolean present = (counter ? instance != null : current.isInZone(ZoneType.Battlefield))
                    && current.getGameTimestamp() == targetStamp;
            GameObject currentTarget = instance != null ? instance.getSpellAbility() : current;
            boolean targetHasColor = present && hasTargetColor(current);
            assertEquals(present && stackBlast.getSubAbility().canTarget(currentTarget, true),
                    present && (!blastName.equals(BLAST) || targetHasColor));
            var beforeResolution = new JsonObject();
            beforeResolution.addProperty("target_present", present);
            beforeResolution.addProperty(TARGET_COLOR_FIELD, targetHasColor);
            beforeResolution.addProperty("stack_size", game.getStack().size());
            result.add("before_resolution", beforeResolution);
            resolve(game);
            var grave = game.getCardState(hand);
            assertTrue(grave.isInZone(ZoneType.Graveyard));
            assertNotEquals(grave.getGameTimestamp(), stackBlast.getHostCard().getGameTimestamp());
        }
        while (!game.getStack().isEmpty()) resolve(game);
        var finalTarget = game.getCardState(selectedCard);
        assertTrue(finalTarget.isInZone(ZoneType.valueOf(window.get("final_zone").getAsString())));
        assertEquals(finalTarget.getGameTimestamp() == targetStamp,
                !counter && finalTarget.isInZone(ZoneType.Battlefield));
        assertEquals(manaLand.isTapped(), !blocked);
        result.add("final", board(game, caster, opponent));
        var name = window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty("magicai.blast.output"), name), JSON.toJson(result));
    }
}
