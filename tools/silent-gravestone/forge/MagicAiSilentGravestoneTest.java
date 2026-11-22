package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.card.Card;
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
import java.util.LinkedHashMap;
import java.util.List;
import java.util.function.Consumer;

import static org.testng.Assert.*;

public class MagicAiSilentGravestoneTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String CARD = "Silent Gravestone";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty("magicai.gravestone.input"))))
                .getAsJsonArray().forEach(entry -> {
                    for (int seat = 0; seat < 2; seat++) rows.add(new Object[]{entry.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    private static JsonObject board(Game game, Player a, Player b) {
        var seats = List.of(a, b);
        var result = new JsonObject();
        for (var zone : List.of(ZoneType.Graveyard, ZoneType.Exile)) {
            result.add(zone == ZoneType.Graveyard ? "graveyards" : "exile", JSON.toJsonTree(
                    seats.stream().map(p -> p.getCardsIn(zone).stream()
                            .filter(c -> c.getOwner() == p).map(Card::getName).sorted().toList()).toList()));
        }
        result.add("hands", JSON.toJsonTree(seats.stream().map(p -> p.getCardsIn(ZoneType.Hand).size()).toList()));
        result.add("libraries", JSON.toJsonTree(seats.stream().map(p -> p.getCardsIn(ZoneType.Library).size()).toList()));
        result.add("life", JSON.toJsonTree(seats.stream().map(Player::getLife).toList()));
        result.addProperty("stack", game.getStack().size());
        var source = a.getCardsIn(ZoneType.Battlefield).stream().filter(c -> c.getName().equals(CARD)).findFirst();
        result.add("source", JSON.toJsonTree(source.map(Card::isTapped).orElse(null)));
        return result;
    }

    private static JsonObject targets(Player player, Card surgical, Card vacuum) {
        var spell = surgical.getFirstSpellAbility();
        var ability = vacuum.getSpellAbilities().stream()
                .filter(sa -> sa.isAbility() && sa.usesTargeting()).findFirst().orElseThrow();
        var options = new JsonObject();
        for (var item : List.of(spell, ability)) {
            item.setActivatingPlayer(player);
            var cards = item.getTargetRestrictions().getAllCandidates(item);
            assertTrue(cards.stream().allMatch(Card.class::isInstance));
            options.add(item.isSpell() ? "spell" : "ability", JSON.toJsonTree(
                    cards.stream().map(GameEntity::getName).sorted().toList()));
        }
        return options;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility play(Game game, Player actor, SpellAbility ability, Consumer<SpellAbility> targets) {
        game.getPhaseHandler().setPriority(actor);
        ability.setActivatingPlayer(actor);
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, targets));
        settle(game);
        return game.getStack().peekAbility();
    }

    private static void mana(Game game, Player actor, Card land) {
        game.getPhaseHandler().setPriority(actor);
        var ability = land.getManaAbilities().getFirst();
        ability.setActivatingPlayer(actor);
        assertTrue(ComputerUtil.playNoStack(actor, ability, game, false));
    }

    @Test(dataProvider = "windows")
    public void gravestone(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a);
        a.setLife(20, null);
        b.setLife(20, null);
        var hand = addCardToZone(CARD, a, ZoneType.Hand);
        var surgicalA = addCardToZone("Surgical Extraction", a, ZoneType.Hand);
        var surgicalB = addCardToZone("Surgical Extraction", b, ZoneType.Hand);
        addCardToZone("Swamp", a, ZoneType.Library);
        addCardToZone("Forest", b, ZoneType.Library);
        var vacuumA = addCard("Ghost Vacuum", a);
        var vacuumB = addCard("Ghost Vacuum", b);
        var lands = addCards("Island", 5, a);
        var islands = addCards("Island", 3, b);
        var mountain = addCard("Mountain", b);
        var plains = addCard("Plains", b);
        window.getAsJsonArray("own").forEach(c -> addCardToZone(c.getAsString(), a, ZoneType.Graveyard));
        window.getAsJsonArray("opponent").forEach(c -> addCardToZone(c.getAsString(), b, ZoneType.Graveyard));
        if (window.has("notion_thief")) addCard("Notion Thief", b);
        String response = window.has("response") ? window.get("response").getAsString() : "";
        var reply = response.isEmpty() ? null : addCardToZone(response, b, ZoneType.Hand);
        settle(game);

        var result = new JsonObject();
        result.add("before_targets", targets(a, surgicalA, vacuumA));
        mana(game, a, lands.get(0));
        var spell = play(game, a, hand.getFirstSpellAbility(), ignored -> {});
        assertTrue(spell.isSpell() && spell.getHostCard().isInZone(ZoneType.Stack));
        var cast = new JsonObject();
        cast.addProperty("mana_paid", spell.getPayingMana().size());
        cast.addProperty("mana_value", spell.getHostCard().getCMC());
        cast.add("state", board(game, a, b));
        result.add("cast", cast);
        long stackStamp = spell.getHostCard().getGameTimestamp();
        resolve(game);
        var source = game.getCardState(hand);
        long battlefieldStamp = source.getGameTimestamp();
        assertNotEquals(battlefieldStamp, stackStamp);
        assertSame(source.getController(), a);
        assertTrue(source.isInZone(ZoneType.Battlefield) && !source.isTapped());
        result.add("entered_targets", targets(a, surgicalA, vacuumA));

        for (var land : lands.subList(1, 5)) mana(game, a, land);
        var ability = source.getSpellAbilities().stream().filter(SpellAbility::isAbility).findFirst().orElseThrow();
        assertEquals(ability.getPayCosts().getTotalMana().getCMC(), 4);
        var activation = play(game, a, ability, ignored -> {});
        assertTrue(activation.isAbility() && !activation.isTrigger() && !activation.usesTargeting());
        assertSame(activation.getActivatingPlayer(), a);
        assertEquals(activation.getHostCard().getGameTimestamp(), battlefieldStamp);
        assertTrue(source.isInZone(ZoneType.Battlefield) && source.isTapped());
        var paid = new JsonObject();
        paid.addProperty("mana_paid", activation.getPayingMana().size());
        paid.addProperty("targets", activation.getTargets().size());
        paid.add("state", board(game, a, b));
        result.add("activation", paid);
        result.add("opponent_targets", targets(b, surgicalB, vacuumB));
        result.add("after_reply", null);
        if (reply != null) {
            switch (response) {
                case "Lightning Bolt" -> mana(game, b, mountain);
                case "Stifle" -> mana(game, b, islands.get(0));
                case "Disenchant" -> {
                    mana(game, b, plains);
                    mana(game, b, islands.get(0));
                }
                case "Sink into Stupor" -> {
                    for (var land : islands) mana(game, b, land);
                }
                default -> throw new IllegalArgumentException(response);
            }
            play(game, b, reply.getFirstSpellAbility(), sa -> {
                switch (response) {
                    case "Stifle" -> sa.getTargets().add(activation);
                    case "Lightning Bolt" -> sa.getTargets().add(a);
                    default -> sa.getTargets().add(source);
                }
                assertTrue(game.getStack().hasLegalTargeting(sa));
            });
            assertEquals(game.getStack().size(), 2);
            resolve(game);
            result.add("after_reply", board(game, a, b));
        }
        if (!response.equals("Stifle")) {
            assertEquals(game.getStack().size(), 1);
            var swept = new LinkedHashMap<Card, Long>();
            for (var player : List.of(a, b)) {
                player.getCardsIn(ZoneType.Graveyard).forEach(c -> swept.put(c, c.getGameTimestamp()));
            }
            if (game.getCardState(source).isInZone(ZoneType.Battlefield)) swept.put(source, battlefieldStamp);
            resolve(game);
            swept.forEach((card, stamp) -> {
                var current = game.getCardState(card);
                assertTrue(current.isInZone(ZoneType.Exile));
                assertNotEquals(current.getGameTimestamp(), (long) stamp);
            });
        }
        assertTrue(game.getStack().isEmpty());
        result.add("final", board(game, a, b));
        Files.writeString(Path.of(System.getProperty("magicai.gravestone.output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
