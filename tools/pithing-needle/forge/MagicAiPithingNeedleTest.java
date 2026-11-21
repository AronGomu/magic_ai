package forge.ai.simulation;

import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.StaticData;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.ComputerUtilCost;
import forge.ai.PlayerControllerAi;
import forge.card.ICardFace;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CounterEnumType;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.player.PlayerActionConfirmMode;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.function.Predicate;
import java.util.stream.Stream;

import static org.testng.Assert.*;

public class MagicAiPithingNeedleTest extends AITest {
    private static final String NEEDLE = "Pithing Needle";
    private static final String KARAKAS = "Karakas";
    private static final String BOSEIJU = "Boseiju, Who Endures";
    private static final String PETAL = "Lotus Petal";
    private static final String FRONT = "Tamiyo, Inquisitive Student";
    private static final String BACK = "Tamiyo, Seasoned Scholar";

    @DataProvider
    public Object[][] windows() throws Exception {
        var windows = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.needle.input")))).getAsJsonArray();
        return windows.asList().stream().flatMap(window ->
                Stream.of(new Object[]{window.getAsJsonObject(), 0},
                          new Object[]{window.getAsJsonObject(), 1})).toArray(Object[][]::new);
    }

    @Test(dataProvider = "windows")
    public void needle(JsonObject input, int seat) throws Exception {
        var game = initAndCreateGame();
        var actor = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, actor);
        prepare(actor, input.getAsJsonArray("actor"));
        prepare(opponent, input.getAsJsonArray("opponent"));
        settle(game);
        String window = input.get("name").getAsString();
        String chosen = input.get("chosen").getAsString();
        var names = new JsonArray();
        actor.dangerouslySetController(new PlayerControllerAi(game, actor, actor.getLobbyPlayer()) {
            @Override public String chooseCardName(SpellAbility ability, Predicate<ICardFace> validFace,
                    String valid, String message) {
                String needleName = ability.getHostCard().getName();
                assertEquals(needleName, NEEDLE);
                assertFalse(present(actor, NEEDLE, ZoneType.Battlefield));
                assertTrue(StaticData.instance().getCommonCards().streamAllFaces().anyMatch(face ->
                        face.getName().equals(chosen) && (validFace == null || validFace.test(face))));
                names.add(chosen);
                return chosen;
            }
        });
        opponent.dangerouslySetController(new PlayerControllerAi(game, opponent, opponent.getLobbyPlayer()) {
            @Override public boolean confirmAction(SpellAbility ability, PlayerActionConfirmMode mode,
                    String message, List<String> options, Card card, Map<String, Object> params) {
                if (mode == PlayerActionConfirmMode.ChangeZoneGeneral && ability.getHostCard().getName().equals(BOSEIJU)) {
                    return false;
                }
                return super.confirmAction(ability, mode, message, options, card, params);
            }
        });

        var result = new JsonObject();
        Card hand = find(actor, NEEDLE, ZoneType.Hand);
        if (window.equals("mixed-karakas")) result.add("before", karakas(actor));
        if (window.equals("hand-channel")) result.addProperty("before", channelPlayable(actor));
        String funding = switch (window) {
            case "named-static" -> "Mountain";
            case "current-face" -> "Island";
            default -> "Forest";
        };
        tap(game, actor, funding, 1);
        var announced = announce(game, actor, hand.getFirstSpellAbility(), null);
        Card stack = announced.getHostCard();
        assertEquals(stack.getId(), hand.getId());
        assertNotSame(stack, hand);
        assertFalse(present(actor, NEEDLE, ZoneType.Hand));
        long stackTimestamp = stack.getGameTimestamp();
        assertTrue(stack.isInZone(ZoneType.Stack));
        assertEquals(names.size(), 0);
        var stackState = new JsonObject();
        stackState.addProperty("mana_value", stack.getCMC());
        stackState.addProperty("colorless", stack.isColorless());
        stackState.addProperty("artifact", stack.isArtifact());
        stackState.addProperty("mana_paid", announced.getPayingMana().size());
        result.add("stack", stackState);
        if (window.equals("mixed-karakas")) result.add("on_stack", karakas(actor));
        if (window.equals("hand-channel")) result.addProperty("on_stack", channelPlayable(actor));
        resolve(game);

