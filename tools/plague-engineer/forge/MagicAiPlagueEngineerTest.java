package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.GameObject;
import forge.game.card.Card;
import forge.game.keyword.Keyword;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Collection;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiPlagueEngineerTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.plague.";
    private static final String ENGINEER = "Plague Engineer";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(window -> {
                    for (int seat : new int[]{0, 1}) rows.add(new Object[]{window.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    private static int number(JsonObject row, String field) {
        return row.has(field) ? row.get(field).getAsInt() : 0;
    }

    private static String creature(Card card) {
        var stats = card.getName() + ":" + card.getNetPower() + "/" + card.getNetToughness();
        if (!ENGINEER.equals(card.getName())) return stats;
        assertTrue(card.hasKeyword(Keyword.DEATHTOUCH));
        assertTrue(card.getType().hasSubtype("Phyrexian") && card.getType().hasSubtype("Carrier"));
        assertNotNull(card.getChosenType());
        return stats + ":" + card.getChosenType();
    }

    private static JsonObject board(Game game, List<Player> players) {
        var row = new JsonObject();
        row.add("creatures", JSON.toJsonTree(players.stream().map(player -> player.getCardsIn(ZoneType.Battlefield)
                .stream().filter(Card::isCreature).map(MagicAiPlagueEngineerTest::creature).sorted().toList()).toList()));
        row.add("graveyards", JSON.toJsonTree(players.stream().map(player -> player.getCardsIn(ZoneType.Graveyard)
                .stream().filter(card -> !card.isToken()).map(Card::getName).sorted().toList()).toList()));
        row.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).toList()));
        row.addProperty("stack_size", game.getStack().size());
        return row;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static Card card(Player player, ZoneType zone, String name) {
        return player.getCardsIn(zone).stream().filter(c -> c.getName().equals(name)).findFirst().orElseThrow();
    }

    private static void fund(Game game, Player actor, JsonArray mana) {
        for (var entry : mana) {
            var land = actor.getCardsIn(ZoneType.Battlefield).stream()
                    .filter(c -> !c.isTapped() && c.getName().equals(entry.getAsString())).findFirst().orElseThrow();
            var ability = land.getManaAbilities().iterator().next().copy(actor);
            assertTrue(ability.canPlay());
            assertTrue(ComputerUtil.playNoStack(actor, ability, game, false));
            assertTrue(land.isTapped());
        }
    }

    private static JsonObject cast(Game game, List<Player> players, JsonObject step, ArrayDeque<String> choices) {
        var actor = players.get(number(step, "player"));
        game.getPhaseHandler().setPriority(actor);
        var hand = card(actor, ZoneType.Hand, step.get("spell").getAsString());
        var printed = hand.getSpellAbilities().stream().filter(SpellAbility::isSpell).findFirst().orElseThrow();
        printed.setActivatingPlayer(actor);
        GameObject target = null;
        var specification = step.getAsJsonObject("target");
        if (specification != null) {
            var owner = players.get(number(specification, "player"));
            String name = specification.get("card").getAsString();
            if (specification.has("zone")) {
                var held = game.getStack().peekAbility();
                assertSame(held.getActivatingPlayer(), owner);
                assertEquals(held.getHostCard().getName(), name);
                target = held;
            } else {
                target = card(owner, ZoneType.Battlefield, name);
            }
        }
        var mana = step.getAsJsonArray("mana");
        fund(game, actor, mana);
        if (ENGINEER.equals(hand.getName())) {
            assertTrue(hand.isBlack() && hand.isCreature());
            assertEquals(hand.getCMC(), 3);
        }
        var chosen = target;
        assertTrue(printed.canPlay(), hand.getName());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, printed, announced -> {
            assertEquals(announced.usesTargeting(), chosen != null);
            if (chosen != null) assertTrue(announced.getTargets().add(chosen));
        }));
        settle(game);
        var spell = game.getStack().peekAbility();
        var stackCard = spell.getHostCard();
        assertSame(spell.getActivatingPlayer(), actor);
        assertEquals(stackCard.getId(), hand.getId());
        assertFalse(actor.getCardsIn(ZoneType.Hand).contains(hand));
        assertTrue(stackCard.isInZone(ZoneType.Stack));
        assertEquals(spell.getPayingMana().size(), mana.size());
        assertEquals(spell.getTargets().size(), chosen == null ? 0 : 1);

        var announcement = new JsonObject();
        announcement.addProperty("mana_value", stackCard.getCMC());
        announcement.addProperty("mana_paid", spell.getPayingMana().size());
        announcement.addProperty("targets", spell.getTargets().size());
        announcement.addProperty("black", stackCard.isBlack());
        announcement.addProperty("deathtouch", stackCard.hasKeyword(Keyword.DEATHTOUCH));
        announcement.add("stats", JSON.toJsonTree(stackCard.isCreature()
                ? List.of(stackCard.getNetPower(), stackCard.getNetToughness()) : null));
        var row = new JsonObject();
        row.add("spell", announcement);
        row.add("on_stack", board(game, players));
        if (step.has("hold") && step.get("hold").getAsBoolean()) return row;

        if (step.has("choose")) choices.add(step.get("choose").getAsString());
        long stackStamp = stackCard.getGameTimestamp();
        resolve(game);
        assertNotEquals(game.getCardState(stackCard).getGameTimestamp(), stackStamp);
        assertTrue(choices.isEmpty());
        assertTrue(game.getStack().isEmpty());
        row.add("resolved", board(game, players));
        return row;
    }

    @Test(dataProvider = "windows")
    public void plagueEngineer(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var first = game.getRegisteredPlayers().get(seat);
        var second = game.getRegisteredPlayers().get(1 - seat);
        var players = List.of(first, second);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, first);
        var choices = new ArrayDeque<String>();
        first.dangerouslySetController(new PlayerControllerAi(game, first, first.getLobbyPlayer()) {
            @Override public String chooseSomeType(String kind, SpellAbility ability,
                                                    Collection<String> legalTypes, boolean optional) {
                assertEquals(ability.getHostCard().getName(), ENGINEER);
                assertEquals(kind, "Creature");
                assertFalse(optional);
                assertTrue(first.getCardsIn(ZoneType.Battlefield).stream()
                        .noneMatch(card -> card.getId() == ability.getHostCard().getId()));
                String choice = choices.remove();
                assertTrue(legalTypes.contains(choice));
                return choice;
            }
        });
        for (int index = 0; index < players.size(); index++) {
            var player = players.get(index);
            player.setLife(20, null);
            for (int i = 0; i < 2; i++) addCardToZone("Forest", player, ZoneType.Library);
            window.getAsJsonArray("battlefield").get(index).getAsJsonArray()
                    .forEach(entry -> addCard(entry.getAsString(), player));
            window.getAsJsonArray("hands").get(index).getAsJsonArray()
                    .forEach(entry -> addCardToZone(entry.getAsString(), player, ZoneType.Hand));
        }
        addCardToZone("Ponder", second, ZoneType.Hand);
        settle(game);
        var projection = new JsonObject();
        projection.add("initial", board(game, players));
        var casts = new JsonArray();
        for (var entry : window.getAsJsonArray("casts")) casts.add(cast(game, players, entry.getAsJsonObject(), choices));
        projection.add("casts", casts);
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(projection));
    }
}