        Card needle = permanent(actor, NEEDLE);
        assertEquals(needle.getId(), stack.getId());
        assertNotEquals(needle.getGameTimestamp(), stackTimestamp);
        assertEquals(names.size(), 1);
        assertTrue(needle.getNamedCards().contains(chosen));
        result.addProperty("chosen", needle.getNamedCards().iterator().next());
        switch (window) {
            case "mixed-karakas" -> mixedKarakas(game, actor, opponent, needle, result);
            case "hand-channel" -> handChannel(game, actor, opponent, needle, result);
            case "named-static" -> namedStatic(game, actor, opponent, result);
            case "current-face" -> currentFace(game, actor, opponent, needle, result);
            default -> throw new IllegalArgumentException(window);
        }
        Files.writeString(Path.of(System.getProperty("magicai.needle.output"),
                window + (seat == 0 ? "-One.json" : "-Two.json")), result.toString());
    }

    private void prepare(Player player, JsonArray objects) {
        player.setLife(20, null);
        for (var item : objects) {
            var object = item.getAsJsonObject();
            int count = object.has("count") ? object.get("count").getAsInt() : 1;
            for (int i = 0; i < count; i++) {
                addCardToZone(object.get("card").getAsString(), player,
                        ZoneType.valueOf(object.get("zone").getAsString()));
            }
        }
    }

    private static boolean present(Player player, String name, ZoneType zone) {
        return !player.getCardsIn(zone, name).isEmpty();
    }

    private static Card find(Player player, String name, ZoneType zone) {
        return player.getCardsIn(zone, name).stream().findFirst().orElseThrow();
    }

    private static Card permanent(Player player, String name) {
        return find(player, name, ZoneType.Battlefield);
    }

    private static SpellAbility activation(Card card, Player player, Predicate<SpellAbility> kind) {
        return card.getSpellAbilities().stream().filter(SpellAbility::isActivatedAbility)
                .filter(kind).findFirst().orElseThrow().copy(player);
    }

    private static boolean playable(SpellAbility ability, Player player) {
        return ability.canPlay() && ability.checkRestrictions(player);
    }

    private static void tap(Game game, Player actor, String name, int count) {
        game.getPhaseHandler().setPriority(actor);
        var cards = actor.getCardsIn(ZoneType.Battlefield, name).stream()
                .filter(card -> !card.isTapped()).limit(count).toList();
        assertEquals(cards.size(), count);
        for (var card : cards) {
            var ability = activation(card, actor, SpellAbility::isManaAbility);
            assertTrue(playable(ability, actor));
            assertTrue(ComputerUtil.playNoStack(actor, ability, game, false));
        }
    }

    private static SpellAbility announce(Game game, Player actor, SpellAbility ability, Card target) {
        game.getPhaseHandler().setPriority(actor);
        ability.setActivatingPlayer(actor);
        assertTrue(playable(ability, actor), ability.toString());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, target == null ? null : playing -> {
            assertTrue(playing.canTarget(target));
            playing.getTargets().add(target);
        }), ability.toString());
        return game.getStack().peekAbility();
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        assertFalse(game.getStack().isEmpty());
        game.getStack().resolveStack();
        settle(game);
    }

    private static void remove(Game game, Player actor, Player opponent, Card needle, String white, String generic) {
        long battlefieldTimestamp = needle.getGameTimestamp();
        tap(game, opponent, white, 1);
        tap(game, opponent, generic, 1);
        var spell = find(opponent, "Disenchant", ZoneType.Hand).getFirstSpellAbility();
        assertEquals(announce(game, opponent, spell, needle).getPayingMana().size(), 2);
        resolve(game);
        var graveyard = find(actor, NEEDLE, ZoneType.Graveyard);
        assertNotEquals(graveyard.getGameTimestamp(), battlefieldTimestamp);
        assertTrue(game.getStack().isEmpty());
    }

    private static JsonObject karakas(Player player) {
        var land = permanent(player, KARAKAS);
        var row = new JsonObject();
        row.addProperty("mana", playable(activation(land, player, SpellAbility::isManaAbility), player));
        row.addProperty("bounce", playable(activation(land, player, sa -> !sa.isManaAbility()), player));
        return row;
    }

    private static void mixedKarakas(Game game, Player actor, Player opponent, Card needle, JsonObject result) {
        var locked = new JsonArray();
        var target = permanent(opponent, FRONT);
        for (var player : List.of(actor, opponent)) {
            game.getPhaseHandler().setPriority(player);
            var land = permanent(player, KARAKAS);
            var blocked = activation(land, player, sa -> !sa.isManaAbility());
            locked.add(karakas(player));
            blocked.getTargets().add(target);
            assertFalse(ComputerUtil.playStack(blocked, player, game));
            assertFalse(land.isTapped());
            assertTrue(game.getStack().isEmpty());
        }
        result.add("locked", locked);
        remove(game, actor, opponent, needle, KARAKAS, "Forest");
        game.getPhaseHandler().setPriority(actor);
        result.add("restored", karakas(actor));
        result.addProperty("funded_with_named_land", permanent(opponent, KARAKAS).isTapped());
        var land = permanent(actor, KARAKAS);
        announce(game, actor, activation(land, actor, sa -> !sa.isManaAbility()), target);
        resolve(game);
        result.addProperty("bounced", present(opponent, FRONT, ZoneType.Hand));
    }

    private static SpellAbility channel(Player player) {
        return activation(find(player, BOSEIJU, ZoneType.Hand), player, sa -> sa.getApi() == ApiType.Destroy);
    }

    private static boolean channelPlayable(Player player) {
        var ability = channel(player);
        return playable(ability, player) && ComputerUtilCost.canPayCost(ability, player, false);
    }

    private static void handChannel(Game game, Player actor, Player opponent, Card needle, JsonObject result) {
        var locked = new JsonArray();
        Card petal = permanent(opponent, PETAL);
        for (var player : List.of(actor, opponent)) {
            game.getPhaseHandler().setPriority(player);
            locked.add(channelPlayable(player));
            assertTrue(present(player, BOSEIJU, ZoneType.Hand));
        }
        result.add("locked", locked);
        remove(game, actor, opponent, needle, "Plains", "Island");
        game.getPhaseHandler().setPriority(actor);
        result.addProperty("restored", channelPlayable(actor));
        tap(game, actor, "Forest", 2);
        assertEquals(announce(game, actor, channel(actor), petal).getPayingMana().size(), 2);
        resolve(game);
        result.addProperty("discarded", present(actor, BOSEIJU, ZoneType.Graveyard));
        result.addProperty("petal_destroyed", present(opponent, PETAL, ZoneType.Graveyard));
    }

    private static void namedStatic(Game game, Player actor, Player opponent, JsonObject result) {
        tap(game, actor, "Mountain", 3);
        var moon = announce(game, actor, find(actor, "Blood Moon", ZoneType.Hand).getFirstSpellAbility(), null);
        result.addProperty("named_spell_paid", moon.getPayingMana().size());
        resolve(game);
        game.getPhaseHandler().setPriority(opponent);
        var waste = permanent(opponent, "Wasteland");
        var mana = activation(waste, opponent, SpellAbility::isManaAbility);
        result.addProperty("named_static_active", present(actor, "Blood Moon", ZoneType.Battlefield)
                && waste.getType().hasSubtype("Mountain"));
        result.addProperty("wasteland_red_mana", playable(mana, opponent) && "R".equals(mana.getParam("Produced")));
    }

    private void currentFace(Game game, Player actor, Player opponent, Card needle, JsonObject result) {
        var front = permanent(actor, FRONT);
        long frontTimestamp = front.getGameTimestamp();
        tap(game, actor, "Island", 3);
        announce(game, actor, find(actor, "Meditate", ZoneType.Hand).getFirstSpellAbility(), null);
        resolve(game);
        assertTrue(game.getStack().peekAbility().isTrigger());
        resolve(game);
        var back = permanent(actor, BACK);
        assertEquals(back.getId(), front.getId());
        assertNotEquals(back.getGameTimestamp(), frontTimestamp);
        assertEquals(back.getCounters(CounterEnumType.LOYALTY), 2);
        result.addProperty("transformed", back.getName());
        game.getPhaseHandler().setPriority(actor);
        var loyalty = findSAWithPrefix(back, "+2:");
        loyalty.setActivatingPlayer(actor);
        result.addProperty("loyalty_blocked", !playable(loyalty, actor));
        remove(game, actor, opponent, needle, "Plains", "Forest");
        game.getPhaseHandler().setPriority(actor);
        result.addProperty("loyalty_restored", playable(loyalty, actor));
        announce(game, actor, loyalty, null);
        resolve(game);
        result.addProperty("loyalty_after_activation", back.getCounters(CounterEnumType.LOYALTY));
    }
}
